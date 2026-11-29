//! Explicit dependency snapshots. Discovery and completeness validation are separate.
use crate::locking::WriterGuard;
use sha2::{Digest,Sha256};
use std::{fs,io::{self,Read},path::{Path,Component}};
#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct PinnedDependency {pub path:String,pub hash:[u8;32],pub bytes:Vec<u8>}
impl WriterGuard {
 pub fn pin_dependencies(&self,paths:&[String])->io::Result<Vec<PinnedDependency>>{
  if paths.len()>128{return Err(io::Error::other("Too many dependencies"));}
  let mut result=Vec::new();let mut total=0usize;let mut seen=std::collections::HashSet::new();
  for relative in paths {
   let mut parts=Path::new(relative).components();
   if !matches!(parts.next(),Some(Component::Normal(n)) if n=="assets"||n=="components"){return Err(io::Error::other("Dependency must be in assets or components"));}
   let mut path=self.source.clone();
   for part in Path::new(relative).components(){
    let Component::Normal(name)=part else{return Err(io::Error::other("Unsafe dependency path"));};
    let name=name.to_str().ok_or_else(||io::Error::other("Invalid path encoding"))?;
    if name.contains(':')||name.contains('\\')||name.ends_with('.')||name.ends_with(' '){return Err(io::Error::other("Ambiguous dependency path"));}
    path.push(name);if fs::symlink_metadata(&path)?.file_type().is_symlink(){return Err(io::Error::other("Symlink dependency"));}
   }
   let canonical=fs::canonicalize(&path)?;
   if !canonical.starts_with(&self.source)||!fs::metadata(&canonical)?.is_file()||!seen.insert(canonical.clone()){return Err(io::Error::other("Invalid or duplicate dependency"));}
   let mut bytes=Vec::new();fs::File::open(canonical)?.take(4*1024*1024+1).read_to_end(&mut bytes)?;
   total+=bytes.len();if bytes.len()>4*1024*1024||total>16*1024*1024{return Err(io::Error::other("Dependency size limit"));}
   result.push(PinnedDependency{path:relative.clone(),hash:Sha256::digest(&bytes).into(),bytes});
  }
  Ok(result)
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn pins_bytes_and_rejects_escape(){
 let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
 let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
 fs::write(s.join("assets/a.txt"),"original").unwrap();let pins=g.pin_dependencies(&["assets/a.txt".into()]).unwrap();
 fs::write(s.join("assets/a.txt"),"changed").unwrap();assert_eq!(pins[0].bytes,b"original");
 assert!(g.pin_dependencies(&["assets/../workspace.yaml".into()]).is_err());
 }
}
