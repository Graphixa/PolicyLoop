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
 pub fn export_backup(&self,destination:&Path,staff_root:&Path)->io::Result<BackupManifest>{
  use std::{fs,io::{Read,Write}};
  let parent=fs::canonicalize(destination.parent().ok_or_else(||io::Error::other("Missing export parent"))?)?;
  let name=destination.file_name().ok_or_else(||io::Error::other("Missing export name"))?;
  let target=parent.join(name);let staff=fs::canonicalize(staff_root)?;
  if target.starts_with(&self.source)||target.starts_with(&staff)||self.source.starts_with(&target)||staff.starts_with(&target){return Err(io::Error::other("Backup must be outside workspace roots"));}
  fs::create_dir(&target)?;
  let mut manifest=BackupManifest{schema_version:1,entries:Vec::new()};let mut total=0u64;
  fn copy(source:&Path,target:&Path,relative:&str,m:&mut BackupManifest,total:&mut u64,depth:usize)->io::Result<()>{
   if depth>32||!safe_path(relative){return Err(io::Error::other("Invalid backup path"));}
   let from=source.join(relative);let to=target.join(relative);let meta=fs::symlink_metadata(&from)?;
   if meta.file_type().is_symlink(){return Err(io::Error::other("Symlink in source"));}
   if meta.is_dir(){
    fs::create_dir(&to)?;
    for entry in fs::read_dir(from)?{let entry=entry?;let name=entry.file_name();let name=name.to_str().ok_or_else(||io::Error::other("Invalid filename"))?;copy(source,target,&format!("{relative}/{name}"),m,total,depth+1)?;}
   }else if meta.is_file(){
    if m.entries.len()>=10000{return Err(io::Error::other("Backup count limit"));}
    let mut bytes=Vec::new();fs::File::open(from)?.take(64*1024*1024+1).read_to_end(&mut bytes)?;
    *total+=bytes.len() as u64;if bytes.len()>64*1024*1024||*total>1024*1024*1024{return Err(io::Error::other("Backup size limit"));}
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(to)?;file.write_all(&bytes)?;file.sync_all()?;
    m.entries.push(BackupEntry{path:relative.into(),size:bytes.len() as u64,hash:Sha256::digest(&bytes).into()});
   }else{return Err(io::Error::other("Unsupported backup entry"));}
   Ok(())
  }
  copy(&self.source,&target,"workspace.yaml",&mut manifest,&mut total,0)?;
  for dir in ["content","collections","themes","layouts","components","assets","automations","history","publications"]{
   let meta=fs::symlink_metadata(self.source.join(dir))?;
   if !meta.is_dir()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid workspace directory"));}
   fs::create_dir(target.join(dir))?;
   for entry in fs::read_dir(self.source.join(dir))?{let entry=entry?;let name=entry.file_name();let name=name.to_str().ok_or_else(||io::Error::other("Invalid filename"))?;copy(&self.source,&target,&format!("{dir}/{name}"),&mut manifest,&mut total,1)?;}
  }
  manifest.entries.sort_by(|a,b|a.path.cmp(&b.path));manifest.verify(&target)?;
  let mut file=fs::OpenOptions::new().write(true).create_new(true).open(target.join("backup-manifest.json"))?;
  file.write_all(&serde_json::to_vec_pretty(&manifest).map_err(io::Error::other)?)?;file.sync_all()?;
  Ok(manifest)
 }
}
