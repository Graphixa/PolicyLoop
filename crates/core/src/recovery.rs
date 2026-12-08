//! Retain pre-replacement bytes for manual recovery. Never replay automatically.
use crate::locking::WriterGuard;
use sha2::Digest;
use std::{fs, io::{self, Write}, path::{Path, PathBuf}};
impl WriterGuard {
    pub(crate) fn recovery_copy(&self, relative: &Path, original: &str, replacement: &str) -> io::Result<PathBuf> {
        let directory = self.source.join(".policyloop/journal");
        let meta = fs::symlink_metadata(&directory)?;
        if !meta.is_dir() || meta.file_type().is_symlink() || !fs::canonicalize(&directory)?.starts_with(&self.source) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid recovery directory"));
        }
        let mut file = tempfile::Builder::new().prefix("before-").suffix(".yaml").tempfile_in(directory)?;
        #[derive(serde::Serialize)]
        struct Record<'a> { schema_version: u32, path: &'a Path, original: &'a str, replacement_hash: [u8;32] }
        let yaml = serde_yaml::to_string(&Record { schema_version: 1, path: relative, original, replacement_hash: sha2::Sha256::digest(replacement.as_bytes()).into() }).map_err(io::Error::other)?;
        file.write_all(yaml.as_bytes())?;
        file.as_file().sync_all()?;
        let (_, path) = file.keep().map_err(|e| e.error)?;
        Ok(path)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RecoveryState { OriginalPresent, ReplacementPresent, Diverged }
/// Classify a pending operation without modifying the document.
pub fn classify(current: [u8;32], original: [u8;32], replacement: [u8;32]) -> RecoveryState {
    if current == original { RecoveryState::OriginalPresent }
    else if current == replacement { RecoveryState::ReplacementPresent }
    else { RecoveryState::Diverged }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classifies_without_replaying() {
        assert_eq!(classify([1;32],[1;32],[2;32]),RecoveryState::OriginalPresent);
        assert_eq!(classify([2;32],[1;32],[2;32]),RecoveryState::ReplacementPresent);
        assert_eq!(classify([3;32],[1;32],[2;32]),RecoveryState::Diverged);
    }
}

#[derive(serde::Deserialize)]
struct SavedRecord { schema_version: u32, path: PathBuf, original: String, replacement_hash: Option<[u8;32]> }
#[derive(serde::Serialize)]
pub struct RecoveryReport { pub record: String, pub path: PathBuf, pub status: String, pub replacement_hash: Option<[u8;32]> }
impl WriterGuard {
    pub fn inspect_recovery(&self) -> io::Result<Vec<RecoveryReport>> {
        use std::io::Read;
        let directory = self.source.join(".policyloop/journal");
        let meta = fs::symlink_metadata(&directory)?;
        if !meta.is_dir() || meta.file_type().is_symlink() || !fs::canonicalize(&directory)?.starts_with(&self.source) { return Err(io::Error::other("Invalid recovery directory")); }
        let mut reports = Vec::new();
        for (i, entry) in fs::read_dir(directory)?.enumerate() {
            if i >= 10000 { return Err(io::Error::other("Recovery record limit exceeded")); }
            let entry = entry?;
            if !entry.file_type()?.is_file() || entry.path().extension().and_then(|s|s.to_str()) != Some("yaml") { continue; }
            let mut yaml = String::new();
            fs::File::open(entry.path())?.take(32*1024*1024+1).read_to_string(&mut yaml)?;
            if yaml.len()>32*1024*1024 { return Err(io::Error::other("Recovery record too large")); }
            let record: SavedRecord = serde_yaml::from_str(&yaml).map_err(io::Error::other)?;
            if record.schema_version != 1 { return Err(io::Error::other("Unknown recovery schema")); }
            let status = match (self.read_document(&record.path), record.replacement_hash) {
                (Ok(current), Some(next)) => format!("{:?}",classify(current.hash,sha2::Sha256::digest(record.original.as_bytes()).into(),next)),
                (Ok(_), None) => "LegacyRecord".into(),
                (Err(_), _) => "Unavailable".into(),
            };
            reports.push(RecoveryReport { record:entry.file_name().to_string_lossy().into_owned(),path:record.path,status,replacement_hash:record.replacement_hash });
        }
        Ok(reports)
    }
}

impl WriterGuard {
    /// Explicitly restore a retained original, only over the recorded replacement.
    /// Diverged and legacy records require manual inspection.
    pub fn restore_recovery(&self, name: &str, expected: [u8;32]) -> io::Result<crate::documents::DocumentSnapshot> {
        use std::io::Read;
        if !name.starts_with("before-") || !name.ends_with(".yaml") ||
            !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.') {
            return Err(io::Error::other("Invalid recovery record name"));
        }
        let directory = self.source.join(".policyloop/journal");
        let meta = fs::symlink_metadata(&directory)?;
        if !meta.is_dir() || meta.file_type().is_symlink() || !fs::canonicalize(&directory)?.starts_with(&self.source) {
            return Err(io::Error::other("Invalid recovery directory"));
        }
        let path = directory.join(name);
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_file() || meta.file_type().is_symlink() { return Err(io::Error::other("Invalid recovery record")); }
        let mut yaml = String::new();
        fs::File::open(path)?.take(32*1024*1024+1).read_to_string(&mut yaml)?;
        if yaml.len()>32*1024*1024 { return Err(io::Error::other("Recovery record too large")); }
        let record: SavedRecord = serde_yaml::from_str(&yaml).map_err(io::Error::other)?;
        if record.schema_version != 1 || record.replacement_hash != Some(expected) {
            return Err(io::Error::other("Recovery record does not match expected replacement"));
        }
        let current = self.read_document(&record.path)?;
        if current.hash != expected { return Err(io::Error::new(io::ErrorKind::WouldBlock,"Document changed externally")); }
        self.replace_document(&record.path, expected, &record.original)
    }
}
#[cfg(test)]
mod restore_tests {
    use super::*;
    #[test]
    fn restores_only_matching_replacement_and_preserves_records() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = crate::workspace::Workspace::initialise(&source,&output,"Test").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let path = Path::new("policy.md");
        let original = guard.create_document(path,"Original").unwrap();
        let replacement = guard.replace_document(path,original.hash,"Updated").unwrap();
        let record = guard.inspect_recovery().unwrap().remove(0).record;
        assert!(guard.restore_recovery("../outside.yaml",replacement.hash).is_err());
        assert!(guard.restore_recovery(&record,original.hash).is_err());
        assert_eq!(guard.restore_recovery(&record,replacement.hash).unwrap().text,"Original");
        assert_eq!(guard.inspect_recovery().unwrap().len(),2);
        assert!(guard.restore_recovery(&record,replacement.hash).is_err());
    }
}
