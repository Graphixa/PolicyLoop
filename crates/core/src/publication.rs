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

#[derive(Debug,Serialize,Deserialize)]
pub struct OutputProfile{
 pub schema_version:u32,pub name:String,pub pdf:bool,pub html:bool,
}
impl OutputProfile{
 pub fn filename(&self,id:&str,extension:&str)->io::Result<String>{
  use sha2::{Digest,Sha256};
  if self.schema_version!=1||!safe_name(&self.name)||id.trim().is_empty()||id.len()>240||id.chars().any(char::is_control)||!match extension{"pdf"=>self.pdf,"html"=>self.html,_=>false}{return Err(io::Error::other("Invalid output profile or format"));}
  let slug:String=id.chars().map(|c|if c.is_ascii_alphanumeric(){c.to_ascii_lowercase()}else{'-'}).take(40).collect();
  let hash=format!("{:x}",Sha256::digest(id.as_bytes()));
  let name=format!("doc-{slug}-{}.{extension}",&hash[..24]);
  if !safe_name(&name){return Err(io::Error::other("Invalid generated filename"));}
  Ok(name)
 }
}
#[cfg(test)]
mod profile_tests{
 use super::*;
 #[test]fn names_are_stable_and_distinguish_similar_ids(){
  let p=OutputProfile{schema_version:1,name:"staff".into(),pdf:true,html:false};
  let a=p.filename("A/B","pdf").unwrap();
  assert_eq!(a,p.filename("A/B","pdf").unwrap());
  assert_ne!(a,p.filename("A-B","pdf").unwrap());
  assert_ne!(a,p.filename("a/b","pdf").unwrap());
  assert!(p.filename("A/B","html").is_err());
 }
}

impl crate::locking::WriterGuard{
 /// Stage one rendered artifact privately. A prepared plan is not authority to publish.
 pub fn stage_publication_artifact(&self,id:&str,name:&str,bytes:&[u8])->io::Result<()>{
  use std::{fs,io::Write};
  use sha2::{Digest,Sha256};
  self.ensure_publication_open(id)?;
  let journal=self.prepared_publication(id)?;
  let entry=journal.manifest.entries.iter().find(|e|e.output_name==name).ok_or_else(||io::Error::other("Artifact not in manifest"))?;
  let hash:[u8;32]=Sha256::digest(bytes).into();
  if bytes.len()>64*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Artifact size or hash mismatch"));}
  let root=self.source.join("publications");
  let dir=root.join(format!("{id}.stage"));
  match fs::create_dir(&dir){Ok(())=>{},Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(e)}
  let meta=fs::symlink_metadata(&dir)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&dir)?.starts_with(&root){return Err(io::Error::other("Invalid staging directory"));}
  let mut file=tempfile::NamedTempFile::new_in(&dir)?;
  file.write_all(bytes)?;file.as_file().sync_all()?;
  file.persist_noclobber(dir.join(name)).map_err(|e|e.error)?;
  Ok(())
 }
 /// Verify all planned artifacts before recording a private staged marker.
 pub fn seal_publication_stage(&self,id:&str)->io::Result<()>{
  use std::{fs,io::{Read,Write}};
  use sha2::{Digest,Sha256};
  self.ensure_publication_open(id)?;
  let mut journal=self.prepared_publication(id)?;
  let root=self.source.join("publications");
  let dir=root.join(format!("{id}.stage"));
  let meta=fs::symlink_metadata(&dir)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&dir)?.starts_with(&root){return Err(io::Error::other("Invalid staging directory"));}
  if fs::read_dir(&dir)?.take(journal.manifest.entries.len()+1).count()!=journal.manifest.entries.len(){return Err(io::Error::other("Unexpected staged entries"));}
  for entry in &journal.manifest.entries{
   let path=dir.join(&entry.output_name);
   let meta=fs::symlink_metadata(&path)?;
   if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid staged artifact"));}
   let mut bytes=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
   let hash:[u8;32]=Sha256::digest(&bytes).into();
   if bytes.len()>64*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Staged artifact integrity failure"));}
  }
  journal.advance(PublicationStage::Staged)?;
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&serde_json::to_vec(&journal).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{id}.staged.json"))).map_err(|e|e.error)?;
  Ok(())
 }
}
#[cfg(test)]
mod staging_tests{
 use super::*;
 use sha2::{Digest,Sha256};
 #[test]fn rejects_bad_bytes_and_seals_complete_stage(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let bytes=b"synthetic output";
  let j=PublicationJournal{schema_version:1,transaction_id:"test".into(),stage:PublicationStage::Prepared,manifest:PublicationManifest{schema_version:1,profile:"staff".into(),entries:vec![PublicationEntry{id:"A".into(),revision:1,source_hash:[1;32],output_name:"a.pdf".into(),output_hash:Sha256::digest(bytes).into()}]}};
  g.prepare_publication(&j).unwrap();
  assert!(g.stage_publication_artifact("test","a.pdf",b"wrong").is_err());
  assert!(g.seal_publication_stage("test").is_err());
  g.stage_publication_artifact("test","a.pdf",bytes).unwrap();
  assert!(g.stage_publication_artifact("test","a.pdf",bytes).is_err());
  g.seal_publication_stage("test").unwrap();
  assert!(g.seal_publication_stage("test").is_err());
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
 #[test]fn tampered_stage_stays_private_and_fails_seal(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let bytes=b"approved bytes";
  let j=PublicationJournal{schema_version:1,transaction_id:"fault".into(),stage:PublicationStage::Prepared,manifest:PublicationManifest{schema_version:1,profile:"staff".into(),entries:vec![PublicationEntry{id:"A".into(),revision:1,source_hash:[2;32],output_name:"a.html".into(),output_hash:Sha256::digest(bytes).into()}]}};
  g.prepare_publication(&j).unwrap();
  g.stage_publication_artifact("fault","a.html",bytes).unwrap();
  std::fs::write(s.join("publications/fault.stage/a.html"),b"tampered").unwrap();
  assert_eq!(g.inspect_publication_stage("fault").unwrap(),StageInspection::Invalid);
  assert!(g.seal_publication_stage("fault").is_err());
  assert_eq!(std::fs::read_dir(&o).unwrap().count(),0);
 }
 #[test]fn executable_digest_is_deterministic_for_versioned_renderer(){
  assert!(executable_digest(std::path::Path::new("relative.bin")).is_err());
  let Some(path)=crate::render::pinned_typst_executable() else {eprintln!("skipping: pinned Typst 0.13.1 not available");return;};
  let first=executable_digest(&path).unwrap();
  let second=executable_digest(&path).unwrap();
  assert_eq!(first,second);
  assert_ne!(first,[0;32]);
 }
}

impl OutputProfile{
 pub fn validate(&self)->io::Result<()>{
  if self.schema_version!=1||!safe_name(&self.name)||(!self.pdf&&!self.html){return Err(io::Error::other("Invalid output profile"));}
  Ok(())
 }
}
impl crate::locking::WriterGuard{
 pub fn create_output_profile(&self,profile:&OutputProfile)->io::Result<()>{
  use std::{fs,io::Write};
  profile.validate()?;
  let dir=self.source.join("publications");let meta=fs::symlink_metadata(&dir)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid publication directory"));}
  let mut file=tempfile::NamedTempFile::new_in(&dir)?;
  file.write_all(&serde_json::to_vec(profile).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(dir.join(format!("profile-{}.json",profile.name.to_ascii_lowercase()))).map_err(|e|e.error)?;Ok(())
 }
 pub fn output_profile(&self,name:&str)->io::Result<OutputProfile>{
  use std::{fs,io::Read};
  if !safe_name(name){return Err(io::Error::other("Invalid profile name"));}
  let dir=self.source.join("publications");let meta=fs::symlink_metadata(&dir)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid publication directory"));}
  let path=dir.join(format!("profile-{}.json",name.to_ascii_lowercase()));let meta=fs::symlink_metadata(&path)?;
  if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid profile file"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
  if bytes.len()>65536{return Err(io::Error::other("Profile size limit"));}
  let profile:OutputProfile=serde_json::from_slice(&bytes).map_err(io::Error::other)?;profile.validate()?;
  if !profile.name.eq_ignore_ascii_case(name){return Err(io::Error::other("Profile identity mismatch"));}
  Ok(profile)
 }
}
#[cfg(test)]
mod profile_persistence_tests{
 use super::*;
 #[test]fn persists_profiles_and_rejects_case_collisions(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let profile=|name:&str|OutputProfile{schema_version:1,name:name.into(),pdf:true,html:false};
  g.create_output_profile(&profile("Staff")).unwrap();assert!(g.create_output_profile(&profile("staff")).is_err());
  assert!(g.output_profile("STAFF").unwrap().pdf);assert!(g.output_profile("../staff").is_err());
 }
}

#[derive(Debug,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum StageInspection{Missing,Incomplete,Verified,Invalid}
impl crate::locking::WriterGuard{
 /// Read-only recovery inspection; does not authorise or resume publication.
 pub fn inspect_publication_stage(&self,id:&str)->io::Result<StageInspection>{
  use std::{fs,io::Read};
  use sha2::{Digest,Sha256};
  let journal=self.prepared_publication(id)?;
  let root=self.source.join("publications");let dir=root.join(format!("{id}.stage"));
  let meta=match fs::symlink_metadata(&dir){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(StageInspection::Missing),Err(e)=>return Err(e)};
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&dir)?.starts_with(&root){return Ok(StageInspection::Invalid);}
  let mut found=0;
  for item in fs::read_dir(&dir)?{
   let item=item?;found+=1;
   if found>journal.manifest.entries.len()||!item.file_type()?.is_file(){return Ok(StageInspection::Invalid);}
   let name=item.file_name();
   let Some(entry)=journal.manifest.entries.iter().find(|e|Some(e.output_name.as_str())==name.to_str())else{return Ok(StageInspection::Invalid);};
   let mut bytes=Vec::new();fs::File::open(item.path())?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
   let hash:[u8;32]=Sha256::digest(&bytes).into();
   if bytes.len()>64*1024*1024||hash!=entry.output_hash{return Ok(StageInspection::Invalid);}
  }
  Ok(if found==journal.manifest.entries.len(){StageInspection::Verified}else{StageInspection::Incomplete})
 }
}

impl crate::locking::WriterGuard{
 fn ensure_publication_open(&self,id:&str)->io::Result<()>{
  self.prepared_publication(id)?;
  for suffix in ["staged","aborted","committed"]{
   match std::fs::symlink_metadata(self.source.join("publications").join(format!("{id}.{suffix}.json"))){
    Ok(_)=>return Err(io::Error::other("Publication no longer open for staging")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
  }
  Ok(())
 }
 /// Abort a private plan without deleting any staged bytes.
 pub fn abort_publication(&self,id:&str)->io::Result<()>{
  use std::{fs,io::Write};
  let mut journal=self.prepared_publication(id)?;
  let root=self.source.join("publications");
  if root.join(format!("{id}.committing.json")).symlink_metadata().is_ok(){return Err(io::Error::other("Publication commit started; inspect before recovery"));}
  match fs::symlink_metadata(root.join(format!("{id}.committed.json"))){
   Ok(_)=>return Err(io::Error::other("Committed publication cannot be aborted")),
   Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
  }
  match fs::symlink_metadata(root.join(format!("{id}.replacement.json"))){
   Ok(_)=>{if self.inspect_publication_replacement(id)?.iter().any(|s|!matches!(s.state,ReplacementArtifactState::Previous|ReplacementArtifactState::Unchanged)){return Err(io::Error::other("Replacement has changed or missing staff artifacts; restore previous generation before abort"));}},
   Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)
  }
  match fs::symlink_metadata(root.join(format!("{id}.lifecycle.json"))){
   Ok(_)=>{if self.inspect_lifecycle(id)?.iter().any(|(c,s)|if c.previous_hash.is_none(){s!="absent"}else{s!="previous"&&s!="unchanged"}){return Err(io::Error::other("Lifecycle must be restored before abort"));}},
   Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)
  }
  journal.advance(PublicationStage::Aborted)?;
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&serde_json::to_vec(&journal).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{id}.aborted.json"))).map_err(|e|e.error)?;Ok(())
 }
}
#[cfg(test)]
mod abort_tests{
 use super::*;
 #[test]fn abort_preserves_staging_and_prevents_reopening(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  use sha2::{Digest,Sha256};
  let j=PublicationJournal{schema_version:1,transaction_id:"test".into(),stage:PublicationStage::Prepared,manifest:PublicationManifest{schema_version:1,profile:"staff".into(),entries:vec![PublicationEntry{id:"A".into(),revision:1,source_hash:[1;32],output_name:"a.pdf".into(),output_hash:Sha256::digest(b"test").into()}]}};
  g.prepare_publication(&j).unwrap();g.stage_publication_artifact("test","a.pdf",b"test").unwrap();
  g.abort_publication("test").unwrap();assert!(g.abort_publication("test").is_err());assert!(g.seal_publication_stage("test").is_err());
  assert_eq!(std::fs::read(s.join("publications/test.stage/a.pdf")).unwrap(),b"test");
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
}

impl crate::locking::WriterGuard{
 /// Preserve a verified sealed stage privately. This is not a committed publication.
 pub fn archive_sealed_stage(&self,id:&str)->io::Result<()>{
  use std::{fs,io::{Read,Write}};
  use sha2::{Digest,Sha256};
  let prepared=self.prepared_publication(id)?;
  let root=self.source.join("publications");
  let marker=root.join(format!("{id}.staged.json"));let m=fs::symlink_metadata(&marker)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid staged marker"));}
  let mut bytes=Vec::new();fs::File::open(marker)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Journal size limit"));}
  let staged:PublicationJournal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  staged.validate()?;
  if staged.transaction_id!=id||staged.stage!=PublicationStage::Staged||staged.manifest!=prepared.manifest{return Err(io::Error::other("Staged journal mismatch"));}
  if self.inspect_publication_stage(id)?!=StageInspection::Verified{return Err(io::Error::other("Stage integrity failure"));}
  let archives=root.join("archives");let m=fs::symlink_metadata(&archives)?;
  if !m.is_dir()||m.file_type().is_symlink()||!fs::canonicalize(&archives)?.starts_with(&root){return Err(io::Error::other("Invalid archive root"));}
  let target=archives.join(id);fs::create_dir(&target)?;
  let pending=target.join(".incomplete");fs::OpenOptions::new().write(true).create_new(true).open(&pending)?.sync_all()?;
  let source=root.join(format!("{id}.stage"));let mut total=0usize;
  for entry in &staged.manifest.entries{
   let path=source.join(&entry.output_name);let m=fs::symlink_metadata(&path)?;
   if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid staged file"));}
   let mut data=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut data)?;
   let hash:[u8;32]=Sha256::digest(&data).into();total+=data.len();
   if data.len()>64*1024*1024||total>1024*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Archive integrity or size failure"));}
   let mut file=fs::OpenOptions::new().write(true).create_new(true).open(target.join(&entry.output_name))?;
   file.write_all(&data)?;file.sync_all()?;
  }
  let mut file=fs::OpenOptions::new().write(true).create_new(true).open(target.join("stage-manifest.json"))?;
  file.write_all(&bytes)?;file.sync_all()?;drop(file);fs::remove_file(pending)?;
  Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Check approval identity and output naming before a future publication commit.
 /// This does not prove that staged output was rendered from approved bytes.
 pub fn validate_publication_approvals(&self,id:&str)->io::Result<()>{
  let journal=self.prepared_publication(id)?;
  let profile=self.output_profile(&journal.manifest.profile)?;
  for entry in &journal.manifest.entries{
   let (candidate,approval)=self.approved_snapshot(&entry.id,entry.revision)?;
   if candidate.hash!=entry.source_hash||approval.source_hash!=entry.source_hash{return Err(io::Error::other("Publication source is not the approved revision"));}
   let extension=entry.output_name.rsplit('.').next().ok_or_else(||io::Error::other("Missing output extension"))?;
   if profile.filename(&entry.id,extension)?!=entry.output_name{return Err(io::Error::other("Publication filename does not match profile"));}
  }
  Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Verify a private archive against its original prepared manifest.
 pub fn verify_stage_archive(&self,id:&str)->io::Result<()>{
  use std::{fs,io::Read};
  use sha2::{Digest,Sha256};
  let prepared=self.prepared_publication(id)?;
  let root=self.source.join("publications");
  let archives=root.join("archives");let target=archives.join(id);
  for dir in [&archives,&target]{
   let m=fs::symlink_metadata(dir)?;
   if !m.is_dir()||m.file_type().is_symlink()||!fs::canonicalize(dir)?.starts_with(&root){return Err(io::Error::other("Invalid archive directory"));}
  }
  let read=|path:&std::path::Path,limit:u64|->io::Result<Vec<u8>>{
   let m=fs::symlink_metadata(path)?;
   if !m.is_file()||m.file_type().is_symlink()||m.len()>limit{return Err(io::Error::other("Invalid archive file"));}
   let mut bytes=Vec::new();fs::File::open(path)?.take(limit+1).read_to_end(&mut bytes)?;
   if bytes.len() as u64>limit{return Err(io::Error::other("Archive file size limit"));}Ok(bytes)
  };
  let marker=read(&target.join("stage-manifest.json"),16*1024*1024)?;
  let staged:PublicationJournal=serde_json::from_slice(&marker).map_err(io::Error::other)?;
  staged.validate()?;
  if staged.transaction_id!=id||staged.stage!=PublicationStage::Staged||staged.manifest!=prepared.manifest{return Err(io::Error::other("Archive manifest mismatch"));}
  let mut count=0;for item in fs::read_dir(&target)?{
   let item=item?;count+=1;
   if count>staged.manifest.entries.len()+1||!item.file_type()?.is_file(){return Err(io::Error::other("Unexpected archive entry"));}
   let name=item.file_name();
   if name!="stage-manifest.json"&&!staged.manifest.entries.iter().any(|e|Some(e.output_name.as_str())==name.to_str()){return Err(io::Error::other("Unexpected archive file"));}
  }
  if count!=staged.manifest.entries.len()+1{return Err(io::Error::other("Incomplete archive"));}
  let mut total=0u64;
  for entry in &staged.manifest.entries{
   let bytes=read(&target.join(&entry.output_name),64*1024*1024)?;
   total+=bytes.len() as u64;
   let hash:[u8;32]=Sha256::digest(&bytes).into();
   if total>1024*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Archive integrity failure"));}
  }
  Ok(())
 }
 /// Stage only HTML generated by the approved-source renderer and matching the plan.
 pub fn stage_approved_html(&self,id:&str,name:&str,theme:&str)->io::Result<()>{
  self.validate_publication_approvals(id)?;
  let journal=self.prepared_publication(id)?;
  let entry=journal.manifest.entries.iter().find(|e|e.output_name==name&&name.ends_with(".html")).ok_or_else(||io::Error::other("HTML artifact not in plan"))?;
  let preview=self.preview_approved(&entry.id,entry.revision,theme)?;
  if preview.source_hash!=entry.source_hash{return Err(io::Error::other("Approved source mismatch"));}
  self.stage_publication_artifact(id,name,preview.html.as_bytes())?;
  self.record_html_provenance(id,entry,theme)
 }
}

#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct HtmlProvenance{
 schema_version:u32,transaction_id:String,output_name:String,document_id:String,
 revision:u64,source_hash:[u8;32],candidate_hash:[u8;32],output_hash:[u8;32],theme:String,
}
impl crate::locking::WriterGuard{
 fn record_html_provenance(&self,id:&str,entry:&PublicationEntry,theme:&str)->io::Result<()>{
  use std::io::Write;
  let (_,approval)=self.approved_snapshot(&entry.id,entry.revision)?;
  let record=HtmlProvenance{schema_version:1,transaction_id:id.into(),output_name:entry.output_name.clone(),document_id:entry.id.clone(),revision:entry.revision,source_hash:entry.source_hash,candidate_hash:approval.candidate_hash,output_hash:entry.output_hash,theme:theme.into()};
  let root=self.source.join("publications");
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&serde_json::to_vec(&record).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{id}.{}.provenance.json",entry.output_name))).map_err(|e|e.error)?;Ok(())
 }
 /// Verify HTML provenance; PDF requires an explicitly trusted renderer.
 pub fn verify_publication_provenance(&self,id:&str)->io::Result<()>{
  self.verify_provenance_with_renderer(id,None)
 }
 pub fn verify_provenance_with_renderer(&self,id:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::Read};
  use sha2::{Digest,Sha256};
  self.validate_publication_approvals(id)?;
  let journal=self.prepared_publication(id)?;
  if self.inspect_publication_stage(id)?!=StageInspection::Verified{return Err(io::Error::other("Stage integrity failure"));}
  for entry in &journal.manifest.entries{
   if entry.output_name.ends_with(".pdf"){
    self.verify_pdf_provenance(id,entry,renderer.ok_or_else(||io::Error::other("Trusted PDF renderer required"))?)?;continue;
   }
   let path=self.source.join("publications").join(format!("{id}.{}.provenance.json",entry.output_name));
   let m=fs::symlink_metadata(&path)?;
   if !m.is_file()||m.file_type().is_symlink()||m.len()>65536{return Err(io::Error::other("Invalid provenance file"));}
   let mut bytes=Vec::new();fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
   if bytes.len()>65536{return Err(io::Error::other("Provenance size limit"));}
   let record:HtmlProvenance=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
   let (_,approval)=self.approved_snapshot(&entry.id,entry.revision)?;
   if record.schema_version!=1||record.transaction_id!=id||record.output_name!=entry.output_name||record.document_id!=entry.id||record.revision!=entry.revision||record.source_hash!=entry.source_hash||record.candidate_hash!=approval.candidate_hash||record.output_hash!=entry.output_hash{return Err(io::Error::other("Provenance identity mismatch"));}
   let preview=self.preview_approved(&entry.id,entry.revision,&record.theme)?;
   let hash:[u8;32]=Sha256::digest(preview.html.as_bytes()).into();
   if preview.source_hash!=entry.source_hash||hash!=entry.output_hash{return Err(io::Error::other("Approved rendering no longer matches staged output"));}
  }
  Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Persist a private readiness record only after provenance and archive verification.
 /// Does not distribute artifacts or claim a committed publication.
 pub fn mark_publication_ready(&self,id:&str)->io::Result<()>{
  self.mark_publication_ready_with_renderer(id,None)
 }
 pub fn mark_publication_ready_with_renderer(&self,id:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};
  let prepared=self.prepared_publication(id)?;
  if prepared.manifest.entries.is_empty(){return Err(io::Error::other("Empty publication plan"));}
  let root=self.source.join("publications");
  for suffix in ["aborted","committed"]{
   match fs::symlink_metadata(root.join(format!("{id}.{suffix}.json"))){
    Ok(_)=>return Err(io::Error::other("Publication already closed")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
  }
  let path=root.join(format!("{id}.staged.json"));let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid staged marker"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Journal size limit"));}
  let staged:PublicationJournal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  staged.validate()?;
  if staged.transaction_id!=id||staged.stage!=PublicationStage::Staged||staged.manifest!=prepared.manifest{return Err(io::Error::other("Staged journal mismatch"));}
  self.verify_provenance_with_renderer(id,renderer)?;
  self.verify_stage_archive(id)?;
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&bytes)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{id}.ready.json"))).map_err(|e|e.error)?;Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// First-publication-only transaction. Existing staff files are never replaced.
 /// A reservation remains on interruption; automatic replay is prohibited.
 pub fn commit_new_html_publication(&self,id:&str)->io::Result<()>{
  self.commit_new_publication(id,None)
 }
 pub fn commit_new_publication(&self,id:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  self.commit_new_publication_with_hook(id,renderer,|_|Ok(()))
 }
 fn commit_new_publication_with_hook(&self,id:&str,renderer:Option<&std::path::Path>,mut hook:impl FnMut(usize)->io::Result<()>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};
  use sha2::{Digest,Sha256};
  let mut journal=self.prepared_publication(id)?;
  if journal.manifest.entries.is_empty(){return Err(io::Error::other("Empty publication"));}
  let root=self.source.join("publications");
  for suffix in ["aborted","committed","committing","replacement","lifecycle"]{
   match fs::symlink_metadata(root.join(format!("{id}.{suffix}.json"))){
    Ok(_)=>return Err(io::Error::other("Closed or interrupted publication")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
  }
  let ready=root.join(format!("{id}.ready.json"));let m=fs::symlink_metadata(&ready)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid readiness marker"));}
  let mut bytes=Vec::new();fs::File::open(ready)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Readiness size limit"));}
  let record:PublicationJournal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  if record.schema_version!=1||record.transaction_id!=id||record.stage!=PublicationStage::Staged||record.manifest!=journal.manifest{return Err(io::Error::other("Readiness mismatch"));}
  self.verify_provenance_with_renderer(id,renderer)?;self.verify_stage_archive(id)?;
  let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
  if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
  let output=&roots.output;
  for entry in &journal.manifest.entries{
   match fs::symlink_metadata(output.join(&entry.output_name)){
    Ok(_)=>return Err(io::Error::other("Existing staff output; replacement not supported")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
  }
  let mut reservation=tempfile::NamedTempFile::new_in(&root)?;
  reservation.write_all(&bytes)?;reservation.as_file().sync_all()?;
  reservation.persist_noclobber(root.join(format!("{id}.committing.json"))).map_err(|e|e.error)?;
  hook(0)?;
  for (index,entry) in journal.manifest.entries.iter().enumerate(){
   let path=root.join("archives").join(id).join(&entry.output_name);
   let m=fs::symlink_metadata(&path)?;
   if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid archive artifact"));}
   let mut data=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut data)?;
   let hash:[u8;32]=Sha256::digest(&data).into();
   if data.len()>64*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Archive changed"));}
   if fs::canonicalize(output)?!=*output{return Err(io::Error::other("Staff root changed"));}
   let mut file=tempfile::NamedTempFile::new_in(output)?;
   file.write_all(&data)?;file.as_file().sync_all()?;
   file.persist_noclobber(output.join(&entry.output_name)).map_err(|e|e.error)?;
   hook(index+1)?;
  }
  if self.inspect_staff_publication(id)?.iter().any(|s|s.state!=StaffArtifactState::Matching){return Err(io::Error::other("Staff output verification failed"));}
  journal.advance(PublicationStage::Staged)?;journal.advance(PublicationStage::Committed)?;
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&serde_json::to_vec(&journal).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{id}.committed.json"))).map_err(|e|e.error)?;Ok(())
 }
}

#[derive(Debug,Serialize,PartialEq,Eq,Clone,Copy)]
#[serde(rename_all="snake_case")]
pub enum StaffArtifactState{Missing,Matching,Conflicting}
#[derive(Debug,Serialize)]
pub struct StaffArtifactInspection{pub output_name:String,pub state:StaffArtifactState}
impl crate::locking::WriterGuard{
 /// Read-only inspection of staff output after an interrupted commit.
 pub fn inspect_staff_publication(&self,id:&str)->io::Result<Vec<StaffArtifactInspection>>{
  use std::{fs,io::Read};
  use sha2::{Digest,Sha256};
  let journal=self.prepared_publication(id)?;
  let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
  if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
  let mut result=Vec::new();
  for entry in journal.manifest.entries{
   let path=roots.output.join(&entry.output_name);
   let state=match fs::symlink_metadata(&path){
    Err(e) if e.kind()==io::ErrorKind::NotFound=>StaffArtifactState::Missing,
    Err(e)=>return Err(e),
    Ok(m) if !m.is_file()||m.file_type().is_symlink()||m.len()>64*1024*1024=>StaffArtifactState::Conflicting,
    Ok(_)=>{
     let mut bytes=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
     let hash:[u8;32]=Sha256::digest(&bytes).into();
     if bytes.len()<=64*1024*1024&&hash==entry.output_hash{StaffArtifactState::Matching}else{StaffArtifactState::Conflicting}
    }
   };
   result.push(StaffArtifactInspection{output_name:entry.output_name,state});
  }
  Ok(result)
 }
}

impl crate::locking::WriterGuard{
 /// Explicitly resume a reserved first-time publication. Never replace a file.
 pub fn resume_new_html_publication(&self,id:&str)->io::Result<()>{
  self.resume_new_publication(id,None)
 }
 pub fn resume_new_publication(&self,id:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};
  use sha2::{Digest,Sha256};
  let mut journal=self.prepared_publication(id)?;
  let root=self.source.join("publications");
  for suffix in ["aborted","committed"]{
   match fs::symlink_metadata(root.join(format!("{id}.{suffix}.json"))){
    Ok(_)=>return Err(io::Error::other("Publication already closed")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
  }
  let path=root.join(format!("{id}.committing.json"));let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid commit reservation"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Reservation size limit"));}
  let reserved:PublicationJournal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  reserved.validate()?;
  if reserved.transaction_id!=id||reserved.stage!=PublicationStage::Staged||reserved.manifest!=journal.manifest||journal.manifest.entries.is_empty(){return Err(io::Error::other("Reservation mismatch"));}
  self.verify_provenance_with_renderer(id,renderer)?;self.verify_stage_archive(id)?;
  let states=self.inspect_staff_publication(id)?;
  if states.iter().any(|s|s.state==StaffArtifactState::Conflicting){return Err(io::Error::other("Conflicting staff artifact; manual recovery required"));}
  for (entry,state) in journal.manifest.entries.iter().zip(states){
   if state.state==StaffArtifactState::Matching{continue;}
   let path=root.join("archives").join(id).join(&entry.output_name);
   let m=fs::symlink_metadata(&path)?;
   if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid archive artifact"));}
   let mut data=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut data)?;
   let hash:[u8;32]=Sha256::digest(&data).into();
   if data.len()>64*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Archive changed"));}
   if fs::canonicalize(&self.output)?!=self.output{return Err(io::Error::other("Staff root changed"));}
   let mut file=tempfile::NamedTempFile::new_in(&self.output)?;
   file.write_all(&data)?;file.as_file().sync_all()?;
   file.persist_noclobber(self.output.join(&entry.output_name)).map_err(|e|e.error)?;
  }
  if self.inspect_staff_publication(id)?.iter().any(|s|s.state!=StaffArtifactState::Matching){return Err(io::Error::other("Staff output verification failed"));}
  journal.advance(PublicationStage::Staged)?;journal.advance(PublicationStage::Committed)?;
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&serde_json::to_vec(&journal).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{id}.committed.json"))).map_err(|e|e.error)?;Ok(())
 }
}

/// How far an unfinished publication transaction got, which decides the recovery actions.
#[derive(Debug,Serialize,PartialEq,Eq,Clone,Copy)]
#[serde(rename_all="snake_case")]
pub enum InterruptedKind{
 /// Planned or staged privately; staff output was never touched.
 Prepared,
 /// First-time commit started; staff output may be partly written. Resume only.
 CommitStarted,
 /// Changed-set lifecycle reserved or part applied over an earlier publication.
 Lifecycle,
 /// Whole-publication replacement reserved or part applied.
 Replacement,
}
#[derive(Debug,Serialize)]
pub struct InterruptedPublication{
 pub transaction_id:String,pub kind:InterruptedKind,pub profile:Option<String>,
 /// Output file names the transaction would publish.
 pub files:Vec<String>,pub stage:Option<StageInspection>,
 /// Existing recovery commands that apply: `publication_resume`/`lifecycle_apply`/`publication_replacement_execute`.
 pub can_resume:bool,
 /// `publication_abort`/`lifecycle_apply` (rollback)/`publication_replacement_rollback`.
 pub can_roll_back:bool,
 /// Set when the journal could not be read; no action is offered for such a record.
 pub problem:Option<String>,
}
const MAX_PUBLICATION_ENTRIES:usize=20000;
const MAX_INTERRUPTED:usize=1000;
impl crate::locking::WriterGuard{
 /// Read-only list of publication transactions that were started and neither committed nor aborted.
 /// Writes nothing, and does not attempt recovery. Sorted by transaction ID.
 pub fn interrupted_publications(&self)->io::Result<Vec<InterruptedPublication>>{
  use std::fs;
  let root=self.source.join("publications");
  let m=fs::symlink_metadata(&root)?;
  if !m.is_dir()||m.file_type().is_symlink()||fs::canonicalize(&root)?!=root{return Err(io::Error::other("Invalid publication directory"));}
  let exists=|name:String|->io::Result<bool>{match fs::symlink_metadata(root.join(name)){Ok(_)=>Ok(true),Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(false),Err(e)=>Err(e)}};
  let mut ids=std::collections::BTreeSet::new();
  for (i,item) in fs::read_dir(&root)?.enumerate(){
   if i>=MAX_PUBLICATION_ENTRIES{return Err(io::Error::new(io::ErrorKind::InvalidData,"Publication enumeration limit"));}
   let item=item?;
   if let Some(id)=item.file_name().to_str().and_then(|n|n.strip_suffix(".prepared.json")){
    if !exists(format!("{id}.aborted.json"))?&&!exists(format!("{id}.committed.json"))?{ids.insert(id.to_owned());}
   }
  }
  if ids.len()>MAX_INTERRUPTED{return Err(io::Error::new(io::ErrorKind::InvalidData,"Interrupted publication limit"));}
  let mut out=Vec::new();
  for id in ids{
   let kind=if !safe_name(&id){InterruptedKind::Prepared}
    else if exists(format!("{id}.replacement.json"))?{InterruptedKind::Replacement}
    else if exists(format!("{id}.lifecycle.json"))?{InterruptedKind::Lifecycle}
    else if exists(format!("{id}.committing.json"))?{InterruptedKind::CommitStarted}
    else{InterruptedKind::Prepared};
   let journal=if safe_name(&id){self.prepared_publication(&id).map_err(|e|e.to_string())}else{Err("Unrecognised transaction name".to_string())};
   out.push(match journal{
    Ok(journal)=>{
     let (stage,mut problem)=match self.inspect_publication_stage(&id){Ok(s)=>(Some(s),None),Err(e)=>(None,Some(e.to_string()))};
     if problem.is_none(){
      let record_check=match kind{
       InterruptedKind::Lifecycle=>self.lifecycle_record(&id).map(|_|()),
       InterruptedKind::Replacement=>self.replacement_reservation(&id).map(|_|()),
       InterruptedKind::CommitStarted=>self.verify_commit_reservation_readable(&id,&journal),
       InterruptedKind::Prepared=>Ok(()),
      };
      if let Err(err)=record_check{problem=Some(err.to_string());}
     }
     InterruptedPublication{
      transaction_id:id,kind,profile:Some(journal.manifest.profile),files:journal.manifest.entries.into_iter().map(|e|e.output_name).collect(),stage,
      can_resume:problem.is_none()&&kind!=InterruptedKind::Prepared,
      can_roll_back:problem.is_none()&&kind!=InterruptedKind::CommitStarted,problem,
     }
    }
    Err(problem)=>InterruptedPublication{transaction_id:id,kind,profile:None,files:Vec::new(),stage:None,can_resume:false,can_roll_back:false,problem:Some(problem)},
   });
  }
  Ok(out)
 }
 fn verify_commit_reservation_readable(&self,id:&str,journal:&PublicationJournal)->io::Result<()>{
  use std::{fs,io::Read};
  let path=self.source.join("publications").join(format!("{id}.committing.json"));
  let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>16*1024*1024{return Err(io::Error::other("Invalid commit reservation"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Reservation size limit"));}
  let reserved:PublicationJournal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  reserved.validate()?;
  if reserved.transaction_id!=id||reserved.stage!=PublicationStage::Staged||reserved.manifest!=journal.manifest||journal.manifest.entries.is_empty(){
   return Err(io::Error::other("Reservation mismatch"));
  }
  Ok(())
 }
}

#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct PdfProvenance{
 schema_version:u32,transaction_id:String,output_name:String,document_id:String,
 revision:u64,source_hash:[u8;32],candidate_hash:[u8;32],output_hash:[u8;32],
 theme:String,typst_source_hash:[u8;32],executable_hash:[u8;32],
}
fn executable_digest(path:&std::path::Path)->io::Result<[u8;32]>{
 use std::{fs,process::Command};use sha2::{Digest,Sha256};
 if !path.is_absolute(){return Err(io::Error::other("Absolute executable path required"));}
 let canonical=fs::canonicalize(path)?;
 let m=fs::symlink_metadata(&canonical)?;
 if !m.is_file()||m.file_type().is_symlink()||m.len()>256*1024*1024{return Err(io::Error::other("Invalid renderer executable"));}
 // Do not hash the full binary: on Windows a whole-file read before Typst spawn
 // has produced PDF bytes that no longer match an earlier compile in-process.
 let version=Command::new(&canonical).arg("--version").output().map_err(io::Error::other)?;
 if !version.status.success()||version.stdout.len()>4096{return Err(io::Error::other("Renderer identity check failed"));}
 let mut hash=Sha256::new();
 hash.update(canonical.to_string_lossy().as_bytes());
 hash.update(m.len().to_le_bytes());
 hash.update(&version.stdout);
 Ok(hash.finalize().into())
}
impl crate::locking::WriterGuard{
 /// Capture PDF build provenance privately; does not enable PDF distribution.
 pub fn stage_approved_pdf(&self,id:&str,name:&str,theme:&str,executable:&std::path::Path)->io::Result<()>{
  use sha2::{Digest,Sha256};use std::io::Write;
  self.ensure_publication_open(id)?;self.validate_publication_approvals(id)?;
  let journal=self.prepared_publication(id)?;
  let entry=journal.manifest.entries.iter().find(|e|e.output_name==name&&name.ends_with(".pdf")).ok_or_else(||io::Error::other("PDF artifact not in plan"))?;
  let (_,approval)=self.approved_snapshot(&entry.id,entry.revision)?;
  let preview=self.preview_approved(&entry.id,entry.revision,theme)?;
  let executable_hash=executable_digest(executable)?;
  let bytes=self.compile_approved_pdf(&entry.id,entry.revision,theme,executable)?;
  let after=self.preview_approved(&entry.id,entry.revision,theme)?;
  if executable_digest(executable)?!=executable_hash||after.typst!=preview.typst||preview.source_hash!=entry.source_hash{return Err(io::Error::other("Renderer or presentation changed during compilation"));}
  self.stage_publication_artifact(id,name,&bytes)?;
  let record=PdfProvenance{schema_version:1,transaction_id:id.into(),output_name:name.into(),document_id:entry.id.clone(),revision:entry.revision,source_hash:entry.source_hash,candidate_hash:approval.candidate_hash,output_hash:entry.output_hash,theme:theme.into(),typst_source_hash:Sha256::digest(preview.typst.as_bytes()).into(),executable_hash};
  let root=self.source.join("publications");let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&serde_json::to_vec(&record).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{id}.{name}.pdf-provenance.json"))).map_err(|e|e.error)?;Ok(())
 }
}

impl crate::locking::WriterGuard{
 fn verify_pdf_provenance(&self,id:&str,entry:&PublicationEntry,renderer:&std::path::Path)->io::Result<()>{
  use std::{fs,io::Read};use sha2::{Digest,Sha256};
  let path=self.source.join("publications").join(format!("{id}.{}.pdf-provenance.json",entry.output_name));
  let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>65536{return Err(io::Error::other("Invalid PDF provenance file"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
  if bytes.len()>65536{return Err(io::Error::other("PDF provenance size limit"));}
  let record:PdfProvenance=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  let (_,approval)=self.approved_snapshot(&entry.id,entry.revision)?;
  if record.schema_version!=1||record.transaction_id!=id||record.output_name!=entry.output_name||record.document_id!=entry.id||record.revision!=entry.revision||record.source_hash!=entry.source_hash||record.candidate_hash!=approval.candidate_hash||record.output_hash!=entry.output_hash{return Err(io::Error::other("PDF provenance identity mismatch"));}
  let preview=self.preview_approved(&entry.id,entry.revision,&record.theme)?;
  let source_hash:[u8;32]=Sha256::digest(preview.typst.as_bytes()).into();
  if preview.source_hash!=entry.source_hash||source_hash!=record.typst_source_hash||executable_digest(renderer)?!=record.executable_hash{return Err(io::Error::other("PDF renderer or source mismatch"));}
  let pdf=self.compile_approved_pdf(&entry.id,entry.revision,&record.theme,renderer)?;
  let hash:[u8;32]=Sha256::digest(&pdf).into();
  if hash!=entry.output_hash||executable_digest(renderer)?!=record.executable_hash{return Err(io::Error::other("PDF rebuild does not match staged output"));}
  Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Read a committed record and verify its private archive independently of
 /// current approval status (historical approvals may have been superseded).
 pub fn committed_publication(&self,id:&str)->io::Result<PublicationJournal>{
  use std::{fs,io::Read};
  let prepared=self.prepared_publication(id)?;
  let path=self.source.join("publications").join(format!("{id}.committed.json"));
  let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>16*1024*1024{return Err(io::Error::other("Invalid committed record"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Committed record size limit"));}
  let record:PublicationJournal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  record.validate()?;
  if record.transaction_id!=id||record.stage!=PublicationStage::Committed||record.manifest!=prepared.manifest{return Err(io::Error::other("Committed record mismatch"));}
  self.verify_stage_archive(id)?;Ok(record)
 }
 /// Preflight replacement against an explicit previous committed transaction.
 /// No staff writes: the caller must separately implement a recoverable swap.
 pub fn validate_publication_replacement(&self,previous:&str,next:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  if previous==next{return Err(io::Error::other("Replacement requires distinct transactions"));}
  self.require_current_publication(previous)?;
  self.reject_pending_replacement(previous,Some(next))?;
  let old=self.committed_publication(previous)?;
  let new=self.prepared_publication(next)?;
  if old.manifest.profile!=new.manifest.profile||old.manifest.entries.is_empty()||old.manifest.entries.len()!=new.manifest.entries.len(){return Err(io::Error::other("Replacement requires identical profile and artifact set"));}
  for entry in &new.manifest.entries{
   let prior=old.manifest.entries.iter().find(|e|e.output_name==entry.output_name&&e.id==entry.id).ok_or_else(||io::Error::other("Replacement artifact identity mismatch"))?;
   if entry.revision<prior.revision{return Err(io::Error::other("Replacement would downgrade revision"));}
   if entry.revision==prior.revision{self.validate_unchanged_approved_dependencies(entry)?;}
  }
  if self.inspect_staff_publication(previous)?.iter().any(|s|s.state!=StaffArtifactState::Matching){return Err(io::Error::other("Existing staff output differs from committed archive"));}
  self.verify_provenance_with_renderer(next,renderer)?;self.verify_stage_archive(next)?;
  Ok(())
 }
}

#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplacementReservation{schema_version:u32,previous:String,next:String,previous_manifest:PublicationManifest,next_manifest:PublicationManifest}
#[derive(Debug,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum ReplacementArtifactState{Previous,Next,Unchanged,Missing,Conflicting}
#[derive(Debug,Serialize)]
pub struct ReplacementInspection{pub output_name:String,pub state:ReplacementArtifactState}
impl crate::locking::WriterGuard{
 /// Reserve a replacement privately. No staff output is changed.
 pub fn reserve_publication_replacement(&self,previous:&str,next:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::Write};
  self.validate_publication_replacement(previous,next,renderer)?;
  let root=self.source.join("publications");
  for suffix in ["aborted","committed","committing"]{
   match fs::symlink_metadata(root.join(format!("{next}.{suffix}.json"))){
    Ok(_)=>return Err(io::Error::other("Replacement transaction closed or reserved")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
  }
  let record=ReplacementReservation{schema_version:1,previous:previous.into(),next:next.into(),previous_manifest:self.committed_publication(previous)?.manifest,next_manifest:self.prepared_publication(next)?.manifest};
  let bytes=serde_json::to_vec(&record).map_err(io::Error::other)?;
  if bytes.len()>32*1024*1024{return Err(io::Error::other("Replacement journal size limit"));}
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&bytes)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{next}.replacement.json"))).map_err(|e|e.error)?;Ok(())
 }
 fn replacement_reservation(&self,next:&str)->io::Result<ReplacementReservation>{
  use std::{fs,io::Read};
  let prepared=self.prepared_publication(next)?;
  let path=self.source.join("publications").join(format!("{next}.replacement.json"));
  let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>32*1024*1024{return Err(io::Error::other("Invalid replacement reservation"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(32*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>32*1024*1024{return Err(io::Error::other("Replacement journal size limit"));}
  let record:ReplacementReservation=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  if record.schema_version!=1||record.next!=next||record.previous==next||record.next_manifest!=prepared.manifest||record.previous_manifest!=self.committed_publication(&record.previous)?.manifest{return Err(io::Error::other("Replacement reservation mismatch"));}
  Ok(record)
 }
 /// Classify staff files against both generations without modifying them.
 pub fn inspect_publication_replacement(&self,next:&str)->io::Result<Vec<ReplacementInspection>>{
  let record=self.replacement_reservation(next)?;
  let previous=self.inspect_staff_publication(&record.previous)?;
  let current=self.inspect_staff_publication(next)?;
  let mut result=Vec::new();
  for item in current{
   let old=previous.iter().find(|p|p.output_name==item.output_name).ok_or_else(||io::Error::other("Replacement artifact mismatch"))?;
   let state=match (&old.state,&item.state){
    (StaffArtifactState::Matching,StaffArtifactState::Matching)=>ReplacementArtifactState::Unchanged,
    (StaffArtifactState::Matching,_)=>ReplacementArtifactState::Previous,
    (_,StaffArtifactState::Matching)=>ReplacementArtifactState::Next,
    (StaffArtifactState::Missing,StaffArtifactState::Missing)=>ReplacementArtifactState::Missing,
    _=>ReplacementArtifactState::Conflicting
   };
   result.push(ReplacementInspection{output_name:item.output_name,state});
  }
  Ok(result)
 }
}

impl crate::locking::WriterGuard{
 /// Restore a missing historical artifact without overwriting staff content.
 /// Requires the historical revision to remain actively approved and its
 /// original rendering provenance to verify with the supplied renderer.
 pub fn restore_missing_committed_artifact(&self,id:&str,name:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};use sha2::{Digest,Sha256};
  self.require_current_publication(id)?;
  self.reject_pending_replacement(id,None)?;
  let record=self.committed_publication(id)?;
  self.verify_provenance_with_renderer(id,renderer)?;
  let entry=record.manifest.entries.iter().find(|e|e.output_name==name).ok_or_else(||io::Error::other("Artifact not in committed manifest"))?;
  let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
  if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
  let path=self.source.join("publications").join("archives").join(id).join(name);
  let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid archive artifact"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
  let hash:[u8;32]=Sha256::digest(&bytes).into();
  if bytes.len()>64*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Archive changed"));}
  let mut file=tempfile::NamedTempFile::new_in(&roots.output)?;
  file.write_all(&bytes)?;file.as_file().sync_all()?;
  file.persist_noclobber(roots.output.join(name)).map_err(|e|e.error)?;Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Execute or resume an explicitly reserved replacement. Requires exclusive
 /// external access to staff output during the swap (local lock is cooperative).
 pub fn execute_publication_replacement(&self,next:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};use sha2::{Digest,Sha256};
  let record=self.replacement_reservation(next)?;
  self.require_current_publication(&record.previous)?;
  self.reject_pending_replacement(&record.previous,Some(next))?;
  let mut journal=self.prepared_publication(next)?;
  let root=self.source.join("publications");
  for suffix in ["aborted","committed","committing"]{
   match fs::symlink_metadata(root.join(format!("{next}.{suffix}.json"))){
    Ok(_)=>return Err(io::Error::other("Replacement closed or incompatible reservation")),
    Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
   }
  }
  self.verify_provenance_with_renderer(next,renderer)?;self.verify_stage_archive(next)?;
  for entry in &journal.manifest.entries{
   let old=record.previous_manifest.entries.iter().find(|e|e.id==entry.id&&e.output_name==entry.output_name).ok_or_else(||io::Error::other("Replacement identity mismatch"))?;
   if entry.revision<old.revision{return Err(io::Error::other("Replacement downgrade"));}
   if entry.revision==old.revision{self.validate_unchanged_approved_dependencies(entry)?;}
  }
  let states=self.inspect_publication_replacement(next)?;
  if states.iter().any(|s|matches!(s.state,ReplacementArtifactState::Missing|ReplacementArtifactState::Conflicting)){return Err(io::Error::other("Missing or conflicting staff file; manual recovery required"));}
  let read=|path:&std::path::Path,expected:[u8;32]|->io::Result<Vec<u8>>{
   let m=fs::symlink_metadata(path)?;
   if !m.is_file()||m.file_type().is_symlink()||m.len()>64*1024*1024{return Err(io::Error::other("Invalid replacement artifact"));}
   let mut data=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut data)?;
   let hash:[u8;32]=Sha256::digest(&data).into();
   if data.len()>64*1024*1024||hash!=expected{return Err(io::Error::other("Replacement artifact changed"));}Ok(data)
  };
  for state in states{
   if state.state!=ReplacementArtifactState::Previous{continue;}
   let entry=journal.manifest.entries.iter().find(|e|e.output_name==state.output_name).ok_or_else(||io::Error::other("Missing next entry"))?;
   let old=record.previous_manifest.entries.iter().find(|e|e.output_name==state.output_name&&e.id==entry.id).ok_or_else(||io::Error::other("Missing previous entry"))?;
   let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
   if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
   let destination=roots.output.join(&entry.output_name);
   let data=read(&root.join("archives").join(next).join(&entry.output_name),entry.output_hash)?;
   let mut file=tempfile::NamedTempFile::new_in(&roots.output)?;
   file.write_all(&data)?;file.as_file().sync_all()?;
   read(&destination,old.output_hash)?;
   file.persist(&destination).map_err(|e|e.error)?;
   self.record_replacement_event(next,&entry.output_name,"forward",entry.output_hash)?;
  }
  if self.inspect_staff_publication(next)?.iter().any(|s|s.state!=StaffArtifactState::Matching){return Err(io::Error::other("Replacement verification failed"));}
  journal.advance(PublicationStage::Staged)?;journal.advance(PublicationStage::Committed)?;
  let mut file=tempfile::NamedTempFile::new_in(&root)?;
  file.write_all(&serde_json::to_vec(&journal).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(root.join(format!("{next}.committed.json"))).map_err(|e|e.error)?;Ok(())
 }
}

#[derive(Debug,Serialize)]
pub struct ApprovedDependencyImpact{
 pub document_id:String,pub revision:u64,pub output_name:String,
 pub changes:Vec<crate::dependencies::DependencyChange>,pub requires_review:bool,pub error:Option<String>,
}
impl crate::locking::WriterGuard{
 /// Compare a committed publication's captured dependencies with current files.
 /// An unresolved dependency or inactive approval blocks automatic rebuilding.
 pub fn publication_dependency_impact(&self,id:&str)->io::Result<Vec<ApprovedDependencyImpact>>{
  let journal=self.committed_publication(id)?;
  let mut result=Vec::new();
  for entry in journal.manifest.entries{
   let comparison=(||->io::Result<Vec<crate::dependencies::DependencyChange>>{
    let (candidate,_)=self.approved_snapshot(&entry.id,entry.revision)?;
    if candidate.hash!=entry.source_hash{return Err(io::Error::other("Approved source mismatch"));}
    let paths:Vec<String>=candidate.dependencies.iter().map(|p|p.path.clone()).collect();
    let current=self.pin_dependencies(&paths)?;
    crate::dependencies::dependency_changes(&candidate.dependencies,&current)
   })();
   let (changes,error)=match comparison{Ok(changes)=>(changes,None),Err(e)=>(Vec::new(),Some(e.to_string()))};
   let requires_review=error.is_some()||!changes.is_empty();
   result.push(ApprovedDependencyImpact{document_id:entry.id,revision:entry.revision,output_name:entry.output_name,changes,requires_review,error});
  }
  Ok(result)
 }
 /// Presentation-only rebuilds may proceed only when captured substantive
 /// dependencies remain unchanged. This does not itself authorise publication.
 pub fn validate_presentation_rebuild(&self,id:&str)->io::Result<()>{
  if self.publication_dependency_impact(id)?.iter().any(|e|e.requires_review){return Err(io::Error::other("Dependency change or unresolved approval requires review"));}
  Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Prepare a presentation-only rebuild of a committed HTML artifact set.
 /// PDF plans require separate deterministic compilation support.
 pub fn prepare_html_rebuild(&self,previous:&str,next:&str,theme:&str)->io::Result<()>{
  use sha2::{Digest,Sha256};
  self.validate_presentation_rebuild(previous)?;
  let old=self.committed_publication(previous)?;
  if old.manifest.entries.is_empty()||old.manifest.entries.iter().any(|e|!e.output_name.ends_with(".html")){return Err(io::Error::other("HTML-only rebuild required"));}
  let mut entries=Vec::new();
  for entry in old.manifest.entries{
   let preview=self.preview_approved(&entry.id,entry.revision,theme)?;
   if preview.source_hash!=entry.source_hash{return Err(io::Error::other("Rebuild source mismatch"));}
   entries.push(PublicationEntry{output_hash:Sha256::digest(preview.html.as_bytes()).into(),..entry});
  }
  let journal=PublicationJournal{schema_version:1,transaction_id:next.into(),manifest:PublicationManifest{schema_version:1,profile:old.manifest.profile,entries},stage:PublicationStage::Prepared};
  self.prepare_publication(&journal)
 }
}

#[derive(Debug,Serialize)]
pub struct PublicationImpactReport{pub transaction_id:String,pub artifacts:Vec<ApprovedDependencyImpact>,pub error:Option<String>}
impl crate::locking::WriterGuard{
 /// Enumerate historical committed transactions, including superseded ones.
 pub fn workspace_publication_impact(&self)->io::Result<Vec<PublicationImpactReport>>{
  use std::fs;
  let root=self.source.join("publications");
  let m=fs::symlink_metadata(&root)?;
  if !m.is_dir()||m.file_type().is_symlink()||fs::canonicalize(&root)?!=root{return Err(io::Error::other("Invalid publication directory"));}
  let mut reports=Vec::new();
  for (i,item) in fs::read_dir(root)?.enumerate(){
   if i>=20000{return Err(io::Error::other("Publication enumeration limit"));}
   let item=item?;let name=item.file_name();
   let Some(name)=name.to_str() else{continue;};
   let Some(id)=name.strip_suffix(".committed.json") else{continue;};
   let (artifacts,error)=match self.publication_dependency_impact(id){Ok(a)=>(a,None),Err(e)=>(Vec::new(),Some(e.to_string()))};
   reports.push(PublicationImpactReport{transaction_id:id.into(),artifacts,error});
   if reports.len()>1000{return Err(io::Error::other("Committed publication count limit"));}
  }
  reports.sort_by(|a,b|a.transaction_id.cmp(&b.transaction_id));Ok(reports)
 }
 /// Prepare a mixed-format rebuild without distributing any artifacts.
 pub fn prepare_publication_rebuild(&self,previous:&str,next:&str,theme:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use sha2::{Digest,Sha256};
  self.validate_presentation_rebuild(previous)?;
  let old=self.committed_publication(previous)?;
  if old.manifest.entries.is_empty(){return Err(io::Error::other("Empty rebuild"));}
  let mut entries=Vec::new();
  for entry in old.manifest.entries{
   let preview=self.preview_approved(&entry.id,entry.revision,theme)?;
   if preview.source_hash!=entry.source_hash{return Err(io::Error::other("Rebuild source mismatch"));}
   let bytes=if entry.output_name.ends_with(".pdf"){
    self.compile_approved_pdf(&entry.id,entry.revision,theme,renderer.ok_or_else(||io::Error::other("Trusted renderer required"))?)?
   }else{preview.html.into_bytes()};
   entries.push(PublicationEntry{output_hash:Sha256::digest(&bytes).into(),..entry});
  }
  self.prepare_publication(&PublicationJournal{schema_version:1,transaction_id:next.into(),manifest:PublicationManifest{schema_version:1,profile:old.manifest.profile,entries},stage:PublicationStage::Prepared})
 }
}

impl crate::locking::WriterGuard{
 fn validate_unchanged_approved_dependencies(&self,entry:&PublicationEntry)->io::Result<()>{
  let (candidate,_)=self.approved_snapshot(&entry.id,entry.revision)?;
  if candidate.hash!=entry.source_hash{return Err(io::Error::other("Approved source mismatch"));}
  let paths:Vec<String>=candidate.dependencies.iter().map(|p|p.path.clone()).collect();
  let current=self.pin_dependencies(&paths)?;
  if !crate::dependencies::dependency_changes(&candidate.dependencies,&current)?.is_empty(){return Err(io::Error::other("Substantive dependency changes require new approval"));}
  Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Select current transactions by committed replacement lineage, never timestamps.
 pub fn current_publications(&self)->io::Result<Vec<String>>{
  use std::{fs,collections::{BTreeSet,BTreeMap}};
  let root=self.source.join("publications");let m=fs::symlink_metadata(&root)?;
  if !m.is_dir()||m.file_type().is_symlink()||fs::canonicalize(&root)?!=root{return Err(io::Error::other("Invalid publication directory"));}
  let mut ids=BTreeSet::new();
  for (i,item) in fs::read_dir(&root)?.enumerate(){if i>=20000{return Err(io::Error::other("Publication enumeration limit"));}let item=item?;if let Some(id)=item.file_name().to_str().and_then(|n|n.strip_suffix(".committed.json")){self.committed_publication(id)?;ids.insert(id.to_owned());}}
  if ids.len()>1000{return Err(io::Error::other("Publication count limit"));}
  let mut successors=BTreeMap::new();
  for id in &ids{match fs::symlink_metadata(root.join(format!("{id}.replacement.json"))){Ok(_)=>{let r=self.replacement_reservation(id)?;if !ids.contains(&r.previous)||successors.insert(r.previous,id.clone()).is_some(){return Err(io::Error::other("Ambiguous publication lineage"));}},Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)}}
  for id in &ids{match fs::symlink_metadata(root.join(format!("{id}.lifecycle.json"))){Ok(_)=>{let r=self.lifecycle_record(id)?;if !ids.contains(&r.previous)||successors.insert(r.previous,id.clone()).is_some(){return Err(io::Error::other("Ambiguous lifecycle lineage"));}},Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)}}
  for id in &ids{let mut seen=BTreeSet::new();let mut cursor=id;while let Some(next)=successors.get(cursor){if !seen.insert(cursor){return Err(io::Error::other("Publication lineage cycle"));}cursor=next;}}
  let mut names=BTreeSet::new();let mut current=Vec::new();
  for id in ids.iter().filter(|id|!successors.contains_key(*id)){for entry in self.committed_publication(id)?.manifest.entries{if !names.insert(entry.output_name.to_ascii_lowercase()){return Err(io::Error::other("Overlapping current publications"));}}current.push(id.clone());}
  Ok(current)
 }
 pub fn current_publication_impact(&self)->io::Result<Vec<PublicationImpactReport>>{
  self.current_publications()?.into_iter().map(|id|{let (artifacts,error)=match self.publication_dependency_impact(&id){Ok(a)=>(a,None),Err(e)=>(Vec::new(),Some(e.to_string()))};Ok(PublicationImpactReport{transaction_id:id,artifacts,error})}).collect()
 }
 /// Configuration changes are deliberately blocked once a profile has committed output.
 pub fn replace_unused_output_profile(&self,expected:&OutputProfile,next:&OutputProfile)->io::Result<()>{
  use std::{fs,io::Write};expected.validate()?;next.validate()?;
  if expected.name!=next.name{return Err(io::Error::other("Profile rename unsupported"));}
  let current=self.output_profile(&expected.name)?;
  if serde_json::to_vec(&current).map_err(io::Error::other)?!=serde_json::to_vec(expected).map_err(io::Error::other)?{return Err(io::Error::other("Profile changed"));}
  let root=self.source.join("publications");
  for (i,item) in fs::read_dir(&root)?.enumerate(){if i>=20000{return Err(io::Error::other("Publication enumeration limit"));}let item=item?;if let Some(id)=item.file_name().to_str().and_then(|n|n.strip_suffix(".prepared.json")){if self.prepared_publication(id)?.manifest.profile.eq_ignore_ascii_case(&expected.name){return Err(io::Error::other("Profile has publication history"));}}}
  let mut temp=tempfile::NamedTempFile::new_in(&root)?;temp.write_all(&serde_json::to_vec(next).map_err(io::Error::other)?)?;temp.as_file().sync_all()?;
  if serde_json::to_vec(&self.output_profile(&expected.name)?).map_err(io::Error::other)?!=serde_json::to_vec(expected).map_err(io::Error::other)?{return Err(io::Error::other("Profile changed"));}
  temp.persist(root.join(format!("profile-{}.json",expected.name.to_ascii_lowercase()))).map_err(|e|e.error)?;Ok(())
 }
}

#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicationSelection{pub id:String,pub revision:u64}
impl crate::locking::WriterGuard{
 /// Generate a private plan from approved snapshots only. No staff writes.
 pub fn prepare_selected_publication(&self,transaction:&str,profile:&str,theme:&str,selection:&[PublicationSelection],renderer:Option<&std::path::Path>)->io::Result<PublicationJournal>{
  use sha2::{Digest,Sha256};
  if !safe_name(transaction)||selection.is_empty()||selection.len()>100{return Err(io::Error::other("Invalid publication selection"));}
  let profile=self.output_profile(profile)?;profile.validate()?;
  let mut entries=Vec::new();let mut ids=HashSet::new();
  for item in selection{
   if !ids.insert(&item.id){return Err(io::Error::other("Duplicate selected document"));}
   let preview=self.preview_approved(&item.id,item.revision,theme)?;
   for extension in ["html","pdf"]{
    if (extension=="html"&&!profile.html)||(extension=="pdf"&&!profile.pdf){continue;}
    let bytes=if extension=="html"{preview.html.as_bytes().to_vec()}else{self.compile_approved_pdf(&item.id,item.revision,theme,renderer.ok_or_else(||io::Error::other("Trusted renderer required"))?)?};
    entries.push(PublicationEntry{id:item.id.clone(),revision:item.revision,source_hash:preview.source_hash,output_name:profile.filename(&item.id,extension)?,output_hash:Sha256::digest(&bytes).into()});
   }
  }
  let journal=PublicationJournal{schema_version:1,transaction_id:transaction.into(),manifest:PublicationManifest{schema_version:1,profile:profile.name,entries},stage:PublicationStage::Prepared};
  self.prepare_publication(&journal)?;Ok(journal)
 }
}

#[cfg(test)]
mod staff_inspection_tests{
 use super::*;
 #[test]
 fn distinguishes_missing_matching_and_conflicting_staff_files(){
  use sha2::{Digest,Sha256};use std::fs;
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();
  let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let journal=PublicationJournal{schema_version:1,transaction_id:"test".into(),stage:PublicationStage::Prepared,manifest:PublicationManifest{schema_version:1,profile:"default".into(),entries:vec![PublicationEntry{id:"POL-1".into(),revision:1,source_hash:[1;32],output_name:"policy.html".into(),output_hash:Sha256::digest(b"Approved").into()}]}};
  g.prepare_publication(&journal).unwrap();
  assert_eq!(g.inspect_staff_publication("test").unwrap()[0].state,StaffArtifactState::Missing);
  fs::write(o.join("policy.html"),b"Approved").unwrap();
  assert_eq!(g.inspect_staff_publication("test").unwrap()[0].state,StaffArtifactState::Matching);
  fs::write(o.join("policy.html"),b"External").unwrap();
  assert_eq!(g.inspect_staff_publication("test").unwrap()[0].state,StaffArtifactState::Conflicting);
  assert_eq!(fs::read(o.join("policy.html")).unwrap(),b"External");
 }
}

#[cfg(test)]
mod publication_acceptance {
 use super::*;
 use sha2::{Digest,Sha256};
 use std::{fs,path::Path};
 #[test]
 fn approved_only_publication_resumes_without_replacing_matching_files(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();
  let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  g.create_theme("base",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: Synthetic\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n").unwrap()).unwrap();
  g.create_output_profile(&OutputProfile{schema_version:1,name:"staff".into(),html:true,pdf:false}).unwrap();
  let mut selection=Vec::new();
  for id in ["A","B"]{
   let filename=format!("{id}.md");let path=Path::new(&filename);
   let source=format!("---\nid: {id}\ntitle: Policy {id}\ncollection: policies\n---\nApproved content {id}\n");
   let saved=g.create_managed_document(path,&source).unwrap();
   selection.push(PublicationSelection{id:id.into(),revision:1});
   assert!(g.prepare_selected_publication("unapproved","staff","base",&selection,None).is_err());
   g.checkpoint(path,saved.hash,"Initial").unwrap();g.request_review(id,1,"Reviewer").unwrap();
   g.capture_approval_candidate(path,1,saved.hash,"Approver").unwrap();
   g.finalise_approval(id,1,g.approval_candidate_digest(id,1).unwrap(),"Approver").unwrap();
   g.replace_managed_document(path,saved.hash,&source.replace("Approved content","Unpublished draft")).unwrap();
  }
  let plan=g.prepare_selected_publication("first","staff","base",&selection,None).unwrap();
  for entry in &plan.manifest.entries{g.stage_approved_html("first",&entry.output_name,"base").unwrap();}
  g.seal_publication_stage("first").unwrap();g.archive_sealed_stage("first").unwrap();g.mark_publication_ready("first").unwrap();
  assert_eq!(fs::read_dir(&o).unwrap().count(),0);
  assert!(g.commit_new_publication_with_hook("first",None,|n|if n==1{Err(io::Error::other("Injected interruption"))}else{Ok(())}).is_err());
  let states=g.inspect_staff_publication("first").unwrap();
  assert_eq!(states[0].state,StaffArtifactState::Matching);assert_eq!(states[1].state,StaffArtifactState::Missing);
  let first=o.join(&states[0].output_name);let original=fs::read(&first).unwrap();
  fs::write(&first,b"External conflict").unwrap();
  assert!(g.resume_new_html_publication("first").is_err());
  assert_eq!(fs::read(&first).unwrap(),b"External conflict");
  fs::write(&first,&original).unwrap();
  g.resume_new_html_publication("first").unwrap();
  assert_eq!(fs::read(&first).unwrap(),original);
  assert_eq!(g.committed_publication("first").unwrap().stage,PublicationStage::Committed);
  for entry in &plan.manifest.entries{
   let html=fs::read_to_string(o.join(&entry.output_name)).unwrap();
   assert!(html.contains("Approved content"));assert!(!html.contains("Unpublished draft"));
  }
  g.create_theme("next",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: Updated presentation\n  accent: '#123456'\n  body_size: 12\n  heading_size: 20\n").unwrap()).unwrap();
  for transaction in ["second","competing"]{
   let next=g.prepare_selected_publication(transaction,"staff","next",&selection,None).unwrap();
   for entry in &next.manifest.entries{g.stage_approved_html(transaction,&entry.output_name,"next").unwrap();}
   g.seal_publication_stage(transaction).unwrap();g.archive_sealed_stage(transaction).unwrap();
  }
  g.reserve_publication_replacement("first","second",None).unwrap();
  assert!(g.reserve_publication_replacement("first","competing",None).is_err());
  g.execute_publication_replacement("second",None).unwrap();
  assert_eq!(g.current_publications().unwrap(),vec!["second".to_string()]);
  fs::remove_file(&first).unwrap();
  assert!(g.restore_missing_committed_artifact("first",&states[0].output_name,None).is_err());
  assert!(!first.exists());
  g.restore_missing_committed_artifact("second",&states[0].output_name,None).unwrap();
  assert!(fs::read_to_string(&first).unwrap().contains("Updated presentation"));
 }
 #[test]
 fn approved_pdf_publication_compiles_and_preserves_staff_on_interrupt(){
  let Some(executable)=crate::render::pinned_typst_executable() else {eprintln!("skipping: pinned Typst 0.13.1 not available");return;};
  let executable=executable.as_path();
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();
  let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  g.create_theme("base",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: Synthetic\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n").unwrap()).unwrap();
  g.create_output_profile(&OutputProfile{schema_version:1,name:"pdf".into(),html:false,pdf:true}).unwrap();
  let path=Path::new("A.md");
  let source="---\nid: A\ntitle: Policy A\ncollection: policies\n---\nApproved **PDF** body.\n";
  let saved=g.create_managed_document(path,source).unwrap();
  g.checkpoint(path,saved.hash,"Initial").unwrap();g.request_review("A",1,"Reviewer").unwrap();
  g.capture_approval_candidate(path,1,saved.hash,"Approver").unwrap();
  g.finalise_approval("A",1,g.approval_candidate_digest("A",1).unwrap(),"Approver").unwrap();
  let selection=vec![PublicationSelection{id:"A".into(),revision:1}];
  let plan=g.prepare_selected_publication("pdf1","pdf","base",&selection,Some(executable)).unwrap();
  assert_eq!(plan.manifest.entries.len(),1);
  let name=plan.manifest.entries[0].output_name.clone();
  assert!(name.ends_with(".pdf"));
  let bytes=g.compile_approved_pdf("A",1,"base",executable).unwrap();
  assert_eq!(Sha256::digest(&bytes).as_slice(),plan.manifest.entries[0].output_hash.as_slice());
  g.stage_approved_pdf("pdf1",&name,"base",executable).unwrap();
  g.seal_publication_stage("pdf1").unwrap();
  g.archive_sealed_stage("pdf1").unwrap();
  g.mark_publication_ready_with_renderer("pdf1",Some(executable)).unwrap();
  assert_eq!(fs::read_dir(&o).unwrap().count(),0);
  assert!(g.commit_new_publication_with_hook("pdf1",Some(executable),|n|if n==1{Err(io::Error::other("Injected interruption"))}else{Ok(())}).is_err());
  let states=g.inspect_staff_publication("pdf1").unwrap();
  assert_eq!(states[0].state,StaffArtifactState::Matching);
  g.resume_new_publication("pdf1",Some(executable)).unwrap();
  assert_eq!(g.committed_publication("pdf1").unwrap().stage,PublicationStage::Committed);
  let pdf=fs::read(o.join(&name)).unwrap();
  assert!(pdf.starts_with(b"%PDF-"));
  assert_eq!(pdf,bytes);
  assert_eq!(g.read_document(path).unwrap().text,source);
 }
}

impl crate::locking::WriterGuard{
 fn require_current_publication(&self,id:&str)->io::Result<()>{
  if !self.current_publications()?.iter().any(|current|current==id){return Err(io::Error::other("Publication is not current"));}
  Ok(())
 }
 fn reject_pending_replacement(&self,previous:&str,except:Option<&str>)->io::Result<()>{
  use std::fs;
  let root=self.source.join("publications");
  for (i,item) in fs::read_dir(&root)?.enumerate(){
   if i>=20000{return Err(io::Error::other("Publication enumeration limit"));}
   let item=item?;let name=item.file_name();
   let Some(id)=name.to_str().and_then(|n|n.strip_suffix(".replacement.json").or_else(||n.strip_suffix(".lifecycle.json"))) else{continue};
   if except==Some(id){continue;}
   let prior=if name.to_str().unwrap_or("").ends_with(".lifecycle.json"){self.lifecycle_record(id)?.previous}else{self.replacement_reservation(id)?.previous};
   if prior!=previous{continue;}
   let mut closed=false;
   for suffix in ["committed","aborted"]{
    match fs::symlink_metadata(root.join(format!("{id}.{suffix}.json"))){
     Ok(m) if m.is_file()&&!m.file_type().is_symlink()=>{closed=true;},
     Ok(_)=>return Err(io::Error::other("Invalid replacement closure marker")),
     Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
    }
   }
   if !closed{return Err(io::Error::other("Another replacement is pending"));}
  }
  Ok(())
 }
}

impl crate::locking::WriterGuard{
 /// Restore the previous generation of an uncommitted replacement.
 /// Requires exclusive staff-folder access, like forward replacement.
 pub fn rollback_publication_replacement(&self,next:&str,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};use sha2::{Digest,Sha256};
  let record=self.replacement_reservation(next)?;
  self.require_current_publication(&record.previous)?;
  self.reject_pending_replacement(&record.previous,Some(next))?;
  let root=self.source.join("publications");
  for suffix in ["aborted","committed","committing"]{
   match fs::symlink_metadata(root.join(format!("{next}.{suffix}.json"))){Ok(_)=>return Err(io::Error::other("Replacement closed or incompatible")),Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)}
  }
  self.verify_provenance_with_renderer(&record.previous,renderer)?;
  self.verify_stage_archive(&record.previous)?;
  let states=self.inspect_publication_replacement(next)?;
  if states.iter().any(|s|matches!(s.state,ReplacementArtifactState::Conflicting|ReplacementArtifactState::Missing)){return Err(io::Error::other("Missing or conflicting staff artifact; manual recovery required"));}
  let read=|path:&std::path::Path,expected:[u8;32]|->io::Result<Vec<u8>>{
   let m=fs::symlink_metadata(path)?;
   if !m.is_file()||m.file_type().is_symlink()||m.len()>64*1024*1024{return Err(io::Error::other("Invalid rollback artifact"));}
   let mut bytes=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
   let hash:[u8;32]=Sha256::digest(&bytes).into();
   if bytes.len()>64*1024*1024||hash!=expected{return Err(io::Error::other("Rollback artifact changed"));}Ok(bytes)
  };
  for state in states{
   if state.state!=ReplacementArtifactState::Next{continue;}
   let old=record.previous_manifest.entries.iter().find(|e|e.output_name==state.output_name).ok_or_else(||io::Error::other("Missing previous entry"))?;
   let new=record.next_manifest.entries.iter().find(|e|e.output_name==state.output_name&&e.id==old.id).ok_or_else(||io::Error::other("Missing next entry"))?;
   let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
   if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
   let data=read(&root.join("archives").join(&record.previous).join(&old.output_name),old.output_hash)?;
   let destination=roots.output.join(&old.output_name);
   let mut staged=tempfile::NamedTempFile::new_in(&roots.output)?;staged.write_all(&data)?;staged.as_file().sync_all()?;
   read(&destination,new.output_hash)?;
   staged.persist(destination).map_err(|e|e.error)?;
   self.record_replacement_event(next,&old.output_name,"rollback",old.output_hash)?;
  }
  if self.inspect_staff_publication(&record.previous)?.iter().any(|s|s.state!=StaffArtifactState::Matching){return Err(io::Error::other("Rollback verification failed"));}
  self.abort_publication(next)
 }
}

#[derive(Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub struct ReplacementEvent{pub transaction:String,pub output_name:String,pub action:String,pub output_hash:[u8;32]}
impl crate::locking::WriterGuard{
 fn record_replacement_event(&self,id:&str,name:&str,action:&str,hash:[u8;32])->io::Result<()>{
  use std::io::Write;
  let r=self.replacement_reservation(id)?;
  if !safe_name(name)||!matches!(action,"forward"|"rollback"|"restore-previous"|"restore-next"){return Err(io::Error::other("Invalid replacement event"));}
  let manifest=if matches!(action,"rollback"|"restore-previous"){&r.previous_manifest}else{&r.next_manifest};
  if !manifest.entries.iter().any(|e|e.output_name==name&&e.output_hash==hash){return Err(io::Error::other("Replacement event mismatch"));}
  let event=ReplacementEvent{transaction:id.into(),output_name:name.into(),action:action.into(),output_hash:hash};
  let root=self.source.join("publications");
  let mut staged=tempfile::NamedTempFile::new_in(&root)?;
  staged.write_all(&serde_json::to_vec(&event).map_err(io::Error::other)?)?;staged.as_file().sync_all()?;
  // Random suffix permits repeated forward/rollback attempts without rewriting history.
  let suffix=staged.path().file_name().and_then(|n|n.to_str()).ok_or_else(||io::Error::other("Invalid event filename"))?.to_owned();
  staged.persist_noclobber(root.join(format!("{id}.replacement-event-{suffix}.json"))).map_err(|e|e.error)?;Ok(())
 }
 pub fn replacement_events(&self,id:&str)->io::Result<Vec<ReplacementEvent>>{
  use std::{fs,io::Read};
  let r=self.replacement_reservation(id)?;let mut events=Vec::new();
  let prefix=format!("{id}.replacement-event-");
  for (i,item) in fs::read_dir(self.source.join("publications"))?.enumerate(){
   if i>=20000{return Err(io::Error::other("Publication enumeration limit"));}
   let item=item?;let name=item.file_name();let Some(name)=name.to_str()else{continue;};
   if !name.starts_with(&prefix)||!name.ends_with(".json"){continue;}
   let meta=fs::symlink_metadata(item.path())?;
   if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>4096{return Err(io::Error::other("Invalid replacement event file"));}
   let mut bytes=Vec::new();fs::File::open(item.path())?.take(4097).read_to_end(&mut bytes)?;
   let e:ReplacementEvent=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
   let manifest=match e.action.as_str(){"rollback"|"restore-previous"=>&r.previous_manifest,"forward"|"restore-next"=>&r.next_manifest,_=>return Err(io::Error::other("Invalid replacement event action"))};
   if e.transaction!=id||!manifest.entries.iter().any(|x|x.output_name==e.output_name&&x.output_hash==e.output_hash){return Err(io::Error::other("Replacement event integrity mismatch"));}
   events.push(e);
  }
  Ok(events)
 }
 /// Restore one missing artifact to an explicitly selected verified generation.
 /// No existing staff file is overwritten; the reservation stays open.
 pub fn restore_missing_replacement_artifact(&self,id:&str,name:&str,previous:bool,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};use sha2::{Digest,Sha256};
  let r=self.replacement_reservation(id)?;
  self.require_current_publication(&r.previous)?;
  self.reject_pending_replacement(&r.previous,Some(id))?;
  let root=self.source.join("publications");
  for suffix in ["aborted","committed","committing"]{match fs::symlink_metadata(root.join(format!("{id}.{suffix}.json"))){Ok(_)=>return Err(io::Error::other("Replacement closed")),Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)}}
  let states=self.inspect_publication_replacement(id)?;
  if states.iter().any(|s|s.state==ReplacementArtifactState::Conflicting)||!states.iter().any(|s|s.output_name==name&&s.state==ReplacementArtifactState::Missing){return Err(io::Error::other("Missing artifact required and conflicts must be resolved"));}
  let (generation,manifest,action)=if previous{(&r.previous,&r.previous_manifest,"restore-previous")}else{(&r.next,&r.next_manifest,"restore-next")};
  self.verify_provenance_with_renderer(generation,renderer)?;self.verify_stage_archive(generation)?;
  let entry=manifest.entries.iter().find(|e|e.output_name==name).ok_or_else(||io::Error::other("Unknown artifact"))?;
  let path=root.join("archives").join(generation).join(name);let meta=fs::symlink_metadata(&path)?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>64*1024*1024{return Err(io::Error::other("Invalid archive artifact"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
  let hash:[u8;32]=Sha256::digest(&bytes).into();
  if bytes.len()>64*1024*1024||hash!=entry.output_hash{return Err(io::Error::other("Archive hash mismatch"));}
  let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
  if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
  let mut staged=tempfile::NamedTempFile::new_in(&roots.output)?;staged.write_all(&bytes)?;staged.as_file().sync_all()?;
  staged.persist_noclobber(roots.output.join(name)).map_err(|e|e.error)?;
  self.record_replacement_event(id,name,action,hash)
 }
}

#[derive(Debug,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum ManifestChangeKind{Added,Removed,Unchanged,Changed,IdentityConflict,Downgrade}
#[derive(Debug,Serialize)]
pub struct ManifestChange{pub output_name:String,pub kind:ManifestChangeKind,pub previous_hash:Option<[u8;32]>,pub next_hash:Option<[u8;32]>}
pub fn compare_publication_manifests(old:&PublicationManifest,new:&PublicationManifest)->io::Result<Vec<ManifestChange>>{
 old.validate()?;new.validate()?;
 if old.profile!=new.profile{return Err(io::Error::other("Publication profiles differ"));}
 compare_lifecycle_entries(old,new)
}
fn compare_lifecycle_entries(old:&PublicationManifest,new:&PublicationManifest)->io::Result<Vec<ManifestChange>>{
 old.validate()?;new.validate()?;
 let mut changes=Vec::new();
 for prior in &old.entries{
  let next=new.entries.iter().find(|e|e.output_name.eq_ignore_ascii_case(&prior.output_name));
  let kind=match next{
   None=>ManifestChangeKind::Removed,
   Some(e) if e.id!=prior.id||e.output_name!=prior.output_name=>ManifestChangeKind::IdentityConflict,
   Some(e) if e.revision<prior.revision=>ManifestChangeKind::Downgrade,
   Some(e) if e==prior=>ManifestChangeKind::Unchanged,
   Some(_)=>ManifestChangeKind::Changed
  };
  changes.push(ManifestChange{output_name:prior.output_name.clone(),kind,previous_hash:Some(prior.output_hash),next_hash:next.map(|e|e.output_hash)});
 }
 for e in &new.entries{if !old.entries.iter().any(|p|p.output_name.eq_ignore_ascii_case(&e.output_name)){changes.push(ManifestChange{output_name:e.output_name.clone(),kind:ManifestChangeKind::Added,previous_hash:None,next_hash:Some(e.output_hash)});}}
 changes.sort_by(|a,b|a.output_name.cmp(&b.output_name));Ok(changes)
}
impl crate::locking::WriterGuard{
 pub fn publication_manifest_changes(&self,previous:&str,next:&str)->io::Result<Vec<ManifestChange>>{
  self.require_current_publication(previous)?;
  if previous==next{return Err(io::Error::other("Distinct transactions required"));}
  let old=self.committed_publication(previous)?.manifest;let new=self.prepared_publication(next)?.manifest;
  if old.profile!=new.profile{self.validate_profile_migration(&old,&new)?;}
  compare_lifecycle_entries(&old,&new)
 }
}
#[cfg(test)]mod manifest_change_tests{
 use super::*;
 fn manifest(names:&[(&str,&str,u64)])->PublicationManifest{PublicationManifest{schema_version:1,profile:"staff".into(),entries:names.iter().map(|(name,id,revision)|PublicationEntry{id:(*id).into(),revision:*revision,source_hash:[1;32],output_name:(*name).into(),output_hash:[2;32]}).collect()}}
 #[test]fn classifies_additions_removals_and_conflicts(){
  let a=manifest(&[("a.html","A",1),("b.html","B",2),("c.html","C",1)]);
  let b=manifest(&[("a.html","A",1),("b.html","B",1),("C.html","C",1),("d.html","D",1)]);
  let c=compare_publication_manifests(&a,&b).unwrap();
  assert_eq!(c[0].kind,ManifestChangeKind::Unchanged);assert_eq!(c[1].kind,ManifestChangeKind::Downgrade);assert_eq!(c[2].kind,ManifestChangeKind::IdentityConflict);assert_eq!(c[3].kind,ManifestChangeKind::Added);
  assert_eq!(compare_publication_manifests(&a,&manifest(&[])).unwrap()[0].kind,ManifestChangeKind::Removed);
 }
}

impl crate::locking::WriterGuard{
 /// Read-only lifecycle preflight; no staff mutation or removal authorisation.
 pub fn preflight_publication_lifecycle(&self,previous:&str,next:&str,renderer:Option<&std::path::Path>)->io::Result<Vec<ManifestChange>>{
  use std::fs;
  let changes=self.publication_manifest_changes(previous,next)?;
  self.reject_lifecycle_overlap(previous,&self.prepared_publication(next)?.manifest)?;
  self.reject_pending_replacement(previous,Some(next))?;
  if changes.iter().any(|c|matches!(c.kind,ManifestChangeKind::IdentityConflict|ManifestChangeKind::Downgrade)){return Err(io::Error::other("Invalid lifecycle change"));}
  self.verify_provenance_with_renderer(next,renderer)?;
  self.verify_stage_archive(next)?;self.verify_stage_archive(previous)?;
  if self.inspect_staff_publication(previous)?.iter().any(|s|s.state!=StaffArtifactState::Matching){return Err(io::Error::other("Previous staff generation changed"));}
  let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
  if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
  for c in &changes{
   if c.kind==ManifestChangeKind::Added{
    match fs::symlink_metadata(roots.output.join(&c.output_name)){
     Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e),Ok(_)=>return Err(io::Error::other("Added destination exists"))
    }
   }
  }
  Ok(changes)
 }
}

#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct LifecycleReservation{previous:String,next:String,previous_manifest:PublicationManifest,next_manifest:PublicationManifest,allow_removal:bool}
impl crate::locking::WriterGuard{
 fn lifecycle_record(&self,id:&str)->io::Result<LifecycleReservation>{
  use std::{fs,io::Read};
  let prepared=self.prepared_publication(id)?;
  let path=self.source.join("publications").join(format!("{id}.lifecycle.json"));
  let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>32*1024*1024{return Err(io::Error::other("Invalid lifecycle reservation"));}
  let mut b=Vec::new();fs::File::open(path)?.take(32*1024*1024+1).read_to_end(&mut b)?;
  let r:LifecycleReservation=serde_json::from_slice(&b).map_err(io::Error::other)?;
  if r.next!=id||r.previous==id||r.next_manifest!=prepared.manifest||r.previous_manifest!=self.committed_publication(&r.previous)?.manifest{return Err(io::Error::other("Lifecycle reservation mismatch"));}
  Ok(r)
 }
 pub fn reserve_lifecycle(&self,previous:&str,id:&str,allow_removal:bool,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::Write};
  let changes=self.preflight_publication_lifecycle(previous,id,renderer)?;
  if !allow_removal&&changes.iter().any(|c|c.kind==ManifestChangeKind::Removed){return Err(io::Error::other("Removal requires explicit authorisation"));}
  let root=self.source.join("publications");
  for suffix in ["aborted","committed","committing","replacement","lifecycle"]{match fs::symlink_metadata(root.join(format!("{id}.{suffix}.json"))){Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e),Ok(_)=>return Err(io::Error::other("Transaction already reserved or closed"))}}
  let r=LifecycleReservation{previous:previous.into(),next:id.into(),previous_manifest:self.committed_publication(previous)?.manifest,next_manifest:self.prepared_publication(id)?.manifest,allow_removal};
  let b=serde_json::to_vec(&r).map_err(io::Error::other)?;
  if b.len()>32*1024*1024{return Err(io::Error::other("Lifecycle reservation too large"));}
  let mut t=tempfile::NamedTempFile::new_in(&root)?;t.write_all(&b)?;t.as_file().sync_all()?;
  t.persist_noclobber(root.join(format!("{id}.lifecycle.json"))).map_err(|e|e.error)?;Ok(())
 }
 pub fn inspect_lifecycle(&self,id:&str)->io::Result<Vec<(ManifestChange,String)>>{
  use std::{fs,io::Read};use sha2::{Digest,Sha256};
  let r=self.lifecycle_record(id)?;
  let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
  if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
  let mut out=Vec::new();
  for c in compare_lifecycle_entries(&r.previous_manifest,&r.next_manifest)?{
   let p=roots.output.join(&c.output_name);
   let state=match fs::symlink_metadata(&p){
    Err(e) if e.kind()==io::ErrorKind::NotFound=>"absent",Err(e)=>return Err(e),
    Ok(m) if !m.is_file()||m.file_type().is_symlink()||m.len()>64*1024*1024=>"conflict",
    Ok(_)=>{let mut b=Vec::new();fs::File::open(p)?.take(64*1024*1024+1).read_to_end(&mut b)?;let h:[u8;32]=Sha256::digest(&b).into();
     if b.len()>64*1024*1024{"conflict"}else if c.previous_hash==Some(h)&&c.next_hash==Some(h){"unchanged"}else if c.previous_hash==Some(h){"previous"}else if c.next_hash==Some(h){"next"}else{"conflict"}}
   };out.push((c,state.into()));
  }Ok(out)
 }
 /// Cancel only a reservation whose original staff generation is intact.
 /// Retain the immutable reservation and use the existing abort marker.
 pub fn cancel_lifecycle(&self,id:&str)->io::Result<()>{
  let states=self.inspect_lifecycle(id)?;
  if states.iter().any(|(c,s)|if c.previous_hash.is_none(){s!="absent"}else{s!="previous"&&s!="unchanged"}){return Err(io::Error::other("Lifecycle staff state changed"));}
  self.abort_publication(id)
 }
}

impl crate::locking::WriterGuard{
 /// Apply or restore a reserved lifecycle. Caller must ensure exclusive
 /// external access; file hashes are rechecked immediately before mutation.
 pub fn apply_lifecycle(&self,id:&str,rollback:bool,allow_removal:bool,renderer:Option<&std::path::Path>)->io::Result<()>{
  use std::{fs,io::{Read,Write}};use sha2::{Digest,Sha256};
  let r=self.lifecycle_record(id)?;
  self.require_current_publication(&r.previous)?;
  self.reject_pending_replacement(&r.previous,Some(id))?;
  let root=self.source.join("publications");
  for suffix in ["aborted","committed","committing","replacement"]{match fs::symlink_metadata(root.join(format!("{id}.{suffix}.json"))){Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e),Ok(_)=>return Err(io::Error::other("Lifecycle closed or incompatible"))}}
  let target=if rollback{&r.previous}else{&r.next};
  let other=if rollback{&r.next}else{&r.previous};
  self.verify_provenance_with_renderer(target,renderer)?;
  self.verify_stage_archive(target)?;self.verify_stage_archive(other)?;
  if r.previous_manifest.profile!=r.next_manifest.profile{self.validate_profile_migration(&r.previous_manifest,&r.next_manifest)?;}
  self.reject_lifecycle_overlap(&r.previous,&r.next_manifest)?;
  let states=self.inspect_lifecycle(id)?;
  if states.iter().any(|(c,s)|s=="conflict"||matches!(c.kind,ManifestChangeKind::IdentityConflict|ManifestChangeKind::Downgrade)||(!rollback&&c.kind==ManifestChangeKind::Removed&&(!r.allow_removal||!allow_removal))){return Err(io::Error::other("Lifecycle conflict or removal not authorised"));}
  let read=|path:&std::path::Path,expected:[u8;32]|->io::Result<Vec<u8>>{
   let m=fs::symlink_metadata(path)?;if !m.is_file()||m.file_type().is_symlink()||m.len()>64*1024*1024{return Err(io::Error::other("Invalid lifecycle artifact"));}
   let mut b=Vec::new();fs::File::open(path)?.take(64*1024*1024+1).read_to_end(&mut b)?;
   let h:[u8;32]=Sha256::digest(&b).into();if b.len()>64*1024*1024||h!=expected{return Err(io::Error::other("Lifecycle artifact changed"));}Ok(b)
  };
  // Restore/create desired files before removing obsolete files.
  for (c,state) in &states{
   let (wanted,prior)=if rollback{(c.previous_hash,c.next_hash)}else{(c.next_hash,c.previous_hash)};
   let Some(hash)=wanted else{continue};
   if state=="unchanged"||state==if rollback{"previous"}else{"next"}{continue;}
   let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
   if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
   let data=read(&root.join("archives").join(target).join(&c.output_name),hash)?;
   let dest=roots.output.join(&c.output_name);let mut staged=tempfile::NamedTempFile::new_in(&roots.output)?;
   staged.write_all(&data)?;staged.as_file().sync_all()?;
   if state=="absent"{staged.persist_noclobber(&dest).map_err(|e|e.error)?;}else{read(&dest,prior.ok_or_else(||io::Error::other("Unexpected existing artifact"))?)?;staged.persist(&dest).map_err(|e|e.error)?;}
  }
  for (c,state) in &states{
   let (wanted,prior)=if rollback{(c.previous_hash,c.next_hash)}else{(c.next_hash,c.previous_hash)};
   if wanted.is_some()||state=="absent"{continue;}
   let hash=prior.ok_or_else(||io::Error::other("Missing obsolete hash"))?;
   let roots=crate::WorkspaceRoots::open(&self.source,&self.output)?;
   if roots.source!=self.source||roots.output!=self.output{return Err(io::Error::other("Workspace roots changed"));}
   read(&root.join("archives").join(other).join(&c.output_name),hash)?;
   let dest=roots.output.join(&c.output_name);read(&dest,hash)?;fs::remove_file(dest)?;
  }
  if self.inspect_lifecycle(id)?.iter().any(|(c,s)|{let wanted=if rollback{c.previous_hash}else{c.next_hash};if wanted.is_none(){s!="absent"}else{s!="unchanged"&&s!=if rollback{"previous"}else{"next"}}}){return Err(io::Error::other("Lifecycle verification failed"));}
  if rollback{return self.abort_publication(id);}
  let mut j=self.prepared_publication(id)?;j.advance(PublicationStage::Staged)?;j.advance(PublicationStage::Committed)?;
  let mut staged=tempfile::NamedTempFile::new_in(&root)?;staged.write_all(&serde_json::to_vec(&j).map_err(io::Error::other)?)?;staged.as_file().sync_all()?;
  staged.persist_noclobber(root.join(format!("{id}.committed.json"))).map_err(|e|e.error)?;Ok(())
 }
}

impl crate::locking::WriterGuard{
 pub fn list_output_profiles(&self)->io::Result<Vec<OutputProfile>>{
  let root=self.source.join("publications");let mut out=Vec::new();
  for (i,item) in std::fs::read_dir(root)?.enumerate(){if i>=20000{return Err(io::Error::other("Profile enumeration limit"));}let item=item?;
   if let Some(name)=item.file_name().to_str().and_then(|n|n.strip_prefix("profile-")).and_then(|n|n.strip_suffix(".json")){out.push(self.output_profile(name)?);}
  }out.sort_by(|a,b|a.name.cmp(&b.name));Ok(out)
 }
 /// Create a successor configuration without altering historical profiles.
 pub fn fork_output_profile(&self,expected:&OutputProfile,next:&OutputProfile)->io::Result<()>{
  expected.validate()?;next.validate()?;
  if expected.name.eq_ignore_ascii_case(&next.name){return Err(io::Error::other("Successor requires a distinct profile name"));}
  if serde_json::to_vec(&self.output_profile(&expected.name)?).map_err(io::Error::other)?!=serde_json::to_vec(expected).map_err(io::Error::other)?{return Err(io::Error::other("Original profile changed"));}
  self.create_output_profile(next)
 }
}

impl crate::locking::WriterGuard{
 /// A profile migration changes presentation formats, not approved revisions.
 fn validate_profile_migration(&self,old:&PublicationManifest,new:&PublicationManifest)->io::Result<()>{
  let profile=self.output_profile(&new.profile)?;
  let mut revisions=std::collections::BTreeMap::new();
  for e in &old.entries{
   if let Some(prior)=revisions.insert(e.id.as_str(),(e.revision,e.source_hash)){if prior!=(e.revision,e.source_hash){return Err(io::Error::other("Ambiguous previous approved revision"));}}
  }
  let mut expected=std::collections::BTreeSet::new();
  for id in revisions.keys(){for ext in ["html","pdf"]{if (ext=="html"&&profile.html)||(ext=="pdf"&&profile.pdf){expected.insert(profile.filename(id,ext)?);}}}
  for e in &new.entries{
   if revisions.get(e.id.as_str())!=Some(&(e.revision,e.source_hash))||!expected.remove(&e.output_name){return Err(io::Error::other("Migration changes approved selection or format"));}
  }
  if !expected.is_empty(){return Err(io::Error::other("Incomplete successor profile selection"));}Ok(())
 }
 fn reject_lifecycle_overlap(&self,previous:&str,next:&PublicationManifest)->io::Result<()>{
  for id in self.current_publications()?{
   if id==previous{continue;}
   let other=self.committed_publication(&id)?.manifest;
   if other.profile.eq_ignore_ascii_case(&next.profile)||other.entries.iter().any(|e|next.entries.iter().any(|n|n.output_name.eq_ignore_ascii_case(&e.output_name))){return Err(io::Error::other("Successor profile or staff filename already current"));}
  }Ok(())
 }
 pub fn prepare_profile_migration(&self,previous:&str,next:&str,profile:&str,theme:&str,renderer:Option<&std::path::Path>)->io::Result<PublicationJournal>{
  self.require_current_publication(previous)?;self.reject_pending_replacement(previous,None)?;
  let old=self.committed_publication(previous)?.manifest;
  if old.profile.eq_ignore_ascii_case(profile){return Err(io::Error::other("Select a distinct successor profile"));}
  let successor=self.output_profile(profile)?;
  let mut revisions=std::collections::BTreeMap::new();
  for e in &old.entries{if let Some(prior)=revisions.insert(e.id.clone(),e.revision){if prior!=e.revision{return Err(io::Error::other("Ambiguous approved selection"));}}}
  let selection:Vec<_>=revisions.into_iter().map(|(id,revision)|PublicationSelection{id,revision}).collect();
  for id in self.current_publications()?{if id!=previous&&self.committed_publication(&id)?.manifest.profile.eq_ignore_ascii_case(&successor.name){return Err(io::Error::other("Successor profile already current"));}}
  let journal=self.prepare_selected_publication(next,profile,theme,&selection,renderer)?;
  self.validate_profile_migration(&old,&journal.manifest)?;
  self.reject_lifecycle_overlap(previous,&journal.manifest)?;
  Ok(journal)
 }
}


#[cfg(test)]
mod interrupted_listing_tests {
 use super::*;
 use std::{fs,path::{Path,PathBuf}};
 type Fixture=(tempfile::TempDir,crate::locking::WriterGuard,PathBuf,PathBuf,Vec<PublicationSelection>);
 /// Synthetic workspace with two approved documents and an HTML profile.
 fn fixture()->Fixture{
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Synthetic").unwrap();
  let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  g.create_theme("base",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: Synthetic\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n").unwrap()).unwrap();
  g.create_output_profile(&OutputProfile{schema_version:1,name:"staff".into(),html:true,pdf:false}).unwrap();
  let mut selection=Vec::new();
  for id in ["A","B"]{
   let filename=format!("{id}.md");let path=Path::new(&filename);
   let source=format!("---\nid: {id}\ntitle: Policy {id}\ncollection: policies\n---\nApproved content {id}\n");
   let saved=g.create_managed_document(path,&source).unwrap();
   g.checkpoint(path,saved.hash,"Initial").unwrap();g.request_review(id,1,"Reviewer").unwrap();
   g.capture_approval_candidate(path,1,saved.hash,"Approver").unwrap();
   g.finalise_approval(id,1,g.approval_candidate_digest(id,1).unwrap(),"Approver").unwrap();
   selection.push(PublicationSelection{id:id.into(),revision:1});
  }
  (t,g,s,o,selection)
 }
 fn ready(g:&crate::locking::WriterGuard,id:&str,selection:&[PublicationSelection]){
  let plan=g.prepare_selected_publication(id,"staff","base",selection,None).unwrap();
  for entry in &plan.manifest.entries{g.stage_approved_html(id,&entry.output_name,"base").unwrap();}
  g.seal_publication_stage(id).unwrap();g.archive_sealed_stage(id).unwrap();g.mark_publication_ready(id).unwrap();
 }
 /// Every file under `dir` with its bytes, for before/after comparison.
 fn snapshot(dir:&Path)->Vec<(String,Vec<u8>)>{
  let mut out:Vec<_>=fs::read_dir(dir).unwrap().map(|e|{let e=e.unwrap();let p=e.path();(e.file_name().to_string_lossy().into_owned(),if p.is_file(){fs::read(p).unwrap()}else{Vec::new()})}).collect();
  out.sort();out
 }
 #[test]
 fn clean_workspace_lists_nothing(){
  let (_t,g,s,o,selection)=fixture();
  assert!(g.interrupted_publications().unwrap().is_empty());
  // A closed transaction is not unfinished either.
  ready(&g,"done",&selection);g.commit_new_html_publication("done").unwrap();
  let staff=snapshot(&o);let private=snapshot(&s.join("publications"));
  assert!(g.interrupted_publications().unwrap().is_empty());
  assert_eq!(snapshot(&o),staff);assert_eq!(snapshot(&s.join("publications")),private);
 }
 #[test]
 fn interrupted_commit_is_listed_read_only_and_resume_keeps_written_bytes(){
  let (_t,g,s,o,selection)=fixture();
  ready(&g,"first",&selection);
  assert!(g.commit_new_publication_with_hook("first",None,|n|if n==1{Err(io::Error::other("Injected interruption"))}else{Ok(())}).is_err());
  let staff=snapshot(&o);let private=snapshot(&s.join("publications"));
  assert_eq!(staff.len(),1,"one file written before the interruption");
  let listed=g.interrupted_publications().unwrap();
  assert_eq!(listed.len(),1);
  let item=&listed[0];
  assert_eq!((item.transaction_id.as_str(),item.kind,item.can_resume,item.can_roll_back),("first",InterruptedKind::CommitStarted,true,false));
  assert_eq!(item.profile.as_deref(),Some("staff"));assert_eq!(item.files.len(),2);assert!(item.problem.is_none());
  assert_eq!(snapshot(&o),staff,"listing must not touch staff output");
  assert_eq!(snapshot(&s.join("publications")),private,"listing must not touch private records");
  // Rolling back is refused once the commit started; the transaction stays listed and staff bytes are unchanged.
  assert!(g.abort_publication("first").is_err());
  assert_eq!(g.interrupted_publications().unwrap().len(),1);assert_eq!(snapshot(&o),staff);
  g.resume_new_html_publication("first").unwrap();
  assert!(g.interrupted_publications().unwrap().is_empty());
  let after=snapshot(&o);assert_eq!(after.len(),2);
  assert!(after.iter().any(|f|f==&staff[0]),"file written before the interruption keeps its exact bytes");
 }
 #[test]
 fn prepared_transaction_is_listed_and_abort_leaves_staff_output_untouched(){
  let (_t,g,_s,o,selection)=fixture();
  ready(&g,"pending",&selection);
  let staff=snapshot(&o);assert!(staff.is_empty());
  let listed=g.interrupted_publications().unwrap();
  assert_eq!(listed.len(),1);
  assert_eq!((listed[0].kind,listed[0].can_resume,listed[0].can_roll_back),(InterruptedKind::Prepared,false,true));
  assert_eq!(listed[0].stage,Some(StageInspection::Verified));
  g.abort_publication("pending").unwrap();
  assert!(g.interrupted_publications().unwrap().is_empty());
  assert_eq!(snapshot(&o),staff,"rolling back must not write to or remove from staff output");
 }
 #[test]
 fn unreadable_journal_is_listed_without_actions(){
  let (_t,g,s,_o,_selection)=fixture();
  fs::write(s.join("publications/broken.prepared.json"),b"not json").unwrap();
  let listed=g.interrupted_publications().unwrap();
  assert_eq!(listed.len(),1);
  assert!(listed[0].problem.is_some()&&!listed[0].can_resume&&!listed[0].can_roll_back);
 }
 #[test]
 fn lifecycle_transaction_is_listed_and_resumes_and_rolls_back(){
  let (_t,g,s,o,selection)=fixture();
  ready(&g,"first",&selection);
  g.commit_new_html_publication("first").unwrap();
  let initial_staff=snapshot(&o);
  // Publish updated theme via lifecycle reservation -> listed as Lifecycle.
  g.create_theme("next",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: Updated\n  accent: '#123456'\n  body_size: 12\n  heading_size: 20\n").unwrap()).unwrap();
  for tx in ["lc_rb","lc_fw"]{
   let plan=g.prepare_selected_publication(tx,"staff","next",&selection,None).unwrap();
   for entry in &plan.manifest.entries{g.stage_approved_html(tx,&entry.output_name,"next").unwrap();}
   g.seal_publication_stage(tx).unwrap();g.archive_sealed_stage(tx).unwrap();
  }
  g.reserve_lifecycle("first","lc_rb",false,None).unwrap();
  let listed=g.interrupted_publications().unwrap();
  let lc:Vec<_>=listed.iter().filter(|i|i.transaction_id=="lc_rb").collect();
  assert_eq!(lc.len(),1);
  assert_eq!((lc[0].kind,lc[0].can_resume,lc[0].can_roll_back),(InterruptedKind::Lifecycle,true,true));
  assert!(lc[0].problem.is_none());
  // Simulate partial staff write before rollback: replace one staff file with next archive bytes.
  let first_name=&initial_staff[0].0;
  let next_bytes=fs::read(s.join("publications/archives/lc_rb").join(first_name)).unwrap();
  fs::write(o.join(first_name),&next_bytes).unwrap();
  g.apply_lifecycle("lc_rb",true,false,None).unwrap();
  assert_eq!(snapshot(&o),initial_staff,"rollback restores previous staff bytes");
  assert!(!g.interrupted_publications().unwrap().iter().any(|i|i.transaction_id=="lc_rb"));
  // Now reserve and resume forward on lc_fw.
  g.reserve_lifecycle("first","lc_fw",false,None).unwrap();
  assert_eq!(g.interrupted_publications().unwrap().iter().filter(|i|i.kind==InterruptedKind::Lifecycle).count(),1);
  g.apply_lifecycle("lc_fw",false,false,None).unwrap();
  assert!(g.interrupted_publications().unwrap().is_empty());
  assert_eq!(g.current_publications().unwrap(),vec!["lc_fw".to_string()]);
  assert!(fs::read_to_string(o.join(first_name)).unwrap().contains("Updated"));
 }
 #[test]
 fn replacement_transaction_is_listed_and_resumes_and_rolls_back(){
  let (_t,g,s,o,selection)=fixture();
  ready(&g,"first",&selection);
  g.commit_new_html_publication("first").unwrap();
  let initial_staff=snapshot(&o);
  g.create_theme("next",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: Replaced\n  accent: '#123456'\n  body_size: 12\n  heading_size: 20\n").unwrap()).unwrap();
  for tx in ["rep_rb","rep_fw"]{
   let plan=g.prepare_selected_publication(tx,"staff","next",&selection,None).unwrap();
   for entry in &plan.manifest.entries{g.stage_approved_html(tx,&entry.output_name,"next").unwrap();}
   g.seal_publication_stage(tx).unwrap();g.archive_sealed_stage(tx).unwrap();
  }
  g.reserve_publication_replacement("first","rep_rb",None).unwrap();
  let listed=g.interrupted_publications().unwrap();
  assert_eq!(listed.len(),2);
  let rep=listed.iter().find(|i|i.transaction_id=="rep_rb").unwrap();
  assert_eq!((rep.kind,rep.can_resume,rep.can_roll_back),(InterruptedKind::Replacement,true,true));
  assert!(rep.problem.is_none());
  // Simulate partial replacement of one file, then roll back.
  let first_name=&initial_staff[0].0;
  fs::write(o.join(first_name),fs::read(s.join("publications/archives/rep_rb").join(first_name)).unwrap()).unwrap();
  g.rollback_publication_replacement("rep_rb",None).unwrap();
  assert_eq!(snapshot(&o),initial_staff,"replacement rollback restores previous bytes");
  assert!(!g.interrupted_publications().unwrap().iter().any(|i|i.transaction_id=="rep_rb"));
  // Reserve and execute forward replacement.
  g.reserve_publication_replacement("first","rep_fw",None).unwrap();
  g.execute_publication_replacement("rep_fw",None).unwrap();
  assert!(g.interrupted_publications().unwrap().is_empty());
  assert_eq!(g.current_publications().unwrap(),vec!["rep_fw".to_string()]);
  assert!(fs::read_to_string(o.join(first_name)).unwrap().contains("Replaced"));
 }
 #[test]
 fn corrupt_lifecycle_and_commit_reservations_report_problem_without_actions(){
  let (_t,g,s,_o,selection)=fixture();
  ready(&g,"first",&selection);
  g.commit_new_html_publication("first").unwrap();
  ready(&g,"bad_lc",&selection);
  fs::write(s.join("publications/bad_lc.lifecycle.json"),b"corrupt").unwrap();
  ready(&g,"bad_cm",&selection);
  fs::write(s.join("publications/bad_cm.committing.json"),b"corrupt").unwrap();
  let listed=g.interrupted_publications().unwrap();
  assert_eq!(listed.len(),2);
  for item in listed{
   assert!(!item.can_resume&&!item.can_roll_back&&item.problem.is_some());
  }
 }
}
