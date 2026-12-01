//! Private, append-only source checkpoints. Not approved publication snapshots.
use crate::{library::metadata_field, locking::WriterGuard};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Revision {
    pub schema_version: u32,
    pub id: String,
    pub number: u64,
    pub hash: [u8; 32],
    pub summary: String,
    pub source: String,
}
fn key(id: &str) -> String {
    Sha256::digest(id.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join("")
}
pub(crate) fn directory(guard: &WriterGuard, id: &str, create: bool) -> io::Result<PathBuf> {
    let root = guard.source.join("history");
    let meta = fs::symlink_metadata(&root)?;
    if !meta.is_dir()
        || meta.file_type().is_symlink()
        || !fs::canonicalize(&root)?.starts_with(&guard.source)
    {
        return Err(io::Error::other("Invalid history root"));
    }
    let path = root.join(key(id));
    if create {
        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    let meta = fs::symlink_metadata(&path)?;
    if !meta.is_dir()
        || meta.file_type().is_symlink()
        || !fs::canonicalize(&path)?.starts_with(&root)
    {
        return Err(io::Error::other("Invalid revision directory"));
    }
    Ok(path)
}
impl WriterGuard {
    pub fn revisions(&self, id: &str) -> io::Result<Vec<Revision>> {
        let dir = match directory(self, id, false) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(e),
        };
        let mut result = Vec::new();
        let mut total = 0usize;
        for (i, entry) in fs::read_dir(dir)?.enumerate() {
            if i >= 1000 {
                return Err(io::Error::other("Revision limit exceeded"));
            }
            let entry = entry?;
            if entry.path().extension().and_then(|s| s.to_str()) != Some("yaml") {
                continue;
            }
            if !entry.file_type()?.is_file() {
                return Err(io::Error::other("Invalid revision file"));
            }
            let mut yaml = String::new();
            fs::File::open(entry.path())?
                .take(32 * 1024 * 1024 + 1)
                .read_to_string(&mut yaml)?;
            if yaml.len() > 32 * 1024 * 1024 {
                return Err(io::Error::other("Revision too large"));
            }
            total = total
                .checked_add(yaml.len())
                .ok_or_else(|| io::Error::other("History size overflow"))?;
            if total > 64 * 1024 * 1024 {
                return Err(io::Error::other("History exceeds aggregate read limit"));
            }
            let rev: Revision = serde_yaml::from_str(&yaml).map_err(io::Error::other)?;
            let hash: [u8; 32] = Sha256::digest(rev.source.as_bytes()).into();
            if rev.schema_version != 1
                || rev.id != id
                || rev.hash != hash
                || entry.file_name().to_string_lossy() != format!("{:020}.yaml", rev.number)
            {
                return Err(io::Error::other("Revision integrity failure"));
            }
            result.push(rev);
        }
        result.sort_by_key(|r| r.number);
        Ok(result)
    }
    pub fn checkpoint(
        &self,
        path: &Path,
        expected: [u8; 32],
        summary: &str,
    ) -> io::Result<Revision> {
        if summary.trim().is_empty() || summary.len() > 2000 {
            return Err(io::Error::other(
                "Revision summary required (maximum 2000 bytes)",
            ));
        }
        let snapshot = self.read_document(path)?;
        if snapshot.hash != expected {
            return Err(io::Error::other("Document changed externally"));
        }
        self.validate_managed_document(path, &snapshot.text, true)?;
        let id =
            metadata_field(&snapshot.text, "id").ok_or_else(|| io::Error::other("Missing ID"))?;
        let dir = directory(self, &id, true)?;
        let previous = self.revisions(&id)?;
        let number = previous.last().map_or(Ok(1), |r| {
            r.number
                .checked_add(1)
                .ok_or_else(|| io::Error::other("Revision overflow"))
        })?;
        let rev = Revision {
            schema_version: 1,
            id,
            number,
            hash: snapshot.hash,
            summary: summary.into(),
            source: snapshot.text,
        };
        let mut staged = tempfile::NamedTempFile::new_in(&dir)?;
        staged.write_all(
            serde_yaml::to_string(&rev)
                .map_err(io::Error::other)?
                .as_bytes(),
        )?;
        staged.as_file().sync_all()?;
        staged
            .persist_noclobber(dir.join(format!("{number:020}.yaml")))
            .map_err(|e| e.error)?;
        Ok(rev)
    }
}

impl WriterGuard {
    pub fn restore_checkpoint(
        &self,
        path: &Path,
        expected: [u8; 32],
        number: u64,
    ) -> io::Result<crate::documents::DocumentSnapshot> {
        let current = self.read_document(path)?;
        if current.hash != expected {
            return Err(io::Error::other("Document changed externally"));
        }
        let id =
            metadata_field(&current.text, "id").ok_or_else(|| io::Error::other("Missing ID"))?;
        let revision = self
            .revisions(&id)?
            .into_iter()
            .find(|r| r.number == number)
            .ok_or_else(|| io::Error::other("Revision not found"))?;
        self.replace_managed_document(path, expected, &revision.source)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_preserves_prior_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let ws = crate::workspace::Workspace::initialise(&source, &output, "Test").unwrap();
        let guard = WriterGuard::acquire(&ws).unwrap();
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
        let path = Path::new("a.md");
        let original = "---\nid: A\ntitle: A\ncollection: policies\n---\nOriginal";
        let first = guard.create_managed_document(path, original).unwrap();
        assert_eq!(
            guard
                .checkpoint(path, first.hash, "Initial")
                .unwrap()
                .number,
            1
        );
        let second = guard
            .replace_managed_document(path, first.hash, &original.replace("Original", "Updated"))
            .unwrap();
        assert!(guard.checkpoint(path, first.hash, "Stale").is_err());
        assert_eq!(
            guard
                .checkpoint(path, second.hash, "Update")
                .unwrap()
                .number,
            2
        );
        assert_eq!(guard.revisions("A").unwrap()[0].source, original);
        assert!(guard.restore_checkpoint(path, first.hash, 1).is_err());
        assert_eq!(
            guard.restore_checkpoint(path, second.hash, 1).unwrap().text,
            original
        );
        assert_eq!(guard.revisions("A").unwrap().len(), 2);
        assert!(guard.review_request("A", 1).unwrap().is_none());
        let request = guard.request_review("A", 1, "Local reviewer").unwrap();
        assert_eq!(request.hash, first.hash);
        assert!(guard.request_review("A", 1, "Another reviewer").is_err());
        assert_eq!(
            guard.review_request("A", 1).unwrap().unwrap().reviewer,
            "Local reviewer"
        );
        assert!(guard.request_review("A", 99, "Local reviewer").is_err());
        assert!(!guard.returned("A", 1).unwrap());
        assert!(guard.return_to_draft("A", 2, "Changes needed").is_err());
        guard.return_to_draft("A", 1, "Changes needed").unwrap();
        assert!(guard.returned("A", 1).unwrap());
        assert!(guard.return_to_draft("A", 1, "Again").is_err());
        assert_eq!(fs::read_dir(output).unwrap().count(), 0);
    }
}
