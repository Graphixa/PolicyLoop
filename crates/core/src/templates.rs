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
