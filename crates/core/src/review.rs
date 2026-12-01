//! Review requests bind to private checkpoints, not mutable working files.
//! Approval deliberately unavailable until substantive dependency pinning exists.
use crate::{locking::WriterGuard, revisions::directory};
use std::{
    fs,
    io::{self, Read, Write},
};
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ReviewRequest {
    pub schema_version: u32,
    pub id: String,
    pub number: u64,
    pub hash: [u8; 32],
    pub reviewer: String,
    pub requested_at_unix: u64,
}
impl WriterGuard {
    pub fn request_review(
        &self,
        id: &str,
        number: u64,
        reviewer: &str,
    ) -> io::Result<ReviewRequest> {
        if reviewer.trim().is_empty()
            || reviewer.len() > 240
            || reviewer.chars().any(char::is_control)
        {
            return Err(io::Error::other("Invalid reviewer"));
        }
        let revision = self
            .revisions(id)?
            .into_iter()
            .find(|r| r.number == number)
            .ok_or_else(|| io::Error::other("Checkpoint not found"))?;
        let request = ReviewRequest {
            schema_version: 1,
            id: id.into(),
            number,
            hash: revision.hash,
            reviewer: reviewer.into(),
            requested_at_unix: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(io::Error::other)?
                .as_secs(),
        };
        let dir = directory(self, id, false)?;
        let mut staged = tempfile::NamedTempFile::new_in(&dir)?;
        staged.write_all(
            serde_yaml::to_string(&request)
                .map_err(io::Error::other)?
                .as_bytes(),
        )?;
        staged.as_file().sync_all()?;
        staged
            .persist_noclobber(dir.join(format!("{number:020}.review")))
            .map_err(|e| e.error)?;
        Ok(request)
    }
    pub fn review_request(&self, id: &str, number: u64) -> io::Result<Option<ReviewRequest>> {
        let revision = self
            .revisions(id)?
            .into_iter()
            .find(|r| r.number == number)
            .ok_or_else(|| io::Error::other("Checkpoint not found"))?;
        let path = directory(self, id, false)?.join(format!("{number:020}.review"));
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err(io::Error::other("Invalid review record"));
        }
        let mut yaml = String::new();
        fs::File::open(path)?
            .take(65537)
            .read_to_string(&mut yaml)?;
        if yaml.len() > 65536 {
            return Err(io::Error::other("Review record too large"));
        }
        let request: ReviewRequest = serde_yaml::from_str(&yaml).map_err(io::Error::other)?;
        if request.schema_version != 1
            || request.id != id
            || request.number != number
            || request.hash != revision.hash
        {
            return Err(io::Error::other("Review record integrity failure"));
        }
        Ok(Some(request))
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct ReturnDecision {
    pub schema_version: u32,
    pub id: String,
    pub number: u64,
    pub hash: [u8; 32],
    pub reason: String,
}
impl WriterGuard {
    pub fn return_to_draft(
        &self,
        id: &str,
        number: u64,
        reason: &str,
    ) -> io::Result<ReturnDecision> {
        if reason.trim().is_empty() || reason.len() > 2000 {
            return Err(io::Error::other("Return reason required"));
        }
        let request = self
            .review_request(id, number)?
            .ok_or_else(|| io::Error::other("No review request"))?;
        let decision = ReturnDecision {
            schema_version: 1,
            id: id.into(),
            number,
            hash: request.hash,
            reason: reason.into(),
        };
        let dir = directory(self, id, false)?;
        let mut staged = tempfile::NamedTempFile::new_in(&dir)?;
        staged.write_all(
            serde_yaml::to_string(&decision)
                .map_err(io::Error::other)?
                .as_bytes(),
        )?;
        staged.as_file().sync_all()?;
        staged
            .persist_noclobber(dir.join(format!("{number:020}.returned")))
            .map_err(|e| e.error)?;
        Ok(decision)
    }
    pub fn returned(&self, id: &str, number: u64) -> io::Result<bool> {
        let path = directory(self, id, false)?.join(format!("{number:020}.returned"));
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(e),
        };
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err(io::Error::other("Invalid return record"));
        }
        let mut yaml = String::new();
        fs::File::open(path)?
            .take(65537)
            .read_to_string(&mut yaml)?;
        if yaml.len() > 65536 {
            return Err(io::Error::other("Return record too large"));
        }
        let d: ReturnDecision = serde_yaml::from_str(&yaml).map_err(io::Error::other)?;
        let r = self
            .review_request(id, number)?
            .ok_or_else(|| io::Error::other("Missing review request"))?;
        if d.schema_version != 1 || d.id != id || d.number != number || d.hash != r.hash {
            return Err(io::Error::other("Return record integrity failure"));
        }
        Ok(true)
    }
}
