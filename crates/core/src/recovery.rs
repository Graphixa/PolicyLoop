//! Retain pre-replacement bytes for manual recovery. Never replay automatically.
use crate::locking::WriterGuard;
use std::{fs, io::{self, Write}, path::{Path, PathBuf}};
impl WriterGuard {
    pub(crate) fn recovery_copy(&self, relative: &Path, original: &str) -> io::Result<PathBuf> {
        let directory = self.source.join(".policyloop/journal");
        let meta = fs::symlink_metadata(&directory)?;
        if !meta.is_dir() || meta.file_type().is_symlink() || !fs::canonicalize(&directory)?.starts_with(&self.source) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid recovery directory"));
        }
        let mut file = tempfile::Builder::new().prefix("before-").suffix(".yaml").tempfile_in(directory)?;
        #[derive(serde::Serialize)]
        struct Record<'a> { schema_version: u32, path: &'a Path, original: &'a str }
        let yaml = serde_yaml::to_string(&Record { schema_version: 1, path: relative, original }).map_err(io::Error::other)?;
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
