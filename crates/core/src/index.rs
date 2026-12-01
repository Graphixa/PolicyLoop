//! Disposable SQLite projection; source files remain authoritative.
use crate::library::Entry;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};
pub fn rebuild(db: &mut Connection, entries: &[Entry]) -> rusqlite::Result<()> {
    let tx = db.transaction()?;
    tx.execute_batch("DROP TABLE IF EXISTS documents; CREATE TABLE documents(path TEXT PRIMARY KEY,title TEXT NOT NULL,id TEXT,duplicate_id INTEGER NOT NULL);")?;
    for e in entries {
        tx.execute(
            "INSERT INTO documents VALUES (?1,?2,?3,?4)",
            params![
                e.path.to_string_lossy().as_ref(),
                e.title,
                e.id,
                e.duplicate_id
            ],
        )?;
    }
    tx.commit()
}

pub fn read_entries(db: &Connection) -> rusqlite::Result<Vec<Entry>> {
    let mut stmt = db.prepare("SELECT path,title,id,duplicate_id FROM documents ORDER BY path")?;
    let rows = stmt.query_map([], |r| {
        Ok(Entry {
            path: std::path::PathBuf::from(r.get::<_, String>(0)?),
            title: r.get(1)?,
            id: r.get(2)?,
            duplicate_id: r.get(3)?,
        })
    })?;
    rows.collect()
}
pub struct LibraryCache {
    db: Connection,
    monitor: Option<crate::monitor::Monitor>,
    valid: bool,
    last_scan: Option<std::time::Instant>,
}
impl LibraryCache {
    /// The app supplies an existing local cache directory outside both workspace roots.
    pub fn open(workspace: &crate::workspace::Workspace, cache_dir: &Path) -> io::Result<Self> {
        let private = crate::WorkspaceRoots::open(&workspace.roots.source, cache_dir)?;
        crate::WorkspaceRoots::open(&workspace.roots.output, cache_dir)?;
        let key = Sha256::digest(private.source.as_os_str().as_encoded_bytes());
        let path = private.output.join(format!("{key:x}.sqlite"));
        match fs::symlink_metadata(&path) {
            Ok(meta) if !meta.is_file() || meta.file_type().is_symlink() => {
                return Err(io::Error::other("Invalid cache file"))
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
        let mut db = Connection::open(&path).map_err(io::Error::other)?;
        let healthy = db.query_row("PRAGMA quick_check(1)", [], |row| row.get::<_, String>(0));
        if healthy.as_deref().ok() != Some("ok") {
            drop(db);
            fs::remove_file(&path)?;
            db = Connection::open(&path).map_err(io::Error::other)?;
        }
        Ok(Self {
            db,
            monitor: crate::monitor::Monitor::start(&workspace.roots.source.join("content")).ok(),
            valid: false,
            last_scan: None,
        })
    }
    pub fn new(root: &std::path::Path) -> rusqlite::Result<Self> {
        Ok(Self {
            db: Connection::open_in_memory()?,
            monitor: crate::monitor::Monitor::start(root).ok(),
            valid: false,
            last_scan: None,
        })
    }
    /// Open a disposable on-disk projection. Never trust persisted rows before a fresh scan.
    pub fn persistent(root: &std::path::Path) -> rusqlite::Result<Self> {
        let cache = root.join(".policyloop/index.sqlite");
        let safe = std::fs::symlink_metadata(root.join(".policyloop"))
            .is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
            && match std::fs::symlink_metadata(&cache) {
                Ok(m) => m.is_file() && !m.file_type().is_symlink(),
                Err(e) => e.kind() == std::io::ErrorKind::NotFound,
            };
        let db = if safe {
            Connection::open(&cache).or_else(|_| Connection::open_in_memory())?
        } else {
            Connection::open_in_memory()?
        };
        Ok(Self {
            db,
            monitor: crate::monitor::Monitor::start(&root.join("content")).ok(),
            valid: false,
            last_scan: None,
        })
    }
    pub fn entries(
        &mut self,
        guard: &crate::locking::WriterGuard,
        force: bool,
    ) -> std::io::Result<Vec<Entry>> {
        let dirty = self.monitor.as_ref().is_none_or(|m| m.take_dirty());
        let expired = self
            .last_scan
            .is_none_or(|t| t.elapsed() >= std::time::Duration::from_secs(30));
        if force || dirty || !self.valid || expired {
            self.valid = false;
            let entries = guard.list_documents()?;
            if rebuild(&mut self.db, &entries).is_err() {
                self.db = Connection::open_in_memory().map_err(std::io::Error::other)?;
                rebuild(&mut self.db, &entries).map_err(std::io::Error::other)?;
            }
            self.valid = true;
            self.last_scan = Some(std::time::Instant::now());
        }
        read_entries(&self.db).map_err(std::io::Error::other)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistent_cache_rebuilds_after_restart_deletion_corruption_and_external_edits() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        let local = temp.path().join("local-cache");
        for path in [&source, &output, &local] {
            fs::create_dir(path).unwrap();
        }
        let workspace = crate::workspace::Workspace::initialise(&source, &output, "Test").unwrap();
        let guard = crate::locking::WriterGuard::acquire(&workspace).unwrap();
        let document = source.join("content/policy.md");
        fs::write(&document, "---\ntitle: Original\n---\nBody").unwrap();
        let mut cache = LibraryCache::open(&workspace, &local).unwrap();
        assert!(
            cache.monitor.is_some(),
            "Native watcher must start for this regression"
        );
        assert_eq!(cache.entries(&guard, false).unwrap()[0].title, "Original");
        fs::write(&document, "---\ntitle: External edit\n---\nBody").unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if cache.entries(&guard, false).unwrap()[0].title == "External edit" {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "Watcher failed to invalidate cached entries"
            );
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        drop(cache);
        let cache_file = fs::read_dir(&local)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let stored = Connection::open(&cache_file).unwrap();
        assert_eq!(read_entries(&stored).unwrap()[0].title, "External edit");
        drop(stored);
        for corrupt in [false, true] {
            if corrupt {
                fs::write(&cache_file, "Not SQLite").unwrap();
            } else {
                fs::remove_file(&cache_file).unwrap();
            }
            let mut reopened = LibraryCache::open(&workspace, &local).unwrap();
            assert_eq!(
                reopened.entries(&guard, false).unwrap()[0].title,
                "External edit"
            );
            assert_eq!(
                fs::read_to_string(&document).unwrap(),
                "---\ntitle: External edit\n---\nBody"
            );
        }
        assert!(LibraryCache::open(&workspace, &source).is_err());
        assert!(LibraryCache::open(&workspace, &output).is_err());
        assert_eq!(fs::read_dir(output).unwrap().count(), 0);
    }
    #[test]
    fn rebuild_removes_stale_entries() {
        let mut db = Connection::open_in_memory().unwrap();
        rebuild(
            &mut db,
            &[Entry {
                path: "a.md".into(),
                title: "A".into(),
                id: Some("A".into()),
                duplicate_id: false,
            }],
        )
        .unwrap();
        assert_eq!(
            db.query_row("SELECT count(*) FROM documents", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            1
        );
        rebuild(&mut db, &[]).unwrap();
        assert_eq!(
            db.query_row("SELECT count(*) FROM documents", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}
