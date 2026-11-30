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
