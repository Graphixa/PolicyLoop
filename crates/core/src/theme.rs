//! Declarative presentation tokens, independent of document source.
use serde::{Deserialize,Serialize};
use std::{collections::BTreeMap,io};
#[derive(Debug,Clone,Deserialize,Serialize,Default)]
#[serde(deny_unknown_fields)]
pub struct ThemeTokens{
 pub brand:Option<String>,pub accent:Option<String>,pub body_size:Option<u16>,pub heading_size:Option<u16>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] pub alert_accents:BTreeMap<String,String>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] pub container_accents:BTreeMap<String,String>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] pub boxes:BTreeMap<String,policyloop_format::presentation::BoxStyle>,
}
#[derive(Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
pub struct Theme{
 pub schema_version:u32,pub extends:Option<String>,pub tokens:ThemeTokens,
}
impl Theme{
 pub fn parse(yaml:&str)->io::Result<Self>{
  if yaml.len()>65536{return Err(io::Error::other("Theme size limit"));}
  let t:Self=serde_yaml::from_str(yaml).map_err(io::Error::other)?;
  t.validate()?;Ok(t)
 }
 fn validate(&self)->io::Result<()>{
  let t=&self.tokens;
  if self.schema_version!=1||t.brand.as_ref().is_some_and(|s|s.trim().is_empty()||s.len()>240||s.chars().any(char::is_control))||
   t.accent.as_ref().is_some_and(|s|s.len()!=7||!s.starts_with('#')||!s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit))||
   t.body_size.is_some_and(|n|!(8..=24).contains(&n))||t.heading_size.is_some_and(|n|!(10..=48).contains(&n)){
   return Err(io::Error::other("Invalid theme tokens"));
  }
  for (key,value) in &t.alert_accents{if !matches!(key.as_str(),"note"|"tip"|"important"|"warning"|"caution")||value.len()!=7||!value.starts_with('#')||!value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit){return Err(io::Error::other("Invalid alert accent"));}}
  for (key,value) in &t.container_accents{if !matches!(key.as_str(),"example"|"definition")||value.len()!=7||!value.starts_with('#')||!value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit){return Err(io::Error::other("Invalid container accent"));}}
  policyloop_format::presentation::validate_boxes(&t.boxes).map_err(io::Error::other)?;
  Ok(())
 }
}
pub fn resolve_theme(name:&str,themes:&BTreeMap<String,Theme>)->io::Result<ThemeTokens>{
 fn visit(name:&str,themes:&BTreeMap<String,Theme>,stack:&mut Vec<String>)->io::Result<ThemeTokens>{
  if stack.len()>=16||stack.iter().any(|s|s==name){return Err(io::Error::other("Theme inheritance cycle or depth limit"));}
  let t=themes.get(name).ok_or_else(||io::Error::other("Missing theme"))?;t.validate()?;
  stack.push(name.into());
  let mut out=match &t.extends{Some(parent)=>visit(parent,themes,stack)?,None=>ThemeTokens::default()};
  stack.pop();
  if t.tokens.brand.is_some(){out.brand=t.tokens.brand.clone();}
  if t.tokens.accent.is_some(){out.accent=t.tokens.accent.clone();}
  if t.tokens.body_size.is_some(){out.body_size=t.tokens.body_size;}
  if t.tokens.heading_size.is_some(){out.heading_size=t.tokens.heading_size;}
  out.alert_accents.extend(t.tokens.alert_accents.clone());
  out.container_accents.extend(t.tokens.container_accents.clone());
  for (key,style) in &t.tokens.boxes{
   let entry=out.boxes.entry(key.clone()).or_default();
   if style.background.is_some(){entry.background=style.background.clone();}
   if style.border_pt.is_some(){entry.border_pt=style.border_pt;}
   if style.padding_pt.is_some(){entry.padding_pt=style.padding_pt;}
  }
  Ok(out)
 }
 let out=visit(name,themes,&mut Vec::new())?;
 if out.brand.is_none()||out.accent.is_none()||out.body_size.is_none()||out.heading_size.is_none(){return Err(io::Error::other("Incomplete resolved theme"));}
 Ok(out)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn inherits_and_rejects_cycles(){
  let mut themes=BTreeMap::new();
  themes.insert("base".into(),Theme::parse("schema_version: 1\ntokens:\n  brand: Example\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18").unwrap());
  themes.insert("child".into(),Theme::parse("schema_version: 1\nextends: base\ntokens:\n  body_size: 12").unwrap());
  let t=resolve_theme("child",&themes).unwrap();assert_eq!(t.body_size,Some(12));assert_eq!(t.heading_size,Some(18));
  themes.get_mut("base").unwrap().extends=Some("child".into());assert!(resolve_theme("child",&themes).is_err());
  assert!(Theme::parse("schema_version: 1\ntokens:\n  accent: red").is_err());
 }
}

fn theme_id(id:&str)->bool{!id.is_empty()&&id.len()<=80&&id.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-'||b==b'_')}
impl crate::locking::WriterGuard{
 fn theme_directory(&self)->io::Result<std::path::PathBuf>{
  let dir=self.source.join("themes");let meta=std::fs::symlink_metadata(&dir)?;
  if !meta.is_dir()||meta.file_type().is_symlink()||!std::fs::canonicalize(&dir)?.starts_with(&self.source){return Err(io::Error::other("Invalid theme directory"));}
  Ok(dir)
 }
 pub fn load_themes(&self)->io::Result<BTreeMap<String,Theme>>{
  use std::{fs,io::Read};
  let mut themes=BTreeMap::new();
  for (i,entry) in fs::read_dir(self.theme_directory()?)?.enumerate(){
   if i>=256{return Err(io::Error::other("Theme count limit"));}
   let entry=entry?;let path=entry.path();
   if path.extension().and_then(|s|s.to_str())!=Some("yaml"){continue;}
   if !entry.file_type()?.is_file(){return Err(io::Error::other("Invalid theme file"));}
   let id=path.file_stem().and_then(|s|s.to_str()).filter(|s|theme_id(s)).ok_or_else(||io::Error::other("Invalid theme ID"))?;
   let mut yaml=String::new();fs::File::open(&path)?.take(65537).read_to_string(&mut yaml)?;
   themes.insert(id.into(),Theme::parse(&yaml)?);
  }
  Ok(themes)
 }
 pub fn create_theme(&self,id:&str,theme:Theme)->io::Result<()>{
  use std::io::Write;
  if !theme_id(id){return Err(io::Error::other("Invalid theme ID"));}
  let yaml=serde_yaml::to_string(&theme).map_err(io::Error::other)?;
  Theme::parse(&yaml)?;
  let mut themes=self.load_themes()?;
  if themes.contains_key(id){return Err(io::Error::other("Theme already exists"));}
  themes.insert(id.into(),theme);resolve_theme(id,&themes)?;
  let dir=self.theme_directory()?;let mut file=tempfile::NamedTempFile::new_in(&dir)?;
  file.write_all(yaml.as_bytes())?;file.as_file().sync_all()?;
  file.persist_noclobber(dir.join(format!("{id}.yaml"))).map_err(|e|e.error)?;Ok(())
 }
}
#[cfg(test)]
mod persistence_tests{
 use super::*;
 #[test]fn persists_valid_themes_without_overwriting(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  let base=||Theme::parse("schema_version: 1\ntokens:\n  brand: Example\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18").unwrap();
  g.create_theme("base",base()).unwrap();assert!(g.create_theme("base",base()).is_err());assert!(g.create_theme("../escape",base()).is_err());
  assert_eq!(resolve_theme("base",&g.load_themes().unwrap()).unwrap().body_size,Some(11));
 }
}

#[cfg(test)]mod alert_inheritance_tests{use super::*;#[test]fn merges_alert_overrides(){let mut themes=BTreeMap::new();themes.insert("base".into(),Theme::parse("schema_version: 1\ntokens:\n  brand: Example\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n  alert_accents:\n    note: '#112233'\n    warning: '#445566'").unwrap());themes.insert("child".into(),Theme::parse("schema_version: 1\nextends: base\ntokens:\n  alert_accents:\n    warning: '#778899'").unwrap());let t=resolve_theme("child",&themes).unwrap();assert_eq!(t.alert_accents["note"],"#112233");assert_eq!(t.alert_accents["warning"],"#778899");}}

impl crate::locking::WriterGuard{
 pub fn theme_digest(&self,id:&str)->io::Result<[u8;32]>{
  use sha2::{Sha256,Digest};use std::io::Read;
  if !theme_id(id){return Err(io::Error::other("Invalid theme ID"));}
  let path=self.theme_directory()?.join(format!("{id}.yaml"));let meta=std::fs::symlink_metadata(&path)?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>65536{return Err(io::Error::other("Invalid theme file"));}
  let mut bytes=Vec::new();std::fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
  Theme::parse(std::str::from_utf8(&bytes).map_err(io::Error::other)?)?;
  Ok(Sha256::digest(bytes).into())
 }
 pub fn replace_theme(&self,id:&str,expected:[u8;32],theme:Theme)->io::Result<()>{
  use std::io::Write;
  if self.theme_digest(id)?!=expected{return Err(io::Error::other("Theme changed"));}
  let yaml=serde_yaml::to_string(&theme).map_err(io::Error::other)?;Theme::parse(&yaml)?;
  let mut themes=self.load_themes()?;themes.insert(id.into(),theme);
  for key in themes.keys(){resolve_theme(key,&themes)?;}
  let dir=self.theme_directory()?;let mut temp=tempfile::NamedTempFile::new_in(&dir)?;temp.write_all(yaml.as_bytes())?;temp.as_file().sync_all()?;
  if self.theme_digest(id)?!=expected{return Err(io::Error::other("Theme changed"));}
  temp.persist(dir.join(format!("{id}.yaml"))).map_err(|e|e.error)?;Ok(())
 }
}
