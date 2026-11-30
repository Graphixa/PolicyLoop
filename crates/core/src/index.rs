//! Disposable SQLite projection; source files remain authoritative.
use crate::library::Entry;
use rusqlite::{params, Connection};
pub fn rebuild(db: &mut Connection, entries: &[Entry]) -> rusqlite::Result<()> {
    let tx = db.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS documents(path TEXT PRIMARY KEY,title TEXT NOT NULL,id TEXT,duplicate_id INTEGER NOT NULL); DELETE FROM documents;")?;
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
    pub fn new(root: &std::path::Path) -> rusqlite::Result<Self> {
        Ok(Self {
            db: Connection::open_in_memory()?,
            monitor: crate::monitor::Monitor::start(root).ok(),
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
            rebuild(&mut self.db, &guard.list_documents()?).map_err(std::io::Error::other)?;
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
