//! Rebuildable in-memory document listing. No authoritative index.
use crate::locking::WriterGuard;
use std::{fs, io, path::PathBuf};
#[derive(Debug, serde::Serialize)]
pub struct Entry {
    pub path: PathBuf,
    pub title: String,
    pub id: Option<String>,
    pub duplicate_id: bool,
}
impl WriterGuard {
    pub fn list_documents(&self) -> io::Result<Vec<Entry>> {
        let root = self.source.join("content");
        let mut entries = Vec::new();
        let mut pending = vec![(root.clone(), 0)];
        let mut visited = 0;
        while let Some((directory, depth)) = pending.pop() {
            if depth > 32 {
                return Err(io::Error::other("Directory depth limit exceeded"));
            }
            let meta = fs::symlink_metadata(&directory)?;
            if !meta.is_dir()
                || meta.file_type().is_symlink()
                || !fs::canonicalize(&directory)?.starts_with(&root)
            {
                return Err(io::Error::other("Invalid content directory"));
            }
            for item in fs::read_dir(directory)? {
                let item = item?;
                visited += 1;
                if visited > 10000 {
                    return Err(io::Error::other("Library entry limit exceeded"));
                }
                let kind = item.file_type()?;
                if kind.is_symlink() {
                    continue;
                }
                let path = item.path();
                if kind.is_dir() {
                    pending.push((path, depth + 1));
                } else if kind.is_file() && path.extension().and_then(|s| s.to_str()) == Some("md")
                {
                    let relative = path
                        .strip_prefix(&root)
                        .map_err(io::Error::other)?
                        .to_path_buf();
                    let snapshot = self.read_document(&relative)?;
                    let title = title(&snapshot.text).unwrap_or_else(|| {
                        relative
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned()
                    });
                    let id = metadata_field(&snapshot.text, "id");
                    entries.push(Entry {
                        path: relative,
                        title,
                        id,
                        duplicate_id: false,
                    });
                }
            }
        }
        let mut counts = std::collections::HashMap::new();
        for entry in &entries {
            if let Some(id) = &entry.id {
                *counts.entry(id.clone()).or_insert(0usize) += 1;
            }
        }
        for entry in &mut entries {
            entry.duplicate_id = entry
                .id
                .as_ref()
                .is_some_and(|id| counts.get(id).copied().unwrap_or(0) > 1);
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(entries)
    }
}
fn title(text: &str) -> Option<String> {
    metadata_field(text, "title")
}
pub(crate) fn metadata_field(text: &str, field: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut yaml = String::new();
    for line in lines {
        if line == "---" {
            let value: serde_yaml::Value = serde_yaml::from_str(&yaml).ok()?;
            return value.get(field)?.as_str().map(str::to_owned);
        }
        yaml.push_str(line);
        yaml.push('\n');
        if yaml.len() > 65536 {
            return None;
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extracts_title_and_handles_invalid_metadata() {
        assert_eq!(
            title("---\ntitle: Example policy\n---\nBody").as_deref(),
            Some("Example policy")
        );
        assert_eq!(title("---\ntitle: [invalid]\n---"), None);
    }
}
