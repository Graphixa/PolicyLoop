//! Portable backup inventory. Verification does not restore or overwrite files.
use serde::{Deserialize,Serialize};
use sha2::{Digest,Sha256};
use std::{io,path::Path,collections::BTreeSet};
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupEntry{pub path:String,pub size:u64,pub hash:[u8;32]}
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupManifest{pub schema_version:u32,pub entries:Vec<BackupEntry>}
fn safe_path(s:&str)->bool{
 !s.is_empty()&&s.len()<=1024&&s.split('/').all(|p|!p.is_empty()&&p!="."&&p!=".."&&!p.ends_with('.')&&!p.ends_with(' ')&&p.chars().all(|c|!c.is_control()&&!":\\<>|\"?*".contains(c)))&&
 (s=="workspace.yaml"||s.split_once('/').is_some_and(|(root,_)|matches!(root,"content"|"collections"|"themes"|"layouts"|"components"|"assets"|"automations"|"history"|"publications")))
}
impl BackupManifest{
 pub fn validate(&self)->io::Result<()>{
  if self.schema_version!=1||self.entries.len()>10000{return Err(io::Error::other("Invalid backup manifest"));}
  let mut seen=BTreeSet::new();let mut total=0u64;
  for e in &self.entries{
   total=total.checked_add(e.size).ok_or_else(||io::Error::other("Backup size overflow"))?;
   if !safe_path(&e.path)||!seen.insert(e.path.to_lowercase())||e.size>64*1024*1024||total>1024*1024*1024{return Err(io::Error::other("Invalid backup entry"));}
  }
  if !self.entries.iter().any(|e|e.path=="workspace.yaml"){return Err(io::Error::other("Missing workspace manifest"));}
  Ok(())
 }
 pub fn verify(&self,root:&Path)->io::Result<()>{
  use std::{fs,io::Read};
  self.validate()?;
  let meta=fs::symlink_metadata(root)?;
  if !meta.is_dir()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid backup root"));}
  let root=fs::canonicalize(root)?;
  for e in &self.entries{
   let mut path=root.clone();
   for part in e.path.split('/'){path.push(part);if fs::symlink_metadata(&path)?.file_type().is_symlink(){return Err(io::Error::other("Symlink in backup"));}}
   if !fs::canonicalize(&path)?.starts_with(&root)||!fs::metadata(&path)?.is_file(){return Err(io::Error::other("Invalid backup file"));}
   let mut file=fs::File::open(path)?.take(e.size+1);let mut hash=Sha256::new();let mut count=0u64;let mut buf=[0u8;65536];
   loop{let n=file.read(&mut buf)?;if n==0{break;}count+=n as u64;hash.update(&buf[..n]);}
   let digest:[u8;32]=hash.finalize().into();
   if count!=e.size||digest!=e.hash{return Err(io::Error::other("Backup integrity mismatch"));}
  }
  Ok(())
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn detects_changed_bytes_and_unsafe_paths(){
  let t=tempfile::tempdir().unwrap();std::fs::write(t.path().join("workspace.yaml"),b"original").unwrap();
  let mut m=BackupManifest{schema_version:1,entries:vec![BackupEntry{path:"workspace.yaml".into(),size:8,hash:Sha256::digest(b"original").into()}]};
  m.verify(t.path()).unwrap();std::fs::write(t.path().join("workspace.yaml"),b"modified").unwrap();assert!(m.verify(t.path()).is_err());
  m.entries[0].path="content/../workspace.yaml".into();assert!(m.validate().is_err());
 }
}

impl crate::locking::WriterGuard{
 /// Export into a new directory outside both workspace roots.
 /// On failure retain partial data for inspection; never overwrite an existing export.
 pub fn export_backup(&self,destination:&Path,staff_root:&Path)->io::Result<BackupManifest>{self.export_backup_internal(destination,staff_root,false)}
 pub fn resume_backup(&self,destination:&Path,staff_root:&Path)->io::Result<BackupManifest>{self.export_backup_internal(destination,staff_root,true)}
 fn export_backup_internal(&self,destination:&Path,staff_root:&Path,resume:bool)->io::Result<BackupManifest>{
  use std::{fs,io::{Read,Write}};
  let parent=fs::canonicalize(destination.parent().ok_or_else(||io::Error::other("Missing export parent"))?)?;
  let name=destination.file_name().ok_or_else(||io::Error::other("Missing export name"))?;
  let target=parent.join(name);let staff=fs::canonicalize(staff_root)?;
  if target.starts_with(&self.source)||target.starts_with(&staff)||self.source.starts_with(&target)||staff.starts_with(&target){return Err(io::Error::other("Backup must be outside workspace roots"));}
  let marker=target.join(".backup-incomplete");
  let expected=serde_json::to_vec(&self.source).map_err(io::Error::other)?;
  if resume{
   let m=fs::symlink_metadata(&target)?;if !m.is_dir()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid export root"));}
   let m=fs::symlink_metadata(&marker)?;if !m.is_file()||m.file_type().is_symlink()||m.len()!=expected.len() as u64||fs::read(&marker)?!=expected{return Err(io::Error::other("Export reservation mismatch"));}
   if fs::symlink_metadata(target.join("backup-manifest.json")).is_ok(){return Err(io::Error::other("Use complete-export reconciliation"));}
  }else{
   fs::create_dir(&target)?;
   let mut binding=fs::OpenOptions::new().write(true).create_new(true).open(&marker)?;
   binding.write_all(&expected)?;binding.sync_all()?;
  }
  let mut manifest=BackupManifest{schema_version:1,entries:Vec::new()};let mut total=0u64;
  fn copy(source:&Path,target:&Path,relative:&str,m:&mut BackupManifest,total:&mut u64,depth:usize,resume:bool)->io::Result<()>{
   if depth>32||!safe_path(relative){return Err(io::Error::other("Invalid backup path"));}
   let from=source.join(relative);let to=target.join(relative);let meta=fs::symlink_metadata(&from)?;
   if meta.file_type().is_symlink(){return Err(io::Error::other("Symlink in source"));}
   if meta.is_dir(){
    ensure_export_dir(&to,resume)?;
    for entry in fs::read_dir(from)?{let entry=entry?;let name=entry.file_name();let name=name.to_str().ok_or_else(||io::Error::other("Invalid filename"))?;copy(source,target,&format!("{relative}/{name}"),m,total,depth+1,resume)?;}
   }else if meta.is_file(){
    if m.entries.len()>=10000{return Err(io::Error::other("Backup count limit"));}
    let mut bytes=Vec::new();fs::File::open(from)?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
    *total+=bytes.len() as u64;if bytes.len()>64*1024*1024||*total>1024*1024*1024{return Err(io::Error::other("Backup size limit"));}
    match fs::symlink_metadata(&to){
     Ok(m) if resume&&m.is_file()&&!m.file_type().is_symlink()&&m.len()==bytes.len() as u64=>{if fs::read(&to)?!=bytes{return Err(io::Error::other("Existing export bytes conflict"));}},
     Ok(_)=>return Err(io::Error::other("Existing export entry conflicts")),
     Err(e) if e.kind()==io::ErrorKind::NotFound=>{let mut file=tempfile::NamedTempFile::new_in(to.parent().ok_or_else(||io::Error::other("Missing parent"))?)?;file.write_all(&bytes)?;file.as_file().sync_all()?;file.persist_noclobber(to).map_err(|e|e.error)?;},
     Err(e)=>return Err(e)
    }
    m.entries.push(BackupEntry{path:relative.into(),size:bytes.len() as u64,hash:Sha256::digest(&bytes).into()});
   }else{return Err(io::Error::other("Unsupported backup entry"));}
   Ok(())
  }
  copy(&self.source,&target,"workspace.yaml",&mut manifest,&mut total,0,resume)?;
  for dir in ["content","collections","themes","layouts","components","assets","automations","history","publications"]{
   let meta=fs::symlink_metadata(self.source.join(dir))?;
   if !meta.is_dir()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid workspace directory"));}
   ensure_export_dir(&target.join(dir),resume)?;
   for entry in fs::read_dir(self.source.join(dir))?{let entry=entry?;let name=entry.file_name();let name=name.to_str().ok_or_else(||io::Error::other("Invalid filename"))?;copy(&self.source,&target,&format!("{dir}/{name}"),&mut manifest,&mut total,1,resume)?;}
  }
  manifest.entries.sort_by(|a,b|a.path.cmp(&b.path));manifest.verify(&target)?;
  let mut file=tempfile::NamedTempFile::new_in(&target)?;
  file.write_all(&serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(target.join("backup-manifest.json")).map_err(|e|e.error)?;
  fs::remove_file(marker)?;
  manifest.verify_complete(&target)?;
  Ok(manifest)
 }
}

impl BackupManifest{
 pub fn load(root:&Path)->io::Result<Self>{
  use std::{fs,io::Read};
  let m=fs::symlink_metadata(root)?;
  if !m.is_dir()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid backup root"));}
  let path=root.join("backup-manifest.json");let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid backup manifest file"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(16*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>16*1024*1024{return Err(io::Error::other("Manifest size limit"));}
  let manifest:Self=serde_json::from_slice(&bytes).map_err(io::Error::other)?;manifest.validate()?;Ok(manifest)
 }
 pub fn verify_complete(&self,root:&Path)->io::Result<()>{
  use std::fs;
  self.verify(root)?;
  let expected:BTreeSet<_>=self.entries.iter().map(|e|e.path.as_str()).collect();
  fn walk(root:&Path,prefix:&str,expected:&BTreeSet<&str>,count:&mut usize,depth:usize)->io::Result<()>{
   if depth>32{return Err(io::Error::other("Backup depth limit"));}
   for entry in fs::read_dir(root.join(prefix))?{
    let entry=entry?;*count+=1;if *count>20000{return Err(io::Error::other("Backup inventory limit"));}
    let name=entry.file_name();let name=name.to_str().ok_or_else(||io::Error::other("Invalid backup filename"))?;
    let relative=if prefix.is_empty(){name.to_owned()}else{format!("{prefix}/{name}")};
    let kind=entry.file_type()?;
    if relative=="backup-manifest.json"&&kind.is_file(){continue;}
    if kind.is_dir(){
     if !safe_path(&format!("{relative}/placeholder")){return Err(io::Error::other("Unexpected backup directory"));}
     walk(root,&relative,expected,count,depth+1)?;
    }else if !kind.is_file()||!expected.contains(relative.as_str()){return Err(io::Error::other("Unexpected backup entry"));}
   }
   Ok(())
  }
  walk(root,"",&expected,&mut 0,0)
 }
}
#[cfg(test)]
mod complete_tests{
 use super::*;
 #[test]fn rejects_unlisted_files(){
  let t=tempfile::tempdir().unwrap();std::fs::write(t.path().join("workspace.yaml"),b"test").unwrap();
  let m=BackupManifest{schema_version:1,entries:vec![BackupEntry{path:"workspace.yaml".into(),size:4,hash:Sha256::digest(b"test").into()}]};
  m.verify_complete(t.path()).unwrap();std::fs::write(t.path().join("unexpected"),b"x").unwrap();assert!(m.verify_complete(t.path()).is_err());
 }
}

/// Restore only to a new private root. Leave an initialisation marker on failure.
pub fn restore_backup(backup:&Path,destination:&Path,staff:&Path)->io::Result<crate::workspace::Workspace>{
 use std::{fs,io::{Read,Write}};
 let manifest=BackupManifest::load(backup)?;manifest.verify_complete(backup)?;
 let backup=fs::canonicalize(backup)?;let staff=fs::canonicalize(staff)?;
 let parent=fs::canonicalize(destination.parent().ok_or_else(||io::Error::other("Missing restore parent"))?)?;
 let target=parent.join(destination.file_name().ok_or_else(||io::Error::other("Missing restore name"))?);
 if target.starts_with(&backup)||backup.starts_with(&target)||target.starts_with(&staff)||staff.starts_with(&target){return Err(io::Error::other("Restore roots overlap"));}
 fs::create_dir(&target)?;
 let marker=target.join(".policyloop-initialising");fs::OpenOptions::new().write(true).create_new(true).open(&marker)?.sync_all()?;
 for dir in ["content","collections","themes","layouts","components","assets","automations","history","publications",".policyloop","publications/manifests","publications/archives",".policyloop/journal"]{fs::create_dir_all(target.join(dir))?;}
 for entry in &manifest.entries{
  let mut source=backup.clone();
  for part in entry.path.split('/'){source.push(part);if fs::symlink_metadata(&source)?.file_type().is_symlink(){return Err(io::Error::other("Symlink in backup"));}}
  let mut bytes=Vec::new();fs::File::open(source)?.take(entry.size+1).read_to_end(&mut bytes)?;
  let hash:[u8;32]=Sha256::digest(&bytes).into();
  if bytes.len() as u64!=entry.size||hash!=entry.hash{return Err(io::Error::other("Backup changed during restore"));}
  let path=target.join(&entry.path);fs::create_dir_all(path.parent().ok_or_else(||io::Error::other("Missing parent"))?)?;
  let mut file=fs::OpenOptions::new().write(true).create_new(true).open(path)?;file.write_all(&bytes)?;file.sync_all()?;
 }
 manifest.verify(&target)?;
 let yaml=fs::read_to_string(target.join("workspace.yaml"))?;crate::workspace::WorkspaceManifest::parse(&yaml)?;
 fs::remove_file(marker)?;
 crate::workspace::Workspace::open(&target,&staff)
}
#[cfg(test)]
mod restore_tests{
 use super::*;
 #[test]fn restores_to_new_root_without_touching_staff(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");let b=t.path().join("backup");let d=t.path().join("restored");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  std::fs::write(s.join("content/example.md"),b"Example").unwrap();
  g.export_backup(&b,&o).unwrap();restore_backup(&b,&d,&o).unwrap();
  assert_eq!(std::fs::read(d.join("content/example.md")).unwrap(),b"Example");
  assert!(restore_backup(&b,&d,&o).is_err());assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
}

#[derive(Debug,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
pub enum BackupInspection{Incomplete,Verified,Invalid}
/// Inspect without changing or deleting a partial export.
pub fn inspect_backup(root:&Path)->io::Result<BackupInspection>{
 use std::fs;
 let m=fs::symlink_metadata(root)?;
 if !m.is_dir()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid backup root"));}
 match fs::symlink_metadata(root.join(".backup-incomplete")){
  Ok(m) if m.is_file()&&!m.file_type().is_symlink()=>return Ok(BackupInspection::Incomplete),
  Ok(_)=>return Ok(BackupInspection::Invalid),
  Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e)
 }
 Ok(match BackupManifest::load(root).and_then(|m|m.verify_complete(root)){Ok(())=>BackupInspection::Verified,Err(_)=>BackupInspection::Invalid})
}

 /// Finish only an already complete interrupted export. Never copy or delete
 /// payload files, and restore the incomplete marker if verification fails.
 pub fn reconcile_backup(root:&Path)->io::Result<()>{
  use std::fs;
  if inspect_backup(root)?!=BackupInspection::Incomplete{return Err(io::Error::other("Backup is not marked incomplete"));}
  let manifest=BackupManifest::load(root)?;manifest.verify(root)?;
  let marker=root.join(".backup-incomplete");
  fs::remove_file(&marker)?;
  if let Err(e)=manifest.verify_complete(root){fs::OpenOptions::new().write(true).create_new(true).open(marker)?.sync_all()?;return Err(e);}
  Ok(())
 }

 /// Inspect a failed restore against the original verified backup, without
 /// treating matching bytes as proof of ownership or deleting anything.
 pub fn inspect_restore(backup:&Path,target:&Path)->io::Result<Vec<(String,String)>>{
  use std::{fs,io::Read};
  let manifest=BackupManifest::load(backup)?;manifest.verify_complete(backup)?;
  let m=fs::symlink_metadata(target)?;if !m.is_dir()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid restore target"));}
  let root=fs::canonicalize(target)?;
  let marker=fs::symlink_metadata(root.join(".policyloop-initialising"))?;
  if !marker.is_file()||marker.file_type().is_symlink(){return Err(io::Error::other("Invalid restore marker"));}
  let mut out=Vec::new();
  for e in &manifest.entries{
   let mut path=root.clone();let mut state="matching";
   for part in e.path.split('/'){
    path.push(part);
    match fs::symlink_metadata(&path){
     Ok(m) if m.file_type().is_symlink()=>{state="conflict";break;},
     Ok(_)=>(),Err(err) if err.kind()==io::ErrorKind::NotFound=>{state="absent";break;},Err(err)=>return Err(err)
    }
   }
   if state=="matching"{
    let m=fs::symlink_metadata(&path)?;
    if !m.is_file()||m.len()!=e.size{state="conflict";}else{
     let mut b=Vec::new();fs::File::open(path)?.take(e.size+1).read_to_end(&mut b)?;
     let hash:[u8;32]=Sha256::digest(&b).into();if b.len() as u64!=e.size||hash!=e.hash{state="conflict";}
    }
   }out.push((e.path.clone(),state.into()));
  }Ok(out)
 }

fn ensure_export_dir(path:&Path,resume:bool)->io::Result<()>{
 match std::fs::create_dir(path){
  Ok(())=>Ok(()),
  Err(e) if resume&&e.kind()==io::ErrorKind::AlreadyExists=>{let m=std::fs::symlink_metadata(path)?;if m.is_dir()&&!m.file_type().is_symlink(){Ok(())}else{Err(io::Error::other("Conflicting export directory"))}},
  Err(e)=>Err(e)
 }
}
