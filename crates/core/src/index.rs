//! Disposable SQLite projection; source files remain authoritative.
use crate::library::Entry;
use rusqlite::{Connection,params};
pub fn rebuild(db: &mut Connection, entries: &[Entry]) -> rusqlite::Result<()> {
    let tx=db.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS documents(path TEXT PRIMARY KEY,title TEXT NOT NULL,id TEXT,duplicate_id INTEGER NOT NULL); DELETE FROM documents;")?;
    for e in entries { tx.execute("INSERT INTO documents VALUES (?1,?2,?3,?4)",params![e.path.to_string_lossy().as_ref(),e.title,e.id,e.duplicate_id])?; }
    tx.commit()
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn rebuild_removes_stale_entries() {
 let mut db=Connection::open_in_memory().unwrap();
 rebuild(&mut db,&[Entry{path:"a.md".into(),title:"A".into(),id:Some("A".into()),duplicate_id:false}]).unwrap();
 assert_eq!(db.query_row("SELECT count(*) FROM documents",[],|r|r.get::<_,i64>(0)).unwrap(),1);
 rebuild(&mut db,&[]).unwrap();
 assert_eq!(db.query_row("SELECT count(*) FROM documents",[],|r|r.get::<_,i64>(0)).unwrap(),0);
 }
}
