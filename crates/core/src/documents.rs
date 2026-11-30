//! Preliminary bounded document persistence for cooperative local writers.
//! External editors are not bound by the lock; hash checks cannot eliminate
//! the race between the final check and replacement.
use crate::locking::WriterGuard;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
};

const LIMIT: usize = 4 * 1024 * 1024;
#[derive(Debug)]
pub struct DocumentSnapshot {
    pub text: String,
    pub hash: [u8; 32],
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
fn validate_component(name: &str) -> io::Result<()> {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    let device = matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        stem.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    if device
        || name.ends_with(['.', ' '])
        || name
            .chars()
            .any(|c| c.is_control() || matches!(c, ':' | '\\' | '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return Err(invalid("Ambiguous or reserved path component"));
    }
    Ok(())
}
fn document_path(guard: &WriterGuard, relative: &Path) -> io::Result<PathBuf> {
    if relative.extension().and_then(|s| s.to_str()) != Some("md") {
        return Err(invalid("Expected a Markdown document"));
    }
    let mut path = guard.source.join("content");
    let meta = fs::symlink_metadata(&path)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(invalid("Invalid content directory"));
    }
    let mut parts = relative.components().peekable();
    while let Some(part) = parts.next() {
        let Component::Normal(name) = part else {
            return Err(invalid("Invalid relative path"));
        };
        // Reject Windows alternate streams and ambiguous names on every platform.
        let name = name.to_str().ok_or_else(|| invalid("Non-UTF-8 path"))?;
        validate_component(name)?;
        path.push(name);
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink()
            || (parts.peek().is_some() && !meta.is_dir())
            || (parts.peek().is_none() && !meta.is_file())
        {
            return Err(invalid("Invalid document path"));
        }
    }
    if !fs::canonicalize(&path)?.starts_with(guard.source.join("content")) {
        return Err(invalid("Document escapes content directory"));
    }
    Ok(path)
}
fn read(path: &Path) -> io::Result<DocumentSnapshot> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT {
        return Err(invalid("Document exceeds size limit"));
    }
    let hash = Sha256::digest(&bytes).into();
    let text = String::from_utf8(bytes).map_err(|_| invalid("Invalid UTF-8 document"))?;
    Ok(DocumentSnapshot { text, hash })
}
impl WriterGuard {
    pub fn read_document(&self, relative: &Path) -> io::Result<DocumentSnapshot> {
        read(&document_path(self, relative)?)
    }
    /// Replace an existing document only if its bytes match the caller's snapshot.
    pub fn replace_document(
        &self,
        relative: &Path,
        expected: [u8; 32],
        text: &str,
    ) -> io::Result<DocumentSnapshot> {
        if text.len() > LIMIT {
            return Err(invalid("Document exceeds size limit"));
        }
        let path = document_path(self, relative)?;
        let conflict = || io::Error::new(io::ErrorKind::WouldBlock, "Document changed externally");
        let original = read(&path)?;
        if original.hash != expected {
            return Err(conflict());
        }
        self.recovery_copy(relative, &original.text, text)?;
        let mut staged = tempfile::NamedTempFile::new_in(
            path.parent().ok_or_else(|| invalid("Missing parent"))?,
        )?;
        staged.write_all(text.as_bytes())?;
        staged
            .as_file()
            .set_permissions(fs::metadata(&path)?.permissions())?;
        staged.as_file().sync_all()?;
        if document_path(self, relative)? != path || read(&path)?.hash != expected {
            return Err(conflict());
        }
        staged.persist(&path).map_err(|e| e.error)?;
        Ok(DocumentSnapshot {
            text: text.into(),
            hash: Sha256::digest(text.as_bytes()).into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Workspace;
    #[test]
    fn replaces_matching_snapshot_and_rejects_stale_snapshot() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Test").unwrap();
        let path = source.join("content/policy.md");
        fs::write(&path, "Original").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let relative = Path::new("policy.md");
        let initial = guard.read_document(relative).unwrap();
        let saved = guard
            .replace_document(relative, initial.hash, "Updated")
            .unwrap();
        assert_eq!(guard.read_document(relative).unwrap().hash, saved.hash);
        let records: Vec<_> = fs::read_dir(source.join(".policyloop/journal"))
            .unwrap()
            .collect();
        assert_eq!(records.len(), 1);
        assert_eq!(
            guard.inspect_recovery().unwrap()[0].status,
            "ReplacementPresent"
        );
        assert!(fs::read_to_string(records[0].as_ref().unwrap().path())
            .unwrap()
            .contains("Original"));
        fs::write(&path, "External edit").unwrap();
        assert_eq!(
            guard
                .replace_document(relative, saved.hash, "Overwrite")
                .unwrap_err()
                .kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "External edit");
        assert!(guard.read_document(Path::new("../workspace.yaml")).is_err());
        assert!(guard.read_document(Path::new("../outside.md")).is_err());
    }
}

impl WriterGuard {
    /// Create a new document in an existing content directory, without replacing
    /// any existing file. Directory creation is deliberately a separate operation.
    pub fn create_document(&self, relative: &Path, text: &str) -> io::Result<DocumentSnapshot> {
        if text.len() > LIMIT {
            return Err(invalid("Document exceeds size limit"));
        }
        if relative.extension().and_then(|s| s.to_str()) != Some("md") {
            return Err(invalid("Expected a Markdown document"));
        }
        let root = self.source.join("content");
        let mut path = root.clone();
        let meta = fs::symlink_metadata(&root)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(invalid("Invalid content directory"));
        }
        let mut parts = relative.components().peekable();
        while let Some(part) = parts.next() {
            let Component::Normal(name) = part else {
                return Err(invalid("Invalid relative path"));
            };
            let name = name.to_str().ok_or_else(|| invalid("Non-UTF-8 path"))?;
            validate_component(name)?;
            path.push(name);
            if parts.peek().is_some() {
                let meta = fs::symlink_metadata(&path)?;
                if !meta.is_dir() || meta.file_type().is_symlink() {
                    return Err(invalid("Invalid parent directory"));
                }
            }
        }
        let parent = path.parent().ok_or_else(|| invalid("Missing parent"))?;
        if !fs::canonicalize(parent)?.starts_with(&root) {
            return Err(invalid("Document escapes content directory"));
        }
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        staged.write_all(text.as_bytes())?;
        staged.as_file().sync_all()?;
        staged.persist_noclobber(&path).map_err(|e| e.error)?;
        Ok(DocumentSnapshot {
            text: text.into(),
            hash: Sha256::digest(text.as_bytes()).into(),
        })
    }
}

#[cfg(test)]
mod creation_tests {
    use super::*;
    use crate::workspace::Workspace;
    #[test]
    fn creates_without_clobbering_and_rejects_unsafe_paths() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Test").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let relative = Path::new("policy.md");
        let created = guard.create_document(relative, "Original").unwrap();
        assert_eq!(guard.read_document(relative).unwrap().hash, created.hash);
        assert!(guard.create_document(relative, "Replacement").is_err());
        assert_eq!(guard.read_document(relative).unwrap().text, "Original");
        for path in [
            "../outside.md",
            "missing/policy.md",
            "policy.pdf",
            "file:stream.md",
            "CON.md",
            "aux.md",
            "COM1.md",
            "Lpt9.md",
            "LPT¹.md",
            "con .md",
            "file?.md",
            "new\nname.md",
        ] {
            assert!(
                guard.create_document(Path::new(path), "Rejected").is_err(),
                "{path}"
            );
        }
        assert_eq!(fs::read_dir(output).unwrap().count(), 0);
    }
}
