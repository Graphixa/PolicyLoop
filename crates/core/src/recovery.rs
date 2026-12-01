//! Retain pre-replacement bytes for manual recovery. Never replay automatically.
use crate::locking::WriterGuard;
use sha2::Digest;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
impl WriterGuard {
    pub(crate) fn recovery_copy(
        &self,
        relative: &Path,
        original: &str,
        replacement: &str,
    ) -> io::Result<PathBuf> {
        let directory = self.recovery_directory()?;
        let mut file = tempfile::Builder::new()
            .prefix("before-")
            .suffix(".tmp")
            .tempfile_in(directory)?;
        #[derive(serde::Serialize)]
        struct Record<'a> {
            schema_version: u32,
            path: &'a Path,
            original: &'a str,
            replacement_hash: [u8; 32],
        }
        let yaml = serde_yaml::to_string(&Record {
            schema_version: 1,
            path: relative,
            original,
            replacement_hash: sha2::Sha256::digest(replacement.as_bytes()).into(),
        })
        .map_err(io::Error::other)?;
        file.write_all(yaml.as_bytes())?;
        file.as_file().sync_all()?;
        // Incomplete temporary records are never offered as recovery records.
        let path = file.path().with_extension("yaml");
        file.persist_noclobber(&path).map_err(|e| e.error)?;
        Ok(path)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum RecoveryState {
    OriginalPresent,
    ReplacementPresent,
    Diverged,
}
/// Classify a pending operation without modifying the document.
pub fn classify(current: [u8; 32], original: [u8; 32], replacement: [u8; 32]) -> RecoveryState {
    if current == original {
        RecoveryState::OriginalPresent
    } else if current == replacement {
        RecoveryState::ReplacementPresent
    } else {
        RecoveryState::Diverged
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Child process used by killed_writer_leaves_recoverable_state"]
    fn interrupted_writer_process() {
        let root = PathBuf::from(std::env::var_os("POLICYLOOP_CRASH_TEST_ROOT").unwrap());
        let workspace =
            crate::workspace::Workspace::open(&root.join("private"), &root.join("staff")).unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let path = Path::new("policy.md");
        if std::env::var("POLICYLOOP_CRASH_TEST_STAGE").unwrap() == "before" {
            guard
                .recovery_copy(path, "Original", "Replacement")
                .unwrap();
        } else {
            let current = guard.read_document(path).unwrap();
            guard
                .replace_document(path, current.hash, "Replacement")
                .unwrap();
        }
        fs::write(root.join("ready"), "ready").unwrap();
        loop {
            std::thread::park_timeout(std::time::Duration::from_secs(1));
        }
    }
    #[test]
    fn killed_writer_leaves_recoverable_state() {
        use std::time::{Duration, Instant};
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = crate::workspace::Workspace::initialise(&source, &output, "Test").unwrap();
        fs::write(output.join("current.pdf"), "Published").unwrap();
        WriterGuard::acquire(&workspace)
            .unwrap()
            .create_document(Path::new("policy.md"), "Original")
            .unwrap();
        for (stage, expected, state) in [
            ("before", "Original", "OriginalPresent"),
            ("after", "Replacement", "ReplacementPresent"),
        ] {
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "recovery::tests::interrupted_writer_process",
                    "--ignored",
                ])
                .env("POLICYLOOP_CRASH_TEST_ROOT", temp.path())
                .env("POLICYLOOP_CRASH_TEST_STAGE", stage)
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while !temp.path().join("ready").exists() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            let ready = temp.path().join("ready").exists();
            child.kill().unwrap();
            child.wait().unwrap();
            assert!(ready, "Child did not reach {stage} boundary");
            fs::remove_file(temp.path().join("ready")).unwrap();
            let reopened = crate::workspace::Workspace::open(&source, &output).unwrap();
            let guard = WriterGuard::acquire(&reopened).unwrap();
            assert_eq!(
                guard.read_document(Path::new("policy.md")).unwrap().text,
                expected
            );
            let reports = guard.inspect_recovery().unwrap();
            assert_eq!(reports.len(), if stage == "before" { 1 } else { 2 });
            assert!(reports.iter().all(|r| r.status == state));
            assert_eq!(
                fs::read_to_string(output.join("current.pdf")).unwrap(),
                "Published"
            );
        }
    }
    #[test]
    fn classifies_without_replaying() {
        assert_eq!(
            classify([1; 32], [1; 32], [2; 32]),
            RecoveryState::OriginalPresent
        );
        assert_eq!(
            classify([2; 32], [1; 32], [2; 32]),
            RecoveryState::ReplacementPresent
        );
        assert_eq!(classify([3; 32], [1; 32], [2; 32]), RecoveryState::Diverged);
    }
    #[test]
    fn restores_after_restart_without_overwriting_external_edits_or_history() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = crate::workspace::Workspace::initialise(&source, &output, "Test").unwrap();
        fs::write(output.join("current.pdf"), "Published").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        guard
            .create_collection(
                "policies",
                crate::collections::Collection {
                    schema_version: 1,
                    name: "Policies".into(),
                    required_metadata: vec![],
                    review_interval_months: 12,
                },
            )
            .unwrap();
        let original = "---\nid: P-1\ntitle: Policy\ncollection: policies\n---\nOriginal";
        let next = original.replace("Original", "Replacement");
        let path = Path::new("policy.md");
        let first = guard.create_managed_document(path, original).unwrap();
        let second = guard
            .replace_managed_document(path, first.hash, &next)
            .unwrap();
        let report = guard.inspect_recovery().unwrap().remove(0);
        assert_eq!(report.status, "ReplacementPresent");
        drop(guard);
        let reopened = crate::workspace::Workspace::open(&source, &output).unwrap();
        let guard = WriterGuard::acquire(&reopened).unwrap();
        let preview = guard.read_recovery(&report.record).unwrap();
        assert_eq!(preview.original, original);
        assert_eq!(preview.current_hash, Some(second.hash));
        let journal = source.join(".policyloop/journal").join(&report.record);
        let saved_record = fs::read(&journal).unwrap();
        fs::write(
            source.join("content/policy.md"),
            original.replace("Original", "External"),
        )
        .unwrap();
        assert!(guard
            .restore_previewed_recovery(&report.record, preview.record_hash, second.hash)
            .is_err());
        assert!(guard
            .read_document(path)
            .unwrap()
            .text
            .ends_with("External"));
        fs::write(source.join("content/policy.md"), &next).unwrap();
        let mut changed_record = saved_record.clone();
        changed_record.push(b'\n');
        fs::write(&journal, changed_record).unwrap();
        assert!(guard
            .restore_previewed_recovery(&report.record, preview.record_hash, second.hash)
            .is_err());
        assert_eq!(guard.read_document(path).unwrap().text, next);
        fs::write(&journal, &saved_record).unwrap();
        let restored = guard
            .restore_previewed_recovery(&report.record, preview.record_hash, second.hash)
            .unwrap();
        assert_eq!(restored.text, original);
        assert_eq!(fs::read(&journal).unwrap(), saved_record);
        let reports = guard.inspect_recovery().unwrap();
        assert_eq!(reports.len(), 2);
        assert!(reports
            .iter()
            .any(|r| guard.read_recovery(&r.record).unwrap().original == next));
        assert_eq!(
            fs::read_to_string(output.join("current.pdf")).unwrap(),
            "Published"
        );
        assert!(guard.read_recovery("../workspace.yaml").is_err());
        assert!(guard.read_recovery("before-../escape.yaml").is_err());
        // Simulate interruption after recording intent but before replacing the draft.
        let pending = guard
            .recovery_copy(path, original, "Interrupted replacement")
            .unwrap();
        fs::write(
            source.join(".policyloop/journal/before-incomplete.tmp"),
            "broken: [",
        )
        .unwrap();
        fs::write(
            source.join(".policyloop/journal/before-corrupt.yaml"),
            "broken: [",
        )
        .unwrap();
        drop(guard);
        let guard = WriterGuard::acquire(&reopened).unwrap();
        assert_eq!(guard.read_document(path).unwrap().text, original);
        let reports = guard.inspect_recovery().unwrap();
        assert_eq!(reports.len(), 4);
        assert!(reports.iter().any(
            |r| r.record == pending.file_name().unwrap().to_str().unwrap()
                && r.status == "OriginalPresent"
        ));
        assert!(reports.iter().any(|r| r.status == "InvalidRecord"));
    }
}

#[derive(serde::Deserialize)]
struct SavedRecord {
    schema_version: u32,
    path: PathBuf,
    original: String,
    replacement_hash: Option<[u8; 32]>,
}
#[derive(serde::Serialize)]
pub struct RecoveryReport {
    pub record: String,
    pub path: PathBuf,
    pub status: String,
    pub replacement_hash: Option<[u8; 32]>,
}
#[derive(serde::Serialize)]
pub struct RecoveryPreview {
    pub path: PathBuf,
    pub original: String,
    pub record_hash: [u8; 32],
    pub current_hash: Option<[u8; 32]>,
}
impl WriterGuard {
    fn recovery_directory(&self) -> io::Result<PathBuf> {
        let directory = self.source.join(".policyloop/journal");
        let meta = fs::symlink_metadata(&directory)?;
        if !meta.is_dir()
            || meta.file_type().is_symlink()
            || !fs::canonicalize(&directory)?.starts_with(&self.source)
        {
            return Err(io::Error::other("Invalid recovery directory"));
        }
        Ok(directory)
    }
    fn load_recovery(&self, name: &str) -> io::Result<(SavedRecord, [u8; 32])> {
        use std::io::Read;
        crate::paths::validate_component(name)?;
        if !name.starts_with("before-") || !name.ends_with(".yaml") || name.contains('/') {
            return Err(io::Error::other("Invalid recovery record name"));
        }
        let path = self.recovery_directory()?.join(name);
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err(io::Error::other("Invalid recovery record file"));
        }
        let mut yaml = String::new();
        fs::File::open(path)?
            .take(32 * 1024 * 1024 + 1)
            .read_to_string(&mut yaml)?;
        if yaml.len() > 32 * 1024 * 1024 {
            return Err(io::Error::other("Recovery record too large"));
        }
        let record: SavedRecord = serde_yaml::from_str(&yaml).map_err(io::Error::other)?;
        if record.schema_version != 1 {
            return Err(io::Error::other("Unknown recovery schema"));
        }
        Ok((record, sha2::Sha256::digest(yaml.as_bytes()).into()))
    }
    pub fn read_recovery(&self, name: &str) -> io::Result<RecoveryPreview> {
        let (record, record_hash) = self.load_recovery(name)?;
        let current_hash = self
            .read_document(&record.path)
            .ok()
            .map(|current| current.hash);
        Ok(RecoveryPreview {
            path: record.path,
            original: record.original,
            record_hash,
            current_hash,
        })
    }
    pub fn restore_previewed_recovery(
        &self,
        name: &str,
        expected_record: [u8; 32],
        expected: [u8; 32],
    ) -> io::Result<crate::documents::DocumentSnapshot> {
        let (record, record_hash) = self.load_recovery(name)?;
        if record_hash != expected_record {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "Recovery record changed since preview",
            ));
        }
        // Reuse managed writes so identity validation, hash conflicts and a new
        // recovery copy protect the current draft before restoring the old bytes.
        self.replace_managed_document(&record.path, expected, &record.original)
    }
    pub fn inspect_recovery(&self) -> io::Result<Vec<RecoveryReport>> {
        let directory = self.recovery_directory()?;
        let mut reports = Vec::new();
        for (i, entry) in fs::read_dir(directory)?.enumerate() {
            if i >= 10000 {
                return Err(io::Error::other("Recovery record limit exceeded"));
            }
            let entry = entry?;
            if !entry.file_type()?.is_file()
                || entry.path().extension().and_then(|s| s.to_str()) != Some("yaml")
            {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| io::Error::other("Invalid recovery filename"))?;
            let (record, _) = match self.load_recovery(&name) {
                Ok(record) => record,
                Err(_) => {
                    reports.push(RecoveryReport {
                        record: name,
                        path: PathBuf::new(),
                        status: "InvalidRecord".into(),
                        replacement_hash: None,
                    });
                    continue;
                }
            };
            let status = match (self.read_document(&record.path), record.replacement_hash) {
                (Ok(current), Some(next)) => format!(
                    "{:?}",
                    classify(
                        current.hash,
                        sha2::Sha256::digest(record.original.as_bytes()).into(),
                        next
                    )
                ),
                (Ok(_), None) => "LegacyRecord".into(),
                (Err(_), _) => "Unavailable".into(),
            };
            reports.push(RecoveryReport {
                record: entry.file_name().to_string_lossy().into_owned(),
                path: record.path,
                status,
                replacement_hash: record.replacement_hash,
            });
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
