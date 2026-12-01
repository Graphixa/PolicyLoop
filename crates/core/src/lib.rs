//! Initial workspace boundary validation. No filesystem mutation.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub struct WorkspaceRoots {
    pub source: PathBuf,
    pub output: PathBuf,
}

impl WorkspaceRoots {
    /// Both directories must already exist. Canonicalisation resolves aliases
    /// before overlap checks. This is not a substitute for per-write validation.
    pub fn open(source: &Path, output: &Path) -> io::Result<Self> {
        let source = fs::canonicalize(source)?;
        let output = fs::canonicalize(output)?;
        if !source.is_dir() || !output.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Workspace roots must be directories",
            ));
        }
        if source.starts_with(&output) || output.starts_with(&source) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Source and publication roots must not overlap",
            ));
        }
        Ok(Self { source, output })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_roots_are_accepted() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        assert!(WorkspaceRoots::open(&source, &output).is_ok());
    }
    #[test]
    fn rejects_equal_nested_and_missing_roots() {
        let temp = tempfile::tempdir().unwrap();
        let nested = temp.path().join("staff");
        fs::create_dir(&nested).unwrap();
        assert!(WorkspaceRoots::open(temp.path(), temp.path()).is_err());
        assert!(WorkspaceRoots::open(temp.path(), &nested).is_err());
        assert!(WorkspaceRoots::open(&nested, temp.path()).is_err());
        assert!(WorkspaceRoots::open(&nested, &temp.path().join("missing")).is_err());
    }
    #[cfg(unix)]
    #[test]
    fn rejects_alias_to_source() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        fs::create_dir(&source).unwrap();
        let alias = temp.path().join("alias");
        std::os::unix::fs::symlink(&source, &alias).unwrap();
        assert!(WorkspaceRoots::open(&source, &alias).is_err());
    }
    #[cfg(windows)]
    #[test]
    fn rejects_case_aliases_and_nested_roots() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("Private");
        let nested = source.join("Staff");
        fs::create_dir_all(&nested).unwrap();
        let alias = PathBuf::from(source.to_string_lossy().to_uppercase());
        assert!(WorkspaceRoots::open(&source, &alias).is_err());
        assert!(WorkspaceRoots::open(&alias, &nested).is_err());
        assert!(WorkspaceRoots::open(&nested, &alias).is_err());
    }
    #[cfg(windows)]
    #[test]
    fn rejects_junction_overlap_and_document_escape() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        let external = temp.path().join("external");
        for path in [&source, &output, &external] {
            fs::create_dir(path).unwrap();
        }
        let workspace = workspace::Workspace::initialise(&source, &output, "Test").unwrap();
        let alias = temp.path().join("alias");
        let escape = source.join("content/escape");
        for (link, target) in [(&alias, &source), (&escape, &external)] {
            let result = std::process::Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-Command", "New-Item -ItemType Junction -Path $env:POLICYLOOP_TEST_LINK -Value $env:POLICYLOOP_TEST_TARGET -ErrorAction Stop | Out-Null"])
                .env("POLICYLOOP_TEST_LINK", link).env("POLICYLOOP_TEST_TARGET", target)
                .output().unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
        fs::write(external.join("outside.md"), "External bytes").unwrap();
        assert!(WorkspaceRoots::open(&source, &alias).is_err());
        let guard = locking::WriterGuard::acquire(&workspace).unwrap();
        assert!(guard.read_document(Path::new("escape/outside.md")).is_err());
        assert!(guard
            .create_document(Path::new("escape/new.md"), "Rejected")
            .is_err());
        assert_eq!(
            fs::read_to_string(external.join("outside.md")).unwrap(),
            "External bytes"
        );
        assert!(!external.join("new.md").exists());
        fs::remove_dir(&escape).unwrap();
        fs::remove_dir(&alias).unwrap();
    }
}

pub mod workspace;

pub mod locking;

pub mod documents;

pub mod collections;
pub mod library;
pub mod recovery;

pub mod index;
pub mod lifecycle;
pub mod monitor;

pub mod revisions;

pub mod review;

pub mod dependencies;

pub mod comparison;
pub mod register;

mod paths;

pub mod review_dates;

pub mod assets;

pub mod approval;

pub mod publication;

pub mod theme;
pub mod templates;

pub mod render;

pub mod automation;

pub mod backup;

pub mod import;

mod converter;
