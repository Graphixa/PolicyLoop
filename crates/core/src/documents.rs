//! Preliminary bounded document persistence for cooperative local writers.
//! External editors are not bound by the lock; hash checks cannot eliminate
//! the race between the final check and replacement.
use crate::locking::WriterGuard;
use sha2::{Digest, Sha256};
use std::{fs, io::{self, Read, Write}, path::{Component, Path, PathBuf}};

const LIMIT: usize = 4 * 1024 * 1024;
#[derive(Debug)]
pub struct DocumentSnapshot {
    pub text: String,
    pub hash: [u8; 32],
}
fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn portable_component(name:&str)->bool{
 let stem=name.split('.').next().unwrap_or("").trim_end_matches(' ').to_uppercase();
 !name.is_empty()&&!name.contains([':', '\\', '/', '<', '>', '"', '|', '?', '*'])&&!name.chars().any(char::is_control)&&!name.ends_with('.')&&!name.ends_with(' ')&&!matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"CONIN$"|"CONOUT$"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9"|"COM¹"|"COM²"|"COM³"|"LPT¹"|"LPT²"|"LPT³")
}
fn document_path(guard: &WriterGuard, relative: &Path) -> io::Result<PathBuf> {
    if relative.extension().and_then(|s| s.to_str()) != Some("md") {
        return Err(invalid("Expected a Markdown document"));
    }
    let mut path = guard.source.join("content");
    let meta = fs::symlink_metadata(&path)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(invalid("Invalid content directory"));
    }
    let mut parts = relative.components().peekable();
    while let Some(part) = parts.next() {
        let Component::Normal(name) = part else { return Err(invalid("Invalid relative path")); };
        // Reject Windows alternate streams and ambiguous names on every platform.
        let name = name.to_str().ok_or_else(|| invalid("Non-UTF-8 path"))?;
        if !portable_component(name) {
            return Err(invalid("Ambiguous path component"));
        }
        path.push(name);
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() || (parts.peek().is_some() && !meta.is_dir()) || (parts.peek().is_none() && !meta.is_file()) {
            return Err(invalid("Invalid document path"));
        }
    }
    if !fs::canonicalize(&path)?.starts_with(guard.source.join("content")) {
        return Err(invalid("Document escapes content directory"));
    }
    Ok(path)
}
fn read(path: &Path) -> io::Result<DocumentSnapshot> {
    let mut bytes = Vec::new();
    fs::File::open(path)?.take((LIMIT + 1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > LIMIT { return Err(invalid("Document exceeds size limit")); }
    let hash = Sha256::digest(&bytes).into();
    let text = String::from_utf8(bytes).map_err(|_| invalid("Invalid UTF-8 document"))?;
    Ok(DocumentSnapshot { text, hash })
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum SavePoint { RecoveryWritten, StagedSynced, BeforeReplace }
impl WriterGuard {
    pub fn read_document(&self, relative: &Path) -> io::Result<DocumentSnapshot> {
        read(&document_path(self, relative)?)
    }
    /// Replace an existing document only if its bytes match the caller's snapshot.
    pub fn replace_document(&self, relative: &Path, expected: [u8; 32], text: &str) -> io::Result<DocumentSnapshot> {
        self.replace_document_with_hook(relative,expected,text, |_| Ok(()))
    }
    fn replace_document_with_hook(&self, relative:&Path, expected:[u8;32], text:&str, mut hook:impl FnMut(SavePoint)->io::Result<()>) -> io::Result<DocumentSnapshot> {
        if text.len() > LIMIT { return Err(invalid("Document exceeds size limit")); }
        let path = document_path(self, relative)?;
        let conflict = || io::Error::new(io::ErrorKind::WouldBlock, "Document changed externally");
        let original = read(&path)?;
        if original.hash != expected { return Err(conflict()); }
        self.recovery_copy(relative, &original.text, text)?;
        hook(SavePoint::RecoveryWritten)?;
        let mut staged = tempfile::NamedTempFile::new_in(path.parent().ok_or_else(|| invalid("Missing parent"))?)?;
        staged.write_all(text.as_bytes())?;
        staged.as_file().set_permissions(fs::metadata(&path)?.permissions())?;
        staged.as_file().sync_all()?;
        hook(SavePoint::StagedSynced)?;
        hook(SavePoint::BeforeReplace)?;
        if document_path(self, relative)? != path || read(&path)?.hash != expected { return Err(conflict()); }
        staged.persist(&path).map_err(|e| e.error)?;
        Ok(DocumentSnapshot { text: text.into(), hash: Sha256::digest(text.as_bytes()).into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Workspace;
    #[test]
    fn replaces_matching_snapshot_and_rejects_stale_snapshot() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Test").unwrap();
        let path = source.join("content/policy.md");
        fs::write(&path, "Original").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let relative = Path::new("policy.md");
        let initial = guard.read_document(relative).unwrap();
        let saved = guard.replace_document(relative, initial.hash, "Updated").unwrap();
        assert_eq!(guard.read_document(relative).unwrap().hash, saved.hash);
        let records: Vec<_> = fs::read_dir(source.join(".policyloop/journal")).unwrap().collect();
        assert_eq!(records.len(), 1);
        assert_eq!(guard.inspect_recovery().unwrap()[0].status, "ReplacementPresent");
        assert!(fs::read_to_string(records[0].as_ref().unwrap().path()).unwrap().contains("Original"));
        fs::write(&path, "External edit").unwrap();
        assert_eq!(guard.replace_document(relative, saved.hash, "Overwrite").unwrap_err().kind(), io::ErrorKind::WouldBlock);
        assert_eq!(fs::read_to_string(&path).unwrap(), "External edit");
        assert!(guard.read_document(Path::new("../workspace.yaml")).is_err());
        assert!(guard.read_document(Path::new("../outside.md")).is_err());
    }
}

impl WriterGuard {
    /// Create a new document in an existing content directory, without replacing
    /// any existing file. Directory creation is deliberately a separate operation.
    pub fn create_document(&self, relative: &Path, text: &str) -> io::Result<DocumentSnapshot> {
        if text.len() > LIMIT { return Err(invalid("Document exceeds size limit")); }
        if relative.extension().and_then(|s| s.to_str()) != Some("md") {
            return Err(invalid("Expected a Markdown document"));
        }
        let root = self.source.join("content");
        let mut path = root.clone();
        let meta = fs::symlink_metadata(&root)?;
        if !meta.is_dir() || meta.file_type().is_symlink() { return Err(invalid("Invalid content directory")); }
        let mut parts = relative.components().peekable();
        while let Some(part) = parts.next() {
            let Component::Normal(name) = part else { return Err(invalid("Invalid relative path")); };
            let name = name.to_str().ok_or_else(|| invalid("Non-UTF-8 path"))?;
            if !portable_component(name) {
                return Err(invalid("Ambiguous path component"));
            }
            path.push(name);
            if parts.peek().is_some() {
                let meta = fs::symlink_metadata(&path)?;
                if !meta.is_dir() || meta.file_type().is_symlink() { return Err(invalid("Invalid parent directory")); }
            }
        }
        let parent = path.parent().ok_or_else(|| invalid("Missing parent"))?;
        if !fs::canonicalize(parent)?.starts_with(&root) { return Err(invalid("Document escapes content directory")); }
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        staged.write_all(text.as_bytes())?;
        staged.as_file().sync_all()?;
        staged.persist_noclobber(&path).map_err(|e| e.error)?;
        Ok(DocumentSnapshot { text: text.into(), hash: Sha256::digest(text.as_bytes()).into() })
    }
}

#[cfg(test)]
mod creation_tests {
    use super::*;
    use crate::workspace::Workspace;
    #[test]
    fn creates_without_clobbering_and_rejects_unsafe_paths() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Test").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        let relative = Path::new("policy.md");
        let created = guard.create_document(relative, "Original").unwrap();
        assert_eq!(guard.read_document(relative).unwrap().hash, created.hash);
        assert!(guard.create_document(relative, "Replacement").is_err());
        assert_eq!(guard.read_document(relative).unwrap().text, "Original");
        for path in ["../outside.md", "missing/policy.md", "policy.pdf", "file:stream.md"] {
            assert!(guard.create_document(Path::new(path), "Rejected").is_err(), "{path}");
        }
        assert_eq!(fs::read_dir(output).unwrap().count(), 0);
    }
}

impl WriterGuard {
    /// Rename within the same directory so relative asset references retain their meaning.
    /// A hard link reserves the destination without clobbering existing files.
    /// If interrupted before removal, both names retain the original bytes.
    pub fn rename_document(&self, from: &Path, to: &Path, expected: [u8;32]) -> io::Result<DocumentSnapshot> {
        if from == to || from.parent() != to.parent() || to.extension().and_then(|s|s.to_str()) != Some("md") {
            return Err(invalid("Rename requires a different Markdown filename in the same directory"));
        }
        let old = document_path(self, from)?;
        let name = to.file_name().and_then(|s|s.to_str()).ok_or_else(||invalid("Invalid destination name"))?;
        if !portable_component(name) {
            return Err(invalid("Ambiguous destination name"));
        }
        let new = old.with_file_name(name);
        let snapshot = read(&old)?;
        if snapshot.hash != expected { return Err(io::Error::new(io::ErrorKind::WouldBlock,"Document changed externally")); }
        fs::hard_link(&old,&new)?;
        // Leave both names intact on conflict rather than deleting potentially changed data.
        if document_path(self,from)? != old || document_path(self,to)? != new || read(&old)?.hash != expected || read(&new)?.hash != expected {
            return Err(io::Error::new(io::ErrorKind::WouldBlock,"Rename interrupted; inspect both document paths"));
        }
        fs::remove_file(&old)?;
        Ok(snapshot)
    }
    /// Complete a same-directory rename left with both paths after interruption.
    /// Requires identical expected bytes at source and destination — matching
    /// destination alone never authorises deleting a different source.
    pub fn resume_rename_document(&self, from: &Path, to: &Path, expected: [u8;32]) -> io::Result<DocumentSnapshot> {
        if from == to || from.parent() != to.parent() {
            return Err(invalid("Rename resume requires both names in the same directory"));
        }
        let old = document_path(self, from)?;
        let new = document_path(self, to)?;
        let source = read(&old)?;
        let dest = read(&new)?;
        if source.hash != expected || dest.hash != expected || source.text != dest.text {
            return Err(io::Error::new(io::ErrorKind::WouldBlock,"Rename conflict; inspect both document paths"));
        }
        fs::remove_file(&old)?;
        if read(&new)?.hash != expected {
            return Err(io::Error::new(io::ErrorKind::WouldBlock,"Destination changed during rename resume"));
        }
        Ok(dest)
    }
}
#[cfg(test)]
mod rename_tests {
    use super::*;
    #[test]
    fn renames_without_clobbering_or_changing_bytes() {
        let temp=tempfile::tempdir().unwrap();
        let source=temp.path().join("private");
        let output=temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace=crate::workspace::Workspace::initialise(&source,&output,"Test").unwrap();
        let guard=WriterGuard::acquire(&workspace).unwrap();
        let a=Path::new("a.md");
        let b=Path::new("b.md");
        let c=Path::new("c.md");
        let snapshot=guard.create_document(a,"Original").unwrap();
        guard.create_document(b,"Existing").unwrap();
        assert!(guard.rename_document(a,b,snapshot.hash).is_err());
        assert!(guard.rename_document(a,c,[0;32]).is_err());
        assert!(guard.rename_document(a,Path::new("../outside.md"),snapshot.hash).is_err());
        assert_eq!(guard.rename_document(a,c,snapshot.hash).unwrap().hash,snapshot.hash);
        assert!(guard.read_document(a).is_err());
        assert_eq!(guard.read_document(c).unwrap().text,"Original");
        assert_eq!(guard.read_document(b).unwrap().text,"Existing");
    }
    #[test]
    fn resume_completes_interrupted_same_directory_rename() {
        let temp=tempfile::tempdir().unwrap();
        let source=temp.path().join("private");
        let output=temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace=crate::workspace::Workspace::initialise(&source,&output,"Test").unwrap();
        let guard=WriterGuard::acquire(&workspace).unwrap();
        let a=Path::new("a.md");
        let b=Path::new("b.md");
        let snap=guard.create_document(a,"Original").unwrap();
        let old=document_path(&guard,a).unwrap();
        let new=old.with_file_name("b.md");
        fs::hard_link(&old,&new).unwrap();
        assert!(guard.resume_rename_document(a,b,[0;32]).is_err());
        assert_eq!(guard.resume_rename_document(a,b,snap.hash).unwrap().text,"Original");
        assert!(guard.read_document(a).is_err());
        assert_eq!(guard.read_document(b).unwrap().text,"Original");
        assert!(guard.resume_rename_document(a,b,snap.hash).is_err());
    }
}

impl WriterGuard{
 /// Conservative cross-directory move: reject any Markdown links/images in the
 /// library rather than silently changing relative destinations.
 pub fn move_unlinked_document(&self,from:&Path,to:&Path,expected:[u8;32])->io::Result<DocumentSnapshot>{
  let old=document_path(self,from)?;let snapshot=read(&old)?;
  let report=self.move_preflight(from,to,expected)?;
  if !report.blockers.is_empty(){return Err(invalid(&format!("Move blocked: {}",report.blockers.join("; "))));}
  if from.parent()==to.parent(){return self.rename_document(from,to,expected);}
  self.create_document(to,&snapshot.text)?;
  if document_path(self,from)?!=old||read(&old)?.hash!=expected||self.read_document(to)?.hash!=expected{return Err(io::Error::new(io::ErrorKind::WouldBlock,"Move interrupted; inspect both paths"));}
  fs::remove_file(old)?;Ok(snapshot)
 }
}
#[cfg(test)]mod move_tests{
 use super::*;
 #[test]fn moves_unlinked_bytes_without_overwriting(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();fs::create_dir(s.join("content/sub")).unwrap();
  let a=Path::new("a.md");let b=Path::new("sub/a.md");let snap=g.create_document(a,"Original").unwrap();
  assert!(g.move_unlinked_document(a,b,[0;32]).is_err());assert_eq!(g.move_unlinked_document(a,b,snap.hash).unwrap().hash,snap.hash);assert!(g.read_document(a).is_err());
  let c=Path::new("c.md");let snap=g.create_document(c,"[Link](sub/a.md)").unwrap();assert!(g.move_unlinked_document(c,Path::new("sub/c.md"),snap.hash).is_err());
 }
}

#[cfg(test)]mod portable_tests{use super::*;#[test]fn rejects_windows_devices_and_ambiguous_names(){for n in ["CON.md","aux.txt","COM¹.md","a:b.md","bad?.md","trailing."]{assert!(!portable_component(n),"{n}");}assert!(portable_component("Clinical policy.md"));}}

#[cfg(test)]
mod resilience_tests {
 use super::*;
 #[test]
 fn failed_destination_preserves_source_and_existing_destination(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  fs::create_dir(s.join("content/sub")).unwrap();
  let a=Path::new("a.md");let b=Path::new("sub/b.md");
  let snap=g.create_document(a,"Original").unwrap();g.create_document(b,"Existing").unwrap();
  assert!(g.move_unlinked_document(a,b,snap.hash).is_err());
  assert_eq!(g.read_document(a).unwrap().text,"Original");assert_eq!(g.read_document(b).unwrap().text,"Existing");
  assert!(g.replace_document(a,snap.hash,&"x".repeat(LIMIT+1)).is_err());
  assert_eq!(g.read_document(a).unwrap().hash,snap.hash);
 }
}

#[derive(Debug,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRecord{pub from:PathBuf,pub to:PathBuf,pub hash:[u8;32]}
impl WriterGuard{
 fn move_record_path(&self,id:&str)->io::Result<PathBuf>{
  if id.is_empty()||id.len()>80||!id.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-'){return Err(invalid("Invalid move ID"));}
  let dir=self.source.join(".policyloop/moves");
  match fs::create_dir(&dir){Ok(())=>(),Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>(),Err(e)=>return Err(e)}
  let m=fs::symlink_metadata(&dir)?;
  if !m.is_dir()||m.file_type().is_symlink()||fs::canonicalize(&dir)?!=dir{return Err(invalid("Invalid journal directory"));}
  Ok(dir.join(format!("move-{id}.move.json")))
 }
 pub fn journalled_move(&self,id:&str,from:&Path,to:&Path,expected:[u8;32])->io::Result<DocumentSnapshot>{
  if from==to||self.read_document(from)?.hash!=expected{return Err(invalid("Invalid move snapshot"));}
  let path=self.move_record_path(id)?;
  let record=MoveRecord{from:from.into(),to:to.into(),hash:expected};
  let bytes=serde_json::to_vec(&record).map_err(io::Error::other)?;
  if bytes.len()>16384{return Err(invalid("Move record too large"));}
  let mut file=tempfile::NamedTempFile::new_in(path.parent().unwrap())?;file.write_all(&bytes)?;file.as_file().sync_all()?;file.persist_noclobber(path).map_err(|e|e.error)?;
  self.move_unlinked_document(from,to,expected)
 }
 pub fn inspect_move(&self,id:&str)->io::Result<(MoveRecord,String)>{
  let path=self.move_record_path(id)?;let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>16384{return Err(invalid("Invalid move record"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(16385).read_to_end(&mut bytes)?;
  let record:MoveRecord=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  let state=|p:&Path|match self.read_document(p){Ok(s) if s.hash==record.hash=>1,Err(e) if e.kind()==io::ErrorKind::NotFound=>0,_=>2};
  let status=match(state(&record.from),state(&record.to)){(1,0)=>"SourceOnly",(0,1)=>"DestinationOnly",(1,1)=>"BothMatching",_=>"Conflict"};
  Ok((record,status.into()))
 }
}

#[cfg(test)]mod move_journal_tests{
 use super::*;
 #[test]fn records_move_and_preserves_collision(){
 let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
 let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
 let a=Path::new("a.md");let b=Path::new("b.md");let c=Path::new("c.md");
 let snap=g.create_document(a,"Original").unwrap();g.create_document(b,"Existing").unwrap();
 assert!(g.journalled_move("collision",a,b,snap.hash).is_err());assert_eq!(g.inspect_move("collision").unwrap().1,"Conflict");
 g.journalled_move("success",a,c,snap.hash).unwrap();assert_eq!(g.inspect_move("success").unwrap().1,"DestinationOnly");
 assert!(g.journalled_move("success",c,a,snap.hash).is_err());
 }
}

impl WriterGuard{
 pub fn list_move_records(&self)->io::Result<Vec<(String,MoveRecord,String)>>{
  let dir=self.move_record_path("probe")?.parent().unwrap().to_path_buf();
  let mut records=Vec::new();
  for (i,entry) in fs::read_dir(dir)?.enumerate(){
   if i>=10000{return Err(invalid("Move journal limit"));}
   let entry=entry?;let name=entry.file_name();let Some(name)=name.to_str() else{continue};
   if let Some(id)=name.strip_prefix("move-").and_then(|n|n.strip_suffix(".move.json")){
    let (record,status)=self.inspect_move(id)?;records.push((id.to_owned(),record,status));
   }
  }
  records.sort_by(|a,b|a.0.cmp(&b.0));Ok(records)
 }
 /// Retry only an intact source with an absent destination. Never delete duplicates automatically.
 pub fn retry_move(&self,id:&str)->io::Result<DocumentSnapshot>{
  let (record,status)=self.inspect_move(id)?;
  if status!="SourceOnly"{return Err(invalid("Move retry requires intact source and absent destination"));}
  self.move_unlinked_document(&record.from,&record.to,record.hash)
 }
}

#[cfg(test)]
mod save_fault_tests {
 use super::*;
 #[test]
 fn failures_before_replace_preserve_original_and_private_recovery(){
  for point in [SavePoint::RecoveryWritten,SavePoint::StagedSynced,SavePoint::BeforeReplace] {
   let temp=tempfile::tempdir().unwrap();
   let source=temp.path().join("private");let output=temp.path().join("staff");
   fs::create_dir(&source).unwrap();fs::create_dir(&output).unwrap();
   let workspace=crate::workspace::Workspace::initialise(&source,&output,"Synthetic").unwrap();
   let guard=WriterGuard::acquire(&workspace).unwrap();
   let path=Path::new("policy.md");let original=guard.create_document(path,"Original").unwrap();
   let result=guard.replace_document_with_hook(path,original.hash,"Replacement",|p|{
    if p==point{Err(io::Error::other("Injected write failure"))}else{Ok(())}
   });
   assert!(result.is_err(),"{point:?}");
   assert_eq!(guard.read_document(path).unwrap().hash,original.hash);
   assert_eq!(guard.inspect_recovery().unwrap().len(),1);
   assert_eq!(fs::read_dir(&output).unwrap().count(),0);
  }
 }
 #[test]
 fn external_edit_after_staging_is_not_overwritten(){
  let temp=tempfile::tempdir().unwrap();let source=temp.path().join("private");let output=temp.path().join("staff");
  fs::create_dir(&source).unwrap();fs::create_dir(&output).unwrap();
  let workspace=crate::workspace::Workspace::initialise(&source,&output,"Synthetic").unwrap();
  let guard=WriterGuard::acquire(&workspace).unwrap();let path=Path::new("policy.md");
  let original=guard.create_document(path,"Original").unwrap();
  let result=guard.replace_document_with_hook(path,original.hash,"Replacement",|p|{
   if p==SavePoint::BeforeReplace{fs::write(source.join("content/policy.md"),"External")?;}Ok(())
  });
  assert_eq!(result.unwrap_err().kind(),io::ErrorKind::WouldBlock);
  assert_eq!(guard.read_document(path).unwrap().text,"External");
 }
}

#[derive(Debug,serde::Serialize)]
pub struct MovePreflight{pub from:PathBuf,pub to:PathBuf,pub blockers:Vec<String>,pub scanned:usize}
impl WriterGuard{
 pub fn move_preflight(&self,from:&Path,to:&Path,expected:[u8;32])->io::Result<MovePreflight>{
  use pulldown_cmark::{Parser,Event,Tag};
  let mut report=MovePreflight{from:from.into(),to:to.into(),blockers:vec![],scanned:0};
  let snapshot=self.read_document(from)?;
  if snapshot.hash!=expected{report.blockers.push("Source changed externally".into());}
  if from==to{report.blockers.push("Source and destination are identical".into());}
  match move_destination(self,to){
   Ok(path)=>match fs::symlink_metadata(path){Ok(_)=>report.blockers.push("Destination already exists".into()),Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>report.blockers.push(e.to_string())},
   Err(e)=>report.blockers.push(format!("Destination: {e}"))
  }
  for entry in self.list_documents()?{
   report.scanned+=1;
   let text=self.read_document(&entry.path)?.text;
   let mut unsafe_reference=false;
   for event in Parser::new(&text){
    match event{
     Event::Start(Tag::Link{dest_url,..})=>{
      let url=dest_url.as_ref();
      if !(url.starts_with("https://")||url.starts_with("http://")||url.starts_with("mailto:")||url.starts_with('#')){unsafe_reference=true;}
     },
     Event::Start(Tag::Image{..})|Event::Html(_)|Event::InlineHtml(_)=>unsafe_reference=true,
     _=>()
    }
   }
   // Keep the existing conservative fallback for syntax not classified by the parser.
   if unsafe_reference||text.contains("{{include:")||text.contains("][")||text.contains("]("){
    report.blockers.push(format!("{}: references require explicit migration",entry.path.display()));
   }
  }
  Ok(report)
 }
}
#[cfg(test)]mod move_preflight_tests{
 use super::*;
 #[test]fn reports_collision_and_reference_without_mutation(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  let a=Path::new("a.md");let b=Path::new("b.md");let snap=g.create_document(a,"Original").unwrap();g.create_document(b,"[Link](a.md)").unwrap();
  let report=g.move_preflight(a,b,snap.hash).unwrap();assert!(report.blockers.len()>=2);assert_eq!(g.read_document(a).unwrap().hash,snap.hash);
 }
}

fn move_destination(guard:&WriterGuard,relative:&Path)->io::Result<PathBuf>{
 if relative.extension().and_then(|s|s.to_str())!=Some("md"){return Err(invalid("Expected Markdown destination"));}
 let root=guard.source.join("content");let mut path=root.clone();
 let meta=fs::symlink_metadata(&root)?;if !meta.is_dir()||meta.file_type().is_symlink(){return Err(invalid("Invalid content root"));}
 let mut parts=relative.components().peekable();
 while let Some(part)=parts.next(){
  let Component::Normal(name)=part else{return Err(invalid("Invalid destination path"));};
  if !portable_component(name.to_str().ok_or_else(||invalid("Non-UTF-8 path"))?){return Err(invalid("Invalid destination component"));}
  path.push(name);
  if parts.peek().is_some(){let meta=fs::symlink_metadata(&path)?;if !meta.is_dir()||meta.file_type().is_symlink(){return Err(invalid("Invalid destination parent"));}}
 }
 if !fs::canonicalize(path.parent().ok_or_else(||invalid("Missing parent"))?)?.starts_with(root){return Err(invalid("Destination escapes content"));}
 Ok(path)
}
#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct ReferenceRewrite {pub document:PathBuf,pub expected:[u8;32],pub original:String,pub proposed:String}
#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct LinkedMovePlan {pub from:PathBuf,pub to:PathBuf,pub rewrites:Vec<ReferenceRewrite>,pub blockers:Vec<String>}
fn resolve_relative(base:&Path,target:&str)->Option<PathBuf>{
 let mut result=base.to_path_buf();
 for part in target.split('/'){match part{""=>return None,"."=>(), ".."=>{if !result.pop(){return None;}},name=>{if !portable_component(name){return None;}result.push(name);}}}
 Some(result)
}
fn relative_destination(base:&Path,target:&Path)->String{
 let a:Vec<_>=base.components().collect();let b:Vec<_>=target.components().collect();
 let shared=a.iter().zip(&b).take_while(|(x,y)|x==y).count();
 let mut parts=vec!["..".to_string();a.len()-shared];parts.extend(b[shared..].iter().map(|p|p.as_os_str().to_string_lossy().into_owned()));parts.join("/")
}
impl WriterGuard{
 /// Preview only. Unsupported syntax is a blocker, not a guessed rewrite.
 pub fn linked_move_plan(&self,from:&Path,to:&Path,expected:[u8;32])->io::Result<LinkedMovePlan>{
  use pulldown_cmark::{Parser,Event,Tag};
  let mut plan=LinkedMovePlan{from:from.into(),to:to.into(),rewrites:vec![],blockers:vec![]};
  if self.read_document(from)?.hash!=expected{plan.blockers.push("Source changed externally".into());}
  if from==to{plan.blockers.push("Identical destination".into());}
  let destination=move_destination(self,to)?;
  match fs::symlink_metadata(destination){Ok(_)=>plan.blockers.push("Destination exists".into()),Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)}
  let old_target=Path::new("content").join(from);let new_target=Path::new("content").join(to);
  for entry in self.list_documents()?{
   let snapshot=self.read_document(&entry.path)?;
   let old_doc=Path::new("content").join(&entry.path);
   let new_doc=if entry.path==from{new_target.clone()}else{old_doc.clone()};
   let mut edits=Vec::new();
   for (event,range) in Parser::new(&snapshot.text).into_offset_iter(){
    let dest=match event{Event::Start(Tag::Link{dest_url,..}|Tag::Image{dest_url,..})=>dest_url,Event::Html(_)|Event::InlineHtml(_)=>{plan.blockers.push(format!("{}: HTML requires manual review",entry.path.display()));continue;},_=>continue};
    let raw=dest.as_ref();
    if raw.starts_with("https://")||raw.starts_with("http://")||raw.starts_with("mailto:")||raw.starts_with('#'){continue;}
    if raw.contains(['%','?','#','\\',' '])||raw.starts_with('/'){plan.blockers.push(format!("{}: unsupported destination {raw}",entry.path.display()));continue;}
    let Some(target)=resolve_relative(old_doc.parent().unwrap(),raw) else{plan.blockers.push(format!("{}: unresolved destination {raw}",entry.path.display()));continue;};
    let target=if target==old_target{&new_target}else{&target};
    let next=relative_destination(new_doc.parent().unwrap(),target);
    if next==raw{continue;}
    let source=&snapshot.text[range.clone()];let suffix=format!("]({raw})");
    if !source.ends_with(&suffix)||source.matches(&suffix).count()!=1{plan.blockers.push(format!("{}: noncanonical reference {raw}",entry.path.display()));continue;}
    let end=range.end-1;let start=end-raw.len();edits.push((start,end,next));
   }
   if snapshot.text.contains("{{include:"){plan.blockers.push(format!("{}: component references require review",entry.path.display()));}
   edits.sort_by_key(|e|e.0);
   if edits.windows(2).any(|w|w[0].1>w[1].0){plan.blockers.push(format!("{}: overlapping references",entry.path.display()));continue;}
   if !edits.is_empty(){let mut proposed=snapshot.text.clone();for (start,end,next) in edits.into_iter().rev(){proposed.replace_range(start..end,&next);}plan.rewrites.push(ReferenceRewrite{document:entry.path,expected:snapshot.hash,original:snapshot.text,proposed});}
  }
  Ok(plan)
 }
}
#[cfg(test)]mod linked_plan_tests{use super::*;
 #[test]fn relative_paths_preserve_workspace_target(){assert_eq!(resolve_relative(Path::new("content/sub"),"../../assets/a.png"),Some(PathBuf::from("assets/a.png")));assert_eq!(relative_destination(Path::new("content/sub"),Path::new("assets/a.png")),"../../assets/a.png");assert!(resolve_relative(Path::new("content"),"../../outside").is_none());}
}

#[derive(Debug,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MigrationRecord{pub plan:LinkedMovePlan,pub source_hash:[u8;32],pub source_text:String}
impl WriterGuard{
 fn migration_path(&self,id:&str)->io::Result<PathBuf>{
  let base=self.move_record_path(id)?;
  Ok(base.with_file_name(format!("migration-{id}.json")))
 }
 /// Reserve an immutable private plan. No working document is changed here.
 pub fn reserve_linked_move(&self,id:&str,from:&Path,to:&Path,expected:[u8;32],preview_digest:&str)->io::Result<()>{
  let plan=self.linked_move_plan(from,to,expected)?;
  if !plan.blockers.is_empty(){return Err(invalid("Migration has blockers"));}
  let bytes=serde_json::to_vec(&plan).map_err(io::Error::other)?;
  if format!("{:x}",Sha256::digest(&bytes))!=preview_digest{return Err(invalid("Migration preview changed"));}
  let source=self.read_document(from)?;
  if source.hash!=expected{return Err(invalid("Source changed"));}
  let record=MigrationRecord{plan,source_hash:expected,source_text:source.text};
  let bytes=serde_json::to_vec(&record).map_err(io::Error::other)?;
  if bytes.len()>32*1024*1024{return Err(invalid("Migration journal size limit"));}
  let path=self.migration_path(id)?;
  let mut staged=tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
  staged.write_all(&bytes)?;staged.as_file().sync_all()?;staged.persist_noclobber(path).map_err(|e|e.error)?;Ok(())
 }
 pub fn linked_move_digest(&self,from:&Path,to:&Path,expected:[u8;32])->io::Result<String>{
  let plan=self.linked_move_plan(from,to,expected)?;
  Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(&plan).map_err(io::Error::other)?)))
 }
 fn read_migration(&self,id:&str)->io::Result<MigrationRecord>{
  let path=self.migration_path(id)?;let meta=fs::symlink_metadata(&path)?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>32*1024*1024{return Err(invalid("Invalid migration journal"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(32*1024*1024+1).read_to_end(&mut bytes)?;
  serde_json::from_slice(&bytes).map_err(io::Error::other)
 }
 pub fn inspect_linked_move(&self,id:&str)->io::Result<Vec<(PathBuf,String)>>{
  let r=self.read_migration(id)?;let mut states=vec![];
  let proposed=r.plan.rewrites.iter().find(|x|x.document==r.plan.from).map(|x|x.proposed.as_str()).unwrap_or(&r.source_text);
  let classify=|path:&Path,original:Option<&str>,next:Option<&str>|match self.read_document(path){
   Ok(s) if original==Some(s.text.as_str())=>"Original",
   Ok(s) if next==Some(s.text.as_str())=>"Migrated",
   Err(e) if e.kind()==io::ErrorKind::NotFound=>"Absent",_=>"Conflict"};
  states.push((r.plan.from.clone(),classify(&r.plan.from,Some(&r.source_text),None).into()));
  states.push((r.plan.to.clone(),classify(&r.plan.to,None,Some(proposed)).into()));
  for x in &r.plan.rewrites{if x.document!=r.plan.from{states.push((x.document.clone(),classify(&x.document,Some(&x.original),Some(&x.proposed)).into()));}}
  Ok(states)
 }
 /// Apply only a freshly reserved plan. Interrupted operations use `resume_linked_move`.
 pub fn execute_linked_move(&self,id:&str)->io::Result<DocumentSnapshot>{
  if !self.migration_progress(id)?.is_empty(){return Err(invalid("Use resume for interrupted migration"));}
  let r=self.read_migration(id)?;
  let current=self.linked_move_plan(&r.plan.from,&r.plan.to,r.source_hash)?;
  if serde_json::to_vec(&current).map_err(io::Error::other)?!=serde_json::to_vec(&r.plan).map_err(io::Error::other)?||!current.blockers.is_empty(){return Err(invalid("Migration changed or interrupted; inspect journal"));}
  for x in &r.plan.rewrites{if self.read_document(&x.document)?.hash!=x.expected{return Err(invalid("Affected document changed"));}}
  let proposed=r.plan.rewrites.iter().find(|x|x.document==r.plan.from).map(|x|x.proposed.as_str()).unwrap_or(&r.source_text);
  let saved=self.create_document(&r.plan.to,proposed)?;
  self.record_migration_phase(id,"destination-created")?;
  self.continue_linked_move(id,saved.hash)
 }
 fn continue_linked_move(&self,id:&str,destination_hash:[u8;32])->io::Result<DocumentSnapshot>{
  let r=self.read_migration(id)?;
  let progress=self.migration_progress(id)?;
  if !progress.iter().any(|p|p=="destination-created"){return Err(invalid("Missing destination phase"));}
  if !progress.iter().any(|p|p=="references-applied"){
   for x in &r.plan.rewrites{
    if x.document==r.plan.from{continue;}
    let current=self.read_document(&x.document)?;
    if current.hash!=x.expected{return Err(invalid("Affected document changed"));}
    self.replace_document(&x.document,x.expected,&x.proposed)?;
   }
   self.record_migration_phase(id,"references-applied")?;
  }
  let old=document_path(self,&r.plan.from)?;
  if read(&old)?.hash!=r.source_hash||self.read_document(&r.plan.to)?.hash!=destination_hash{return Err(invalid("Migration interrupted; inspect journal"));}
  for x in &r.plan.rewrites{if x.document!=r.plan.from&&self.read_document(&x.document)?.text!=x.proposed{return Err(invalid("Affected document changed; inspect journal"));}}
  fs::remove_file(old)?;self.record_migration_phase(id,"forward-complete")?;
  self.read_document(&r.plan.to)
 }
}

impl WriterGuard{
 pub fn list_linked_migrations(&self)->io::Result<Vec<String>>{
  let dir=self.migration_path("probe")?.parent().unwrap().to_path_buf();let mut ids=Vec::new();
  for (i,entry) in fs::read_dir(dir)?.enumerate(){
   if i>=10000{return Err(invalid("Migration journal limit"));}
   let entry=entry?;let name=entry.file_name();let Some(name)=name.to_str() else{continue};
   if let Some(id)=name.strip_prefix("migration-").and_then(|s|s.strip_suffix(".json")){self.read_migration(id)?;ids.push(id.to_owned());}
  }
  ids.sort();Ok(ids)
 }
 pub fn linked_move_preview(&self,from:&Path,to:&Path,expected:[u8;32])->io::Result<(LinkedMovePlan,String)>{
  let plan=self.linked_move_plan(from,to,expected)?;
  let digest=format!("{:x}",Sha256::digest(serde_json::to_vec(&plan).map_err(io::Error::other)?));
  Ok((plan,digest))
 }
 /// Restore captured originals without overwriting an unexpected state.
 /// Keep the destination until all originals are restored.
 pub fn rollback_linked_move(&self,id:&str)->io::Result<()>{
  let r=self.read_migration(id)?;
  let states=self.inspect_linked_move(id)?;
  if states.iter().any(|(_,s)|s=="Conflict")||states.iter().skip(2).any(|(_,s)|s=="Absent"){return Err(invalid("Migration conflict requires manual reconciliation"));}
  if states[0].1=="Absent"&&states[1].1!="Migrated"{return Err(invalid("Neither source nor migrated destination is intact"));}
  if states[0].1=="Absent"{self.create_document(&r.plan.from,&r.source_text)?;}
  for x in &r.plan.rewrites{
   if x.document==r.plan.from{continue;}
   let current=self.read_document(&x.document)?;
   if current.text==x.original{continue;}
   if current.text!=x.proposed{return Err(invalid("Affected document changed during rollback"));}
   self.replace_document(&x.document,current.hash,&x.original)?;
  }
  if self.read_document(&r.plan.from)?.hash!=r.source_hash{return Err(invalid("Source changed during rollback"));}
  for x in &r.plan.rewrites{if x.document!=r.plan.from&&self.read_document(&x.document)?.text!=x.original{return Err(invalid("Affected document changed during rollback"));}}
  // Deliberately retain the destination: matching bytes alone cannot prove ownership.
  self.record_migration_phase(id,"originals-restored")?;Ok(())
 }
 /// Resume a reserved or phase-marked migration. Destination ownership requires a
 /// matching `destination-created` marker plus journal proposed bytes — matching
 /// bytes alone never prove ownership.
 pub fn resume_linked_move(&self,id:&str)->io::Result<DocumentSnapshot>{
  let progress=self.migration_progress(id)?;
  let states=self.inspect_linked_move(id)?;
  if progress.iter().any(|p|p=="forward-complete"){return Err(invalid("Migration already complete"));}
  if progress.is_empty(){
   if states[0].1!="Original"||states[1].1!="Absent"||states.iter().skip(2).any(|(_,s)|s!="Original"){return Err(invalid("Partial migration requires explicit reconciliation"));}
   return self.execute_linked_move(id);
  }
  if !progress.iter().any(|p|p=="destination-created"){return Err(invalid("Invalid migration progress"));}
  if states[0].1!="Original"||states[1].1!="Migrated"{return Err(invalid("Phase-bound endpoints mismatch; inspect journal"));}
  if !progress.iter().any(|p|p=="references-applied"){
   if states.iter().skip(2).any(|(_,s)|s!="Original"){return Err(invalid("References changed before resume"));}
  }else if states.iter().skip(2).any(|(_,s)|s!="Migrated"){return Err(invalid("References changed before resume"));}
  let destination_hash=self.read_document(&self.read_migration(id)?.plan.to)?.hash;
  self.continue_linked_move(id,destination_hash)
 }
}
#[cfg(test)]mod migration_recovery_tests{
 use super::*;
 #[test]fn reservation_and_recovery_preserve_original(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  let a=Path::new("a.md");let b=Path::new("b.md");let snap=g.create_document(a,"Original").unwrap();
  let (_,digest)=g.linked_move_preview(a,b,snap.hash).unwrap();g.reserve_linked_move("test",a,b,snap.hash,&digest).unwrap();
  assert_eq!(g.list_linked_migrations().unwrap(),vec!["test".to_string()]);
  g.resume_linked_move("test").unwrap();g.rollback_linked_move("test").unwrap();
  assert_eq!(g.read_document(a).unwrap().text,"Original");assert_eq!(g.read_document(b).unwrap().text,"Original");
  assert!(g.resume_linked_move("test").is_err());
 }
 #[test]fn phase_bound_resume_after_destination_created(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  let a=Path::new("a.md");let b=Path::new("b.md");let link=Path::new("link.md");
  let snap=g.create_document(a,"# A\n").unwrap();
  g.create_document(link,"See [A](a.md)\n").unwrap();
  let (plan,digest)=g.linked_move_preview(a,b,snap.hash).unwrap();
  assert!(plan.blockers.is_empty(),"{:?}",plan.blockers);
  g.reserve_linked_move("partial",a,b,snap.hash,&digest).unwrap();
  let r=g.read_migration("partial").unwrap();
  let proposed=r.plan.rewrites.iter().find(|x|x.document==r.plan.from).map(|x|x.proposed.as_str()).unwrap_or(&r.source_text).to_owned();
  g.create_document(b,&proposed).unwrap();
  g.record_migration_phase("partial","destination-created").unwrap();
  assert_eq!(g.migration_progress("partial").unwrap(),vec!["destination-created".to_string()]);
  g.resume_linked_move("partial").unwrap();
  assert!(g.read_document(a).is_err());
  assert_eq!(g.read_document(b).unwrap().text,proposed);
  assert!(g.migration_progress("partial").unwrap().contains(&"forward-complete".to_string()));
 }
}

impl WriterGuard{
 fn migration_phase_path(&self,id:&str,phase:&str)->io::Result<PathBuf>{
  let base=self.migration_path(id)?;
  if !["destination-created","references-applied","forward-complete","originals-restored","reconciled"].contains(&phase){return Err(invalid("Invalid migration phase"));}
  Ok(base.with_file_name(format!("migration-{id}.{phase}.phase")))
 }
 fn record_migration_phase(&self,id:&str,phase:&str)->io::Result<()>{
  let path=self.migration_phase_path(id,phase)?;
  let record=self.read_migration(id)?;
  let digest=format!("{:x}",Sha256::digest(serde_json::to_vec(&record).map_err(io::Error::other)?));
  let payload=format!("{phase} {digest}\n");
  match fs::symlink_metadata(&path){
   Ok(m)=>{if !m.is_file()||m.file_type().is_symlink()||m.len()>256||fs::read_to_string(&path)?!=payload{return Err(invalid("Conflicting migration progress marker"));}return Ok(());},
   Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)
  }
  let mut staged=tempfile::NamedTempFile::new_in(path.parent().unwrap())?;staged.write_all(payload.as_bytes())?;staged.as_file().sync_all()?;staged.persist_noclobber(path).map_err(|e|e.error)?;Ok(())
 }
 pub fn migration_progress(&self,id:&str)->io::Result<Vec<String>>{
  let record=self.read_migration(id)?;
  let digest=format!("{:x}",Sha256::digest(serde_json::to_vec(&record).map_err(io::Error::other)?));
  let mut result=Vec::new();
  for phase in ["destination-created","references-applied","forward-complete","originals-restored","reconciled"]{
   let path=self.migration_phase_path(id,phase)?;
   match fs::symlink_metadata(&path){
    Ok(m)=>{if !m.is_file()||m.file_type().is_symlink()||m.len()>256||fs::read_to_string(path)?!=format!("{phase} {digest}\n"){return Err(invalid("Invalid migration progress marker"));}result.push(phase.into());},
    Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)
   }
  }Ok(result)
 }
 /// Acknowledge a manually reconciled migration without deleting any document
 /// or journal. Require exactly one intact endpoint and consistent references.
 pub fn acknowledge_migration(&self,id:&str)->io::Result<()>{
  let states=self.inspect_linked_move(id)?;
  let forward=states[0].1=="Absent"&&states[1].1=="Migrated"&&states.iter().skip(2).all(|(_,s)|s=="Migrated");
  let restored=states[0].1=="Original"&&states[1].1=="Absent"&&states.iter().skip(2).all(|(_,s)|s=="Original");
  if !forward&&!restored{return Err(invalid("Migration is not reconciled; retain journal and inspect conflicts"));}
  self.record_migration_phase(id,"reconciled")
 }
}
#[cfg(test)]mod migration_progress_tests{
 use super::*;
 #[test]fn progress_and_acknowledgement(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  let a=Path::new("a.md");let b=Path::new("b.md");let snap=g.create_document(a,"Original").unwrap();
  let (_,digest)=g.linked_move_preview(a,b,snap.hash).unwrap();g.reserve_linked_move("progress",a,b,snap.hash,&digest).unwrap();
  assert!(g.migration_progress("progress").unwrap().is_empty());
  g.execute_linked_move("progress").unwrap();g.acknowledge_migration("progress").unwrap();
  assert!(g.migration_progress("progress").unwrap().contains(&"reconciled".to_string()));
  g.rollback_linked_move("progress").unwrap();assert!(g.acknowledge_migration("progress").is_err());
 }
}
