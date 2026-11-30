//! Publication planning records only. No staff-folder writes or authorisation.
use serde::{Serialize,Deserialize};
use std::{io,collections::HashSet};
#[derive(Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct PublicationEntry{
 pub id:String,pub revision:u64,pub source_hash:[u8;32],pub output_name:String,pub output_hash:[u8;32],
}
#[derive(Debug,Serialize,Deserialize,PartialEq,Eq)]
pub struct PublicationManifest{
 pub schema_version:u32,pub profile:String,pub entries:Vec<PublicationEntry>,
}
fn safe_name(name:&str)->bool{
 let stem=name.split('.').next().unwrap_or("").to_ascii_uppercase();
 !name.is_empty()&&name.len()<=120&&name.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-.".contains(&b))
 &&!name.starts_with('.')&&!name.ends_with('.')&&!name.contains("..")
 &&!matches!(stem.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"COM1"|"COM2"|"COM3"|"COM4"|"COM5"|"COM6"|"COM7"|"COM8"|"COM9"|"LPT1"|"LPT2"|"LPT3"|"LPT4"|"LPT5"|"LPT6"|"LPT7"|"LPT8"|"LPT9")
}
impl PublicationManifest{
 pub fn validate(&self)->io::Result<()>{
  if self.schema_version!=1||!safe_name(&self.profile)||self.entries.len()>10000{return Err(io::Error::other("Invalid publication manifest"));}
  let mut names=HashSet::new();let mut ids=HashSet::new();
  for entry in &self.entries{
   if entry.id.trim().is_empty()||entry.id.len()>240||entry.id.chars().any(char::is_control)||entry.revision==0||!safe_name(&entry.output_name)||!matches!(entry.output_name.rsplit('.').next(),Some("pdf"|"html"))||!names.insert(entry.output_name.to_ascii_lowercase())||!ids.insert((entry.id.as_str(),entry.output_name.rsplit('.').next())){
    return Err(io::Error::other("Invalid or colliding publication entry"));
   }
  }
  Ok(())
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 fn entry(name:&str)->PublicationEntry{PublicationEntry{id:name.into(),revision:1,source_hash:[1;32],output_name:name.into(),output_hash:[2;32]}}
 #[test]fn rejects_collisions_and_unsafe_names(){
  let mut m=PublicationManifest{schema_version:1,profile:"staff".into(),entries:vec![entry("Policy.pdf")]};
  assert!(m.validate().is_ok());
  m.entries.push(entry("policy.pdf"));assert!(m.validate().is_err());
  for name in ["../a.pdf","CON.pdf","a.pdf:stream","a.exe","a..pdf"]{m.entries=vec![entry(name)];assert!(m.validate().is_err(),"{name}");}
 }
}

#[derive(Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum PublicationStage{Prepared,Staged,Committed,Aborted}
impl PublicationStage{
 pub fn permits(&self,next:&Self)->bool{
  matches!((self,next),(Self::Prepared,Self::Staged|Self::Aborted)|(Self::Staged,Self::Committed|Self::Aborted))
 }
}
#[derive(Debug,Serialize,Deserialize)]
pub struct PublicationJournal{
 pub schema_version:u32,pub transaction_id:String,pub manifest:PublicationManifest,pub stage:PublicationStage,
}
impl PublicationJournal{
 pub fn validate(&self)->io::Result<()>{
  if self.schema_version!=1||!safe_name(&self.transaction_id){return Err(io::Error::other("Invalid publication journal"));}
  self.manifest.validate()
 }
 pub fn advance(&mut self,next:PublicationStage)->io::Result<()>{
  self.validate()?;
  if !self.stage.permits(&next){return Err(io::Error::other("Invalid publication transition"));}
  self.stage=next;Ok(())
 }
}
#[cfg(test)]
mod journal_tests{
 use super::*;
 #[test]fn prevents_skipped_and_reopened_transactions(){
  let mut j=PublicationJournal{schema_version:1,transaction_id:"transaction-1".into(),manifest:PublicationManifest{schema_version:1,profile:"staff".into(),entries:vec![]},stage:PublicationStage::Prepared};
  assert!(j.advance(PublicationStage::Committed).is_err());
  j.advance(PublicationStage::Staged).unwrap();
  j.advance(PublicationStage::Committed).unwrap();
  assert!(j.advance(PublicationStage::Prepared).is_err());
  assert!(j.advance(PublicationStage::Aborted).is_err());
 }
}

impl crate::locking::WriterGuard{
 /// Persist a prepared plan privately; never writes to the staff output root.
 pub fn prepare_publication(&self,journal:&PublicationJournal)->io::Result<()>{
  use std::{fs,io::Write};
  journal.validate()?;
  if journal.stage!=PublicationStage::Prepared{return Err(io::Error::other("Expected prepared journal"));}
  let root=self.source.join("publications");
  let meta=fs::symlink_metadata(&root)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&root)?.starts_with(&self.source){return Err(io::Error::other("Invalid publication directory"));}
  let bytes=serde_json::to_vec(journal).map_err(io::Error::other)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Journal size limit"));}
  let mut staged=tempfile::NamedTempFile::new_in(&root)?;
  staged.write_all(&bytes)?;staged.as_file().sync_all()?;
  staged.persist_noclobber(root.join(format!("{}.prepared.json",journal.transaction_id))).map_err(|e|e.error)?;
  Ok(())
 }
 pub fn prepared_publication(&self,id:&str)->io::Result<PublicationJournal>{
  use std::{fs,io::Read};
  if !safe_name(id){return Err(io::Error::other("Invalid transaction ID"));}
  let root=self.source.join("publications");
  let meta=fs::symlink_metadata(&root)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&root)?.starts_with(&self.source){return Err(io::Error::other("Invalid publication directory"));}
  let path=root.join(format!("{id}.prepared.json"));
  let meta=fs::symlink_metadata(&path)?;
  if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid journal file"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Journal size limit"));}
  let journal:PublicationJournal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  journal.validate()?;
  if journal.transaction_id!=id||journal.stage!=PublicationStage::Prepared{return Err(io::Error::other("Journal identity mismatch"));}
  Ok(journal)
 }
}
#[cfg(test)]
mod persistence_tests{
 use super::*;
 #[test]fn prepared_plan_is_private_and_no_clobber(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let j=PublicationJournal{schema_version:1,transaction_id:"test".into(),manifest:PublicationManifest{schema_version:1,profile:"staff".into(),entries:vec![]},stage:PublicationStage::Prepared};
  g.prepare_publication(&j).unwrap();assert!(g.prepare_publication(&j).is_err());
  assert_eq!(g.prepared_publication("test").unwrap().manifest,j.manifest);
  assert!(g.prepared_publication("../test").is_err());
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
}
