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
