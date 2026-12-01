//! Cooperative local writer exclusion. Not a distributed cloud-sync lock.
use crate::workspace::Workspace;
use fs2::FileExt;
use std::{
    fs::{self, File, OpenOptions},
    io,
};

/// Keep this guard alive for the entire writer session. Never delete the lock
/// file on release: another process may already hold an open handle to it.
pub struct WriterGuard {
    file: File,
    pub(crate) source: std::path::PathBuf,
    pub(crate) output: std::path::PathBuf,
}

impl WriterGuard {
    pub fn acquire(workspace: &Workspace) -> io::Result<Self> {
        let directory = workspace.roots.source.join(".policyloop");
        let metadata = fs::symlink_metadata(&directory)?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid lock directory",
            ));
        }
        let path = directory.join("writer.lock");
        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                let metadata = fs::symlink_metadata(&path)?;
                if !metadata.is_file() || metadata.file_type().is_symlink() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid lock file",
                    ));
                }
                OpenOptions::new().read(true).write(true).open(&path)?
            }
            Err(e) => return Err(e),
        };
        FileExt::try_lock_exclusive(&file)?;
        Ok(Self { file, source: workspace.roots.source.clone(), output: workspace.roots.output.clone() })
    }
}

impl Drop for WriterGuard {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn excludes_second_writer_and_releases_on_drop() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Test").unwrap();
        let first = WriterGuard::acquire(&workspace).unwrap();
        assert!(WriterGuard::acquire(&workspace).is_err());
        drop(first);
        let second = WriterGuard::acquire(&workspace).unwrap();
        drop(second);
        assert!(source.join(".policyloop/writer.lock").is_file());
    }
    #[cfg(unix)]
    #[test]
    fn refuses_symlink_lock() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Test").unwrap();
        let external = temp.path().join("external");
        fs::write(&external, b"preserve").unwrap();
        std::os::unix::fs::symlink(&external, source.join(".policyloop/writer.lock")).unwrap();
        assert!(WriterGuard::acquire(&workspace).is_err());
        assert_eq!(fs::read(external).unwrap(), b"preserve");
    }
}
