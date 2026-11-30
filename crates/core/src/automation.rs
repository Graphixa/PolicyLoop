//! Declarative local automation planning. No shell commands or automatic publication.
use serde::{Deserialize,Serialize};
use std::io;
#[derive(Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum Trigger{Manual,ReviewDue}
#[derive(Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum Action{Validate,ExportRegister,ReviewReminder}
#[derive(Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
pub struct Automation{pub schema_version:u32,pub id:String,pub trigger:Trigger,pub actions:Vec<Action>,pub max_retries:u8}
impl Automation{
 pub fn parse(yaml:&str)->io::Result<Self>{
  if yaml.len()>65536{return Err(io::Error::other("Automation size limit"));}
  let a:Self=serde_yaml::from_str(yaml).map_err(io::Error::other)?;a.validate()?;Ok(a)
 }
 pub fn validate(&self)->io::Result<()>{
  if self.schema_version!=1||self.id.is_empty()||self.id.len()>80||!self.id.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-'||b==b'_')||self.actions.is_empty()||self.actions.len()>16||self.max_retries>3{return Err(io::Error::other("Invalid automation configuration"));}
  for (i,action) in self.actions.iter().enumerate(){if self.actions[..i].contains(action){return Err(io::Error::other("Duplicate automation action"));}}
  Ok(())
 }
 pub fn dry_run(&self,trigger:Trigger)->io::Result<Vec<&Action>>{
  self.validate()?;
  Ok(if self.trigger==trigger{self.actions.iter().collect()}else{Vec::new()})
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn plans_only_matching_triggers_and_rejects_unknown_actions(){
  let yaml="schema_version: 1\nid: daily-review\ntrigger: review_due\nactions: [validate, review_reminder]\nmax_retries: 2";
  let a=Automation::parse(yaml).unwrap();
  assert!(a.dry_run(Trigger::Manual).unwrap().is_empty());
  assert_eq!(a.dry_run(Trigger::ReviewDue).unwrap().len(),2);
  assert!(Automation::parse(&yaml.replace("review_reminder","shell")).is_err());
  assert!(Automation::parse(&yaml.replace("review_reminder","validate")).is_err());
  assert!(Automation::parse(&yaml.replace("retries: 2","retries: 4")).is_err());
 }
}

impl crate::locking::WriterGuard {
 fn automation_dir(&self)->io::Result<std::path::PathBuf>{
  let dir=self.source.join("automations");let m=std::fs::symlink_metadata(&dir)?;
  if !m.is_dir()||m.file_type().is_symlink()||!std::fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid automation directory"));}
  Ok(dir)
 }
 pub fn create_automation(&self,a:&Automation)->io::Result<()>{
  use std::io::Write;
  a.validate()?;let dir=self.automation_dir()?;
  let yaml=serde_yaml::to_string(a).map_err(io::Error::other)?;
  let mut file=tempfile::NamedTempFile::new_in(&dir)?;
  file.write_all(yaml.as_bytes())?;file.as_file().sync_all()?;
  file.persist_noclobber(dir.join(format!("{}.yaml",a.id))).map_err(|e|e.error)?;Ok(())
 }
 pub fn load_automation(&self,id:&str)->io::Result<Automation>{
  use std::{fs,io::Read};
  if id.is_empty()||id.len()>80||!id.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-'||b==b'_'){return Err(io::Error::other("Invalid automation ID"));}
  let path=self.automation_dir()?.join(format!("{id}.yaml"));let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid automation file"));}
  let mut yaml=String::new();fs::File::open(path)?.take(65537).read_to_string(&mut yaml)?;
  let a=Automation::parse(&yaml)?;if a.id!=id{return Err(io::Error::other("Automation identity mismatch"));}Ok(a)
 }
}
