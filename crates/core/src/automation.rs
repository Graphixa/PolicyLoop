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

#[derive(Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum RunOutcome{Succeeded,Failed}
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunRecord{pub schema_version:u32,pub automation_id:String,pub run_key:String,pub attempt:u8,pub outcome:RunOutcome}
fn run_key_valid(s:&str)->bool{!s.is_empty()&&s.len()<=80&&s.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-'||b==b'_')}
impl crate::locking::WriterGuard{
 fn run_path(&self,id:&str,key:&str)->io::Result<std::path::PathBuf>{
  if !run_key_valid(id)||!run_key_valid(key){return Err(io::Error::other("Invalid run identity"));}
  let dir=self.automation_dir()?.join(format!("run-{id}--{key}"));
  // Hash the pair to avoid ambiguous delimiter collisions.
  use sha2::{Digest,Sha256};
  let digest=Sha256::digest(serde_json::to_vec(&(id,key)).map_err(io::Error::other)?);
  let name=digest.iter().map(|b|format!("{b:02x}")).collect::<String>();
  Ok(dir.with_file_name(format!("run-{name}")))
 }
 fn run_directory(&self,id:&str,key:&str)->io::Result<std::path::PathBuf>{
  let dir=self.run_path(id,key)?;
  match std::fs::create_dir(&dir){Ok(())=>{},Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(e)}
  let m=std::fs::symlink_metadata(&dir)?;
  if !m.is_dir()||m.file_type().is_symlink()||!std::fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid run directory"));}
  Ok(dir)
 }
 /// Execute a bounded, read-only action plan via a caller-supplied executor.
 /// A durable reservation precedes execution; interrupted attempts require inspection.
 pub fn execute_automation<F>(&self,id:&str,key:&str,trigger:Trigger,mut execute:F)->io::Result<RunOutcome>
 where F:FnMut(&Action)->io::Result<()>{
  use std::{fs,io::{Read,Write}};
  let a=self.load_automation(id)?;let plan=a.dry_run(trigger)?;
  if plan.is_empty(){return Err(io::Error::other("Trigger does not match"));}
  let dir=self.run_directory(id,key)?;
  use sha2::{Digest,Sha256};
  let config_hash=Sha256::digest(serde_json::to_vec(&a).map_err(io::Error::other)?);
  let binding=dir.join("configuration.sha256");
  match fs::OpenOptions::new().write(true).create_new(true).open(&binding){
   Ok(mut file)=>{file.write_all(&config_hash)?;file.sync_all()?;},
   Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{
    let m=fs::symlink_metadata(&binding)?;
    if !m.is_file()||m.file_type().is_symlink()||m.len()!=32{return Err(io::Error::other("Invalid run configuration binding"));}
    let mut bytes=Vec::new();fs::File::open(binding)?.take(33).read_to_end(&mut bytes)?;
    if bytes.as_slice()!=&config_hash[..]{return Err(io::Error::other("Automation configuration changed; use a new run key"));}
   },
   Err(e)=>return Err(e)
  }
  for attempt in 0..=a.max_retries{
   let result=dir.join(format!("{attempt}.json"));let reservation=dir.join(format!("{attempt}.started"));
   match fs::symlink_metadata(&result){
    Ok(m)=>{
     if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid run record"));}
     let mut bytes=Vec::new();fs::File::open(&result)?.take(65537).read_to_end(&mut bytes)?;
     if bytes.len()>65536{return Err(io::Error::other("Run record size limit"));}
     let record:RunRecord=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
     if record.schema_version!=1||record.automation_id!=id||record.run_key!=key||record.attempt!=attempt{return Err(io::Error::other("Run record identity mismatch"));}
     if record.outcome==RunOutcome::Succeeded{return Ok(RunOutcome::Succeeded);}
     continue;
    },
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
   fs::OpenOptions::new().write(true).create_new(true).open(reservation)?.sync_all()?;
   let outcome=if plan.iter().enumerate().try_for_each(|(index,action)|->io::Result<()>{
    let marker=dir.join(format!("action-{index}.done"));
    let expected=serde_json::to_vec(&(id,key,index,action,&config_hash[..])).map_err(io::Error::other)?;
    match fs::symlink_metadata(&marker){
     Ok(m) if m.is_file()&&!m.file_type().is_symlink()&&m.len()==expected.len() as u64=>{if fs::read(&marker)?==expected{return Ok(());}return Err(io::Error::other("Action completion mismatch"));},
     Ok(_)=>return Err(io::Error::other("Invalid action completion marker")),
     Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)
    }
    execute(action)?;
    let mut staged=tempfile::NamedTempFile::new_in(&dir)?;staged.write_all(&expected)?;staged.as_file().sync_all()?;
    staged.persist_noclobber(marker).map_err(|e|e.error)?;Ok(())
   }).is_ok(){RunOutcome::Succeeded}else{RunOutcome::Failed};
   let record=RunRecord{schema_version:1,automation_id:id.into(),run_key:key.into(),attempt,outcome};
   let mut file=tempfile::NamedTempFile::new_in(&dir)?;
   file.write_all(&serde_json::to_vec(&record).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
   file.persist_noclobber(result).map_err(|e|e.error)?;
   if record.outcome==RunOutcome::Succeeded{return Ok(RunOutcome::Succeeded);}
  }
  Ok(RunOutcome::Failed)
 }
}

#[cfg(test)]
mod execution_tests{
 use super::*;
 #[test]fn retries_and_deduplicates_successful_runs(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let a=Automation::parse("schema_version: 1\nid: daily\ntrigger: manual\nactions: [validate]\nmax_retries: 2").unwrap();
  g.create_automation(&a).unwrap();assert!(g.create_automation(&a).is_err());
  let mut calls=0;
  let outcome=g.execute_automation("daily","day-1",Trigger::Manual,|_|{calls+=1;if calls<2{Err(io::Error::other("Synthetic failure"))}else{Ok(())}}).unwrap();
  assert_eq!(outcome,RunOutcome::Succeeded);assert_eq!(calls,2);
  g.execute_automation("daily","day-1",Trigger::Manual,|_|panic!("Successful run must not replay")).unwrap();
  let mut failed=0;
  assert_eq!(g.execute_automation("daily","day-2",Trigger::Manual,|_|{failed+=1;Err(io::Error::other("Synthetic failure"))}).unwrap(),RunOutcome::Failed);
  assert_eq!(failed,3);
  let dir=g.run_directory("daily","day-3").unwrap();std::fs::write(dir.join("0.started"),b"").unwrap();
  assert!(g.execute_automation("daily","day-3",Trigger::Manual,|_|panic!("Interrupted run must not replay")).is_err());
 }
}

impl crate::locking::WriterGuard{
 /// Execute only built-in report actions. Reports remain private and are
 /// written as one no-clobber file per action; retries preserve prior reports.
 pub fn execute_builtin_automation(&self,id:&str,key:&str,trigger:Trigger,today:&str)->io::Result<RunOutcome>{
  use std::{fs,io::Write};
  // Validate date before reserving any run.
  self.review_dashboard(today)?;
  if today.len()!=10{return Err(io::Error::other("Invalid reporting date"));}
  let key=format!("{key}-{today}");
  let dir=self.run_directory(id,&key)?;
  self.execute_automation(id,&key,trigger,|action|{
   let (name,bytes)=match action{
    Action::Validate=>{
     self.list_collections()?;let entries=self.list_documents()?;
     for entry in &entries{let snapshot=self.read_document(&entry.path)?;self.validate_managed_document(&entry.path,&snapshot.text,true)?;}
     ("validation.txt",format!("Validated {} documents\n",entries.len()).into_bytes())
    },
    Action::ExportRegister=>("register.csv",crate::register::csv(&self.list_documents()?).into_bytes()),
    Action::ReviewReminder=>("reminders.json",serde_json::to_vec_pretty(&serde_json::json!({"working":self.review_reminders(today)?,"published":self.published_review_reminders(today)?})).map_err(io::Error::other)?)
   };
   if bytes.len()>16*1024*1024{return Err(io::Error::other("Automation report size limit"));}
   let path=dir.join(name);
   match fs::symlink_metadata(&path){
    Ok(m) if m.is_file()&&!m.file_type().is_symlink()&&m.len()==bytes.len() as u64=>{
     if fs::read(&path)?==bytes{return Ok(());}
     return Err(io::Error::other("Existing report differs"));
    },
    Ok(_)=>return Err(io::Error::other("Invalid existing report")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},
    Err(e)=>return Err(e)
   }
   let mut file=tempfile::NamedTempFile::new_in(&dir)?;file.write_all(&bytes)?;file.as_file().sync_all()?;
   file.persist_noclobber(path).map_err(|e|e.error)?;Ok(())
  })
 }
}

#[cfg(test)]
mod builtin_tests{
 use super::*;
 #[test]fn built_in_reports_are_private_and_repeatable(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let a=Automation::parse("schema_version: 1\nid: daily\ntrigger: manual\nactions: [validate, export_register, review_reminder]\nmax_retries: 0").unwrap();
  g.create_automation(&a).unwrap();
  for _ in 0..2{assert_eq!(g.execute_builtin_automation("daily","run",Trigger::Manual,"2026-11-30").unwrap(),RunOutcome::Succeeded);}
  let dir=g.run_directory("daily","run-2026-11-30").unwrap();
  assert!(dir.join("validation.txt").is_file());assert!(dir.join("register.csv").is_file());assert!(dir.join("reminders.json").is_file());
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
  std::fs::write(s.join("automations/daily.yaml"),"schema_version: 1\nid: daily\ntrigger: manual\nactions: [validate]\nmax_retries: 0").unwrap();
  assert!(g.execute_builtin_automation("daily","run",Trigger::Manual,"2026-11-30").is_err());
 }
}

#[derive(Debug,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum AttemptState{Interrupted,Succeeded,Failed}
#[derive(Debug,Serialize)]
pub struct AttemptInspection{pub attempt:u8,pub state:AttemptState}
impl crate::locking::WriterGuard{
 /// Inspect existing attempt records without creating a directory or replaying actions.
 pub fn inspect_automation_run(&self,id:&str,key:&str)->io::Result<Vec<AttemptInspection>>{
  use std::{fs,io::Read};
  let dir=self.run_path(id,key)?;
  let m=match fs::symlink_metadata(&dir){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(Vec::new()),Err(e)=>return Err(e)};
  if !m.is_dir()||m.file_type().is_symlink()||!fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid run directory"));}
  let mut out=Vec::new();
  for attempt in 0..=3{
   let started=dir.join(format!("{attempt}.started"));let result=dir.join(format!("{attempt}.json"));
   let exists=|p:&std::path::Path|->io::Result<bool>{match fs::symlink_metadata(p){Ok(m) if m.is_file()&&!m.file_type().is_symlink()=>Ok(true),Ok(_)=>Err(io::Error::other("Invalid attempt file")),Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(false),Err(e)=>Err(e)}};
   let reserved=exists(&started)?;
   if exists(&result)?{
    if !reserved{return Err(io::Error::other("Missing attempt reservation"));}
    let mut bytes=Vec::new();fs::File::open(result)?.take(65537).read_to_end(&mut bytes)?;
    if bytes.len()>65536{return Err(io::Error::other("Run record size limit"));}
    let record:RunRecord=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
    if record.schema_version!=1||record.automation_id!=id||record.run_key!=key||record.attempt!=attempt{return Err(io::Error::other("Run record identity mismatch"));}
    out.push(AttemptInspection{attempt,state:match record.outcome{RunOutcome::Succeeded=>AttemptState::Succeeded,RunOutcome::Failed=>AttemptState::Failed}});
   }else if reserved{out.push(AttemptInspection{attempt,state:AttemptState::Interrupted});}
  }
  Ok(out)
 }
}

impl crate::locking::WriterGuard{
 pub fn inspect_builtin_attempts(&self,id:&str,key:&str,today:&str)->io::Result<Vec<AttemptInspection>>{
  self.review_dashboard(today)?;self.inspect_automation_run(id,&format!("{key}-{today}"))
 }
}
