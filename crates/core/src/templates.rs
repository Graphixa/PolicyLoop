//! Built-in draft skeletons; no approval metadata is generated.
use std::io;
#[derive(Debug,Clone,Copy)]
pub enum Template{Policy,Procedure,Guideline}
impl Template{
 pub fn key(self)->&'static str{match self{Self::Policy=>"policy",Self::Procedure=>"procedure",Self::Guideline=>"guideline"}}
 pub fn draft(self,id:&str,title:&str,collection:&str)->io::Result<String>{
  for s in [id,title,collection]{if s.trim().is_empty()||s.len()>240||s.chars().any(char::is_control){return Err(io::Error::other("Invalid draft metadata"));}}
  let mut metadata=std::collections::BTreeMap::new();
  metadata.insert("id",id);metadata.insert("title",title);metadata.insert("collection",collection);metadata.insert("template",self.key());
  let yaml=serde_yaml::to_string(&metadata).map_err(io::Error::other)?;
  let body=match self{
   Self::Policy=>"## Purpose\n\n## Scope\n\n## Policy statement\n\n## Responsibilities\n\n## Review\n",
   Self::Procedure=>"## Purpose\n\n## Scope\n\n## Responsibilities\n\n## Procedure\n\n## Records\n",
   Self::Guideline=>"## Purpose\n\n## Scope\n\n## Recommendations\n\n## Considerations\n\n## References\n",
  };
  Ok(format!("---\n{yaml}---\n\n{body}"))
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn generates_draft_metadata_safely(){
  for template in [Template::Policy,Template::Procedure,Template::Guideline]{
   let draft=template.draft("P001","Title: example","policies").unwrap();
   assert_eq!(crate::library::metadata_field(&draft,"title").as_deref(),Some("Title: example"));
   assert_eq!(crate::library::metadata_field(&draft,"template").as_deref(),Some(template.key()));
   assert!(crate::library::metadata_field(&draft,"approval").is_none());
  }
  assert!(Template::Policy.draft("A\n---","Title","policies").is_err());
 }
}

impl Template{
 pub fn from_key(key:&str)->io::Result<Self>{
  match key{"policy"=>Ok(Self::Policy),"procedure"=>Ok(Self::Procedure),"guideline"=>Ok(Self::Guideline),_=>Err(io::Error::other("Unknown template"))}
 }
}
impl crate::locking::WriterGuard{
 /// Create a draft using an explicitly selected template and existing collection validation.
 pub fn create_template_draft(&self,path:&std::path::Path,template:Template,id:&str,title:&str,collection:&str,fields:&std::collections::BTreeMap<String,String>)->io::Result<crate::documents::DocumentSnapshot>{
  let draft=template.draft(id,title,collection)?;
  let rest=draft.strip_prefix("---\n").ok_or_else(||io::Error::other("Missing frontmatter"))?;
  let (yaml,body)=rest.split_once("\n---\n").ok_or_else(||io::Error::other("Missing frontmatter end"))?;
  let mut metadata:std::collections::BTreeMap<String,String>=serde_yaml::from_str(yaml).map_err(io::Error::other)?;
  if fields.len()>128{return Err(io::Error::other("Metadata count limit"));}
  for (key,value) in fields{
   if key.is_empty()||key.len()>80||!key.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')||metadata.contains_key(key)||matches!(key.as_str(),"approval"|"status"|"approved_by"|"approved_at"|"revision")||value.len()>4096||value.chars().any(char::is_control){return Err(io::Error::other("Invalid template metadata"));}
   metadata.insert(key.clone(),value.clone());
  }
  let yaml=serde_yaml::to_string(&metadata).map_err(io::Error::other)?;
  self.create_managed_document(path,&format!("---\n{yaml}---\n{body}"))
 }
}

impl crate::locking::WriterGuard{
 /// Store a collection default separately to preserve existing collection schemas.
 pub fn set_initial_template_default(&self,collection:&str,template:Template)->io::Result<()>{
  use std::{fs,io::Write};
  if !self.list_collections()?.iter().any(|c|c.id==collection){return Err(io::Error::other("Unknown collection"));}
  if collection.is_empty()||collection.len()>80||!collection.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_'){return Err(io::Error::other("Invalid collection ID"));}
  let dir=self.source.join("collections");let meta=fs::symlink_metadata(&dir)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid collection directory"));}
  let mut file=tempfile::NamedTempFile::new_in(&dir)?;
  file.write_all(template.key().as_bytes())?;file.as_file().sync_all()?;
  file.persist_noclobber(dir.join(format!("{collection}.template"))).map_err(|e|e.error)?;Ok(())
 }
 pub fn template_default(&self,collection:&str)->io::Result<Option<Template>>{
  use std::{fs,io::Read};
  if collection.is_empty()||collection.len()>80||!collection.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'||b==b'_'){return Err(io::Error::other("Invalid collection ID"));}
  if !self.list_collections()?.iter().any(|c|c.id==collection){return Err(io::Error::other("Unknown collection"));}
  let dir=self.source.join("collections");let path=dir.join(format!("{collection}.template"));
  let meta=match fs::symlink_metadata(&path){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e)};
  if !meta.is_file()||meta.file_type().is_symlink()||!fs::canonicalize(&path)?.starts_with(&dir){return Err(io::Error::other("Invalid template default file"));}
  let mut key=String::new();fs::File::open(path)?.take(81).read_to_string(&mut key)?;
  Template::from_key(&key).map(Some)
 }
}
#[cfg(test)]
mod default_tests{
 use super::*;
 #[test]fn collection_default_is_optional_and_no_clobber(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  assert!(g.template_default("policies").unwrap().is_none());
  g.set_initial_template_default("policies",Template::Policy).unwrap();
  assert_eq!(g.template_default("policies").unwrap().unwrap().key(),"policy");
  assert!(g.set_initial_template_default("policies",Template::Procedure).is_err());
  assert!(g.template_default("../escape").is_err());
 }
}

impl crate::locking::WriterGuard{
 pub fn create_default_template_draft(&self,path:&std::path::Path,id:&str,title:&str,collection:&str,fields:&std::collections::BTreeMap<String,String>)->io::Result<crate::documents::DocumentSnapshot>{
  if let Some(custom)=self.custom_template_default(collection)?{return self.create_custom_draft(path,&custom,id,title,collection,fields);}
  let template=self.template_default(collection)?.ok_or_else(||io::Error::other("Collection has no template default"))?;
  self.create_template_draft(path,template,id,title,collection,fields)
 }
 /// Replace an existing default only if the caller's expected value still matches.
 pub fn change_template_default(&self,collection:&str,expected:Template,next:Template)->io::Result<()>{
  use std::{fs,io::Write};
  if self.template_default(collection)?.map(Template::key)!=Some(expected.key()){return Err(io::Error::other("Template default changed"));}
  let dir=self.source.join("collections");let path=dir.join(format!("{collection}.template"));
  let mut temp=tempfile::NamedTempFile::new_in(&dir)?;temp.write_all(next.key().as_bytes())?;temp.as_file().sync_all()?;
  if self.template_default(collection)?.map(Template::key)!=Some(expected.key()){return Err(io::Error::other("Template default changed"));}
  temp.persist(path).map_err(|e|e.error)?;Ok(())
 }
}

/// Custom templates are private Markdown bodies, not executable substitutions.
#[derive(Debug,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CustomTemplate{pub schema_version:u32,pub name:String,pub body:String}
impl CustomTemplate{
 pub fn validate(&self)->io::Result<()>{
  if self.schema_version!=1||self.name.trim().is_empty()||self.name.len()>240||self.name.chars().any(char::is_control)||self.body.trim().is_empty()||self.body.len()>262144||self.body.contains('\0')||self.body.trim_start().starts_with("---"){return Err(io::Error::other("Invalid custom template"));}
  Ok(())
 }
}
fn custom_id(id:&str)->bool{!id.is_empty()&&id.len()<=80&&id.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-'||b==b'_')}
impl crate::locking::WriterGuard{
 fn custom_template_path(&self,id:&str)->io::Result<std::path::PathBuf>{
  if !custom_id(id){return Err(io::Error::other("Invalid template ID"));}
  let dir=self.source.join("collections");let m=std::fs::symlink_metadata(&dir)?;
  if !m.is_dir()||m.file_type().is_symlink()||!std::fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid template directory"));}
  Ok(dir.join(format!("{id}.custom-template.json")))
 }
 pub fn create_custom_template(&self,id:&str,template:&CustomTemplate)->io::Result<()>{
  use std::io::Write;template.validate()?;let path=self.custom_template_path(id)?;
  let bytes=serde_json::to_vec(template).map_err(io::Error::other)?;
  let mut file=tempfile::NamedTempFile::new_in(path.parent().unwrap())?;file.write_all(&bytes)?;file.as_file().sync_all()?;file.persist_noclobber(path).map_err(|e|e.error)?;Ok(())
 }
 pub fn load_custom_template(&self,id:&str)->io::Result<CustomTemplate>{
  use std::io::Read;let path=self.custom_template_path(id)?;let m=std::fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>2*1024*1024{return Err(io::Error::other("Invalid template file"));}
  let mut bytes=Vec::new();std::fs::File::open(path)?.take(2*1024*1024+1).read_to_end(&mut bytes)?;
  let t:CustomTemplate=serde_json::from_slice(&bytes).map_err(io::Error::other)?;t.validate()?;Ok(t)
 }
 pub fn create_custom_draft(&self,path:&std::path::Path,template:&str,id:&str,title:&str,collection:&str,fields:&std::collections::BTreeMap<String,String>)->io::Result<crate::documents::DocumentSnapshot>{
  let t=self.load_custom_template(template)?;let mut m=fields.clone();
  if m.len()>128||m.iter().any(|(k,v)|k.is_empty()||k.len()>80||!k.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')||matches!(k.as_str(),"id"|"title"|"collection"|"template"|"approval"|"status"|"revision"|"approved_by"|"approved_at")||v.len()>4096||v.chars().any(char::is_control)){return Err(io::Error::other("Invalid template metadata"));}
  for (k,v) in [("id",id),("title",title),("collection",collection),("template",template)]{if v.trim().is_empty()||v.len()>240||v.chars().any(char::is_control){return Err(io::Error::other("Invalid metadata"));}m.insert(k.into(),v.into());}
  let yaml=serde_yaml::to_string(&m).map_err(io::Error::other)?;self.create_managed_document(path,&format!("---\n{yaml}---\n\n{}",t.body))
 }
}
#[cfg(test)]mod custom_tests{use super::*;#[test]fn rejects_frontmatter_and_oversize(){let mut t=CustomTemplate{schema_version:1,name:"Example".into(),body:"## Purpose".into()};assert!(t.validate().is_ok());t.body="---\nstatus: approved".into();assert!(t.validate().is_err());}}

impl crate::locking::WriterGuard {
 /// A separate custom default preserves the legacy built-in default record.
 pub fn custom_template_default(&self,collection:&str)->io::Result<Option<String>>{
  use std::{fs,io::Read};
  if !custom_id(collection)||!self.list_collections()?.iter().any(|c|c.id==collection){return Err(io::Error::other("Unknown collection"));}
  let path=self.custom_template_path(collection)?.with_file_name(format!("{collection}.custom-default"));
  let m=match fs::symlink_metadata(&path){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e)};
  if !m.is_file()||m.file_type().is_symlink()||m.len()>80{return Err(io::Error::other("Invalid custom default"));}
  let mut id=String::new();fs::File::open(path)?.take(81).read_to_string(&mut id)?;self.load_custom_template(&id)?;Ok(Some(id))
 }
 pub fn set_custom_template_default(&self,collection:&str,expected:Option<&str>,next:&str)->io::Result<()>{
  use std::io::Write;
  self.load_custom_template(next)?;
  if self.custom_template_default(collection)?.as_deref()!=expected{return Err(io::Error::other("Custom default changed"));}
  let path=self.custom_template_path(collection)?.with_file_name(format!("{collection}.custom-default"));
  let mut temp=tempfile::NamedTempFile::new_in(path.parent().unwrap())?;temp.write_all(next.as_bytes())?;temp.as_file().sync_all()?;
  if self.custom_template_default(collection)?.as_deref()!=expected{return Err(io::Error::other("Custom default changed"));}
  if expected.is_none(){temp.persist_noclobber(path).map_err(|e|e.error)?;}else{temp.persist(path).map_err(|e|e.error)?;}Ok(())
 }
}

impl crate::locking::WriterGuard{
 pub fn clear_custom_template_default(&self,collection:&str,expected:&str)->io::Result<()>{
  if self.custom_template_default(collection)?.as_deref()!=Some(expected){return Err(io::Error::other("Custom default changed"));}
  let path=self.custom_template_path(collection)?.with_file_name(format!("{collection}.custom-default"));
  std::fs::remove_file(path)
 }
 pub fn list_custom_templates(&self)->io::Result<Vec<String>>{
  let dir=self.custom_template_path("probe")?.parent().unwrap().to_path_buf();
  let mut ids=Vec::new();
  for (i,entry) in std::fs::read_dir(dir)?.enumerate(){
   if i>=10000{return Err(io::Error::other("Collection directory limit"));}
   let entry=entry?;let name=entry.file_name();let Some(name)=name.to_str() else{continue};
   if let Some(id)=name.strip_suffix(".custom-template.json"){self.load_custom_template(id)?;ids.push(id.to_owned());}
  }
  ids.sort();Ok(ids)
 }
}

impl crate::locking::WriterGuard{
 pub fn custom_template_snapshot(&self,id:&str)->io::Result<(CustomTemplate,[u8;32])>{
  use sha2::{Digest,Sha256};use std::io::Read;
  let path=self.custom_template_path(id)?;let m=std::fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink()||m.len()>2*1024*1024{return Err(io::Error::other("Invalid template file"));}
  let mut bytes=Vec::new();std::fs::File::open(path)?.take(2*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>2*1024*1024{return Err(io::Error::other("Template size limit"));}
  let template:CustomTemplate=serde_json::from_slice(&bytes).map_err(io::Error::other)?;template.validate()?;
  Ok((template,Sha256::digest(&bytes).into()))
 }
 pub fn replace_custom_template(&self,id:&str,expected:[u8;32],next:&CustomTemplate)->io::Result<()>{
  use std::io::Write;next.validate()?;
  if self.custom_template_snapshot(id)?.1!=expected{return Err(io::Error::other("Template changed externally"));}
  let path=self.custom_template_path(id)?;
  let mut file=tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
  file.write_all(&serde_json::to_vec(next).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  if self.custom_template_snapshot(id)?.1!=expected{return Err(io::Error::other("Template changed externally"));}
  file.persist(path).map_err(|e|e.error)?;Ok(())
 }
}
