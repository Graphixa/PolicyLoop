//! Declarative presentation tokens, independent of document source.
use serde::{Deserialize,Serialize};
use std::{collections::BTreeMap,io};
#[derive(Debug,Clone,Deserialize,Serialize,Default)]
#[serde(deny_unknown_fields)]
pub struct ThemeTokens{
 pub brand:Option<String>,pub accent:Option<String>,pub body_size:Option<u16>,pub heading_size:Option<u16>,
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
