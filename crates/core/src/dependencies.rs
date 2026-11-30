//! Explicit dependency snapshots. Discovery and completeness validation are separate.
use crate::locking::WriterGuard;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read},
    path::{Component, Path},
};
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct PinnedDependency {
    pub path: String,
    pub hash: [u8; 32],
    pub bytes: Vec<u8>,
}
impl WriterGuard {
    pub fn pin_dependencies(&self, paths: &[String]) -> io::Result<Vec<PinnedDependency>> {
        if paths.len() > 128 {
            return Err(io::Error::other("Too many dependencies"));
        }
        let mut result = Vec::new();
        let mut total = 0usize;
        let mut seen = std::collections::HashSet::new();
        for relative in paths {
            let mut parts = Path::new(relative).components();
            if !matches!(parts.next(),Some(Component::Normal(n)) if n=="assets"||n=="components") {
                return Err(io::Error::other(
                    "Dependency must be in assets or components",
                ));
            }
            let mut path = self.source.clone();
            for part in Path::new(relative).components() {
                let Component::Normal(name) = part else {
                    return Err(io::Error::other("Unsafe dependency path"));
                };
                let name = name
                    .to_str()
                    .ok_or_else(|| io::Error::other("Invalid path encoding"))?;
                if name.contains(':')
                    || name.contains('\\')
                    || name.ends_with('.')
                    || name.ends_with(' ')
                {
                    return Err(io::Error::other("Ambiguous dependency path"));
                }
                path.push(name);
                if fs::symlink_metadata(&path)?.file_type().is_symlink() {
                    return Err(io::Error::other("Symlink dependency"));
                }
            }
            let canonical = fs::canonicalize(&path)?;
            if !canonical.starts_with(&self.source)
                || !fs::metadata(&canonical)?.is_file()
                || !seen.insert(canonical.clone())
            {
                return Err(io::Error::other("Invalid or duplicate dependency"));
            }
            let mut bytes = Vec::new();
            fs::File::open(canonical)?
                .take(4 * 1024 * 1024 + 1)
                .read_to_end(&mut bytes)?;
            total += bytes.len();
            if bytes.len() > 4 * 1024 * 1024 || total > 16 * 1024 * 1024 {
                return Err(io::Error::other("Dependency size limit"));
            }
            result.push(PinnedDependency {
                path: relative.clone(),
                hash: Sha256::digest(&bytes).into(),
                bytes,
            });
        }
        Ok(result)
    }
}

// Experimental explicit component directive: a standalone line
// {{include:components/name.md}}. Resolve from pinned bytes, not live rereads.
impl WriterGuard {
    pub fn discover_components(&self, body: &str) -> io::Result<Vec<PinnedDependency>> {
        fn visit(
            g: &WriterGuard,
            body: &str,
            stack: &mut Vec<String>,
            pins: &mut Vec<PinnedDependency>,
            total: &mut usize,
        ) -> io::Result<()> {
            if stack.len() > 16 {
                return Err(io::Error::other("Component nesting limit"));
            }
            let code_ranges: Vec<_> = pulldown_cmark::Parser::new(body)
                .into_offset_iter()
                .filter_map(|(event, range)| match event {
                    pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_)) => Some(range),
                    _ => None,
                })
                .collect();
            let mut offset = 0;
            for raw in body.split_inclusive('\n') {
                let start = offset;
                offset += raw.len();
                if code_ranges.iter().any(|r| r.contains(&start)) {
                    continue;
                }
                let line = raw;
                let line = line.trim();
                if !line.contains("{{include:") {
                    continue;
                }
                let path = line
                    .strip_prefix("{{include:")
                    .and_then(|s| s.strip_suffix("}}"))
                    .ok_or_else(|| io::Error::other("Malformed component directive"))?;
                if !path.starts_with("components/")
                    || !path.ends_with(".md")
                    || !path
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"/_-.".contains(&b))
                    || path
                        .split('/')
                        .any(|p| p.is_empty() || p == "." || p == "..")
                {
                    return Err(io::Error::other("Invalid component reference"));
                }
                let key = path.to_ascii_lowercase();
                if stack.contains(&key) {
                    return Err(io::Error::other("Component cycle"));
                }
                if pins.iter().any(|p| p.path == path) {
                    continue;
                }
                if pins.iter().any(|p| p.path.eq_ignore_ascii_case(path)) {
                    return Err(io::Error::other("Ambiguous component case"));
                }
                if pins.len() >= 128 {
                    return Err(io::Error::other("Component count limit"));
                }
                let pin = g
                    .pin_dependencies(&[path.to_string()])?
                    .pop()
                    .ok_or_else(|| io::Error::other("Missing component"))?;
                *total += pin.bytes.len();
                if *total > 16 * 1024 * 1024 {
                    return Err(io::Error::other("Component byte limit"));
                }
                let text = String::from_utf8(pin.bytes.clone()).map_err(io::Error::other)?;
                pins.push(pin);
                stack.push(key);
                visit(g, &text, stack, pins, total)?;
                stack.pop();
            }
            Ok(())
        }
        let mut pins = Vec::new();
        visit(self, body, &mut Vec::new(), &mut pins, &mut 0)?;
        Ok(pins)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pins_bytes_and_rejects_escape() {
        let t = tempfile::tempdir().unwrap();
        let s = t.path().join("private");
        let o = t.path().join("staff");
        fs::create_dir(&s).unwrap();
        fs::create_dir(&o).unwrap();
        let w = crate::workspace::Workspace::initialise(&s, &o, "Test").unwrap();
        let g = WriterGuard::acquire(&w).unwrap();
        fs::write(s.join("assets/a.txt"), "original").unwrap();
        let pins = g.pin_dependencies(&["assets/a.txt".into()]).unwrap();
        fs::write(s.join("assets/a.txt"), "changed").unwrap();
        assert_eq!(pins[0].bytes, b"original");
        assert!(g
            .pin_dependencies(&["assets/../workspace.yaml".into()])
            .is_err());
        fs::write(s.join("components/a.md"), "{{include:components/b.md}}").unwrap();
        fs::write(s.join("components/b.md"), "Text").unwrap();
        assert_eq!(
            g.discover_components("{{include:components/a.md}}")
                .unwrap()
                .len(),
            2
        );
        assert!(g
            .discover_components("```\n{{include:components/missing.md}}\n```")
            .unwrap()
            .is_empty());
        fs::write(s.join("components/b.md"), "{{include:components/a.md}}").unwrap();
        assert!(g
            .discover_components("{{include:components/a.md}}")
            .is_err());
    }
}
