//! Validated renderer-facing presentation settings.
#[derive(Debug,Clone)]
pub struct Presentation{
 pub brand:String,pub accent:String,pub body_size:u16,pub heading_size:u16,
 pub alert_accents:std::collections::BTreeMap<String,String>,
 pub container_accents:std::collections::BTreeMap<String,String>,
 pub boxes:std::collections::BTreeMap<String,BoxStyle>,
}
impl Default for Presentation{
 fn default()->Self{Self{brand:"PolicyLoop".into(),accent:"#245b59".into(),body_size:11,heading_size:18,alert_accents:Default::default(),container_accents:Default::default(),boxes:Default::default()}}
}
impl Presentation{
 pub fn validate(&self)->Result<(),String>{
  if self.brand.trim().is_empty()||self.brand.len()>240||self.brand.chars().any(char::is_control)||self.accent.len()!=7||!self.accent.starts_with('#')||!self.accent.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)||!(8..=24).contains(&self.body_size)||!(10..=48).contains(&self.heading_size){return Err("Invalid presentation settings".into());}
  for (key,value) in &self.alert_accents{if !matches!(key.as_str(),"note"|"tip"|"important"|"warning"|"caution")||value.len()!=7||!value.starts_with('#')||!value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit){return Err("Invalid alert accent".into());}}
  for (key,value) in &self.container_accents{if !matches!(key.as_str(),"example"|"definition")||value.len()!=7||!value.starts_with('#')||!value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit){return Err("Invalid container accent".into());}}
  validate_boxes(&self.boxes)?;
  Ok(())
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn theme_changes_both_outputs_without_changing_semantics(){
  let doc=crate::rich::parse("Policy","## Purpose\n\nExample.").unwrap();
  let before=serde_json::to_vec(&doc).unwrap();
  let base=Presentation::default();
  let mut changed=base.clone();changed.brand="New brand".into();changed.accent="#123456".into();changed.body_size=12;
  assert_ne!(crate::html::render_with_theme(&doc,&base).unwrap(),crate::html::render_with_theme(&doc,&changed).unwrap());
  assert_ne!(crate::typst::render_with_theme(&doc,&base).unwrap(),crate::typst::render_with_theme(&doc,&changed).unwrap());
  assert_eq!(before,serde_json::to_vec(&doc).unwrap());
  changed.accent="red;}".into();
  assert!(crate::html::render_with_theme(&doc,&changed).is_err());
  assert!(crate::typst::render_with_theme(&doc,&changed).is_err());
 }
}

impl Presentation{
 /// Derive alert presentation from the validated theme accent.
 /// Labels remain explicit so colour is never the only distinction.
 pub fn alert_accent(&self,kind:crate::rich::AlertKind)->&str{
  let key=kind.label().to_ascii_lowercase();if let Some(value)=self.alert_accents.get(&key){return value;}
  match kind{
   crate::rich::AlertKind::Note|crate::rich::AlertKind::Tip=>&self.accent,
   crate::rich::AlertKind::Important=>"#514078",
   crate::rich::AlertKind::Warning=>"#805500",
   crate::rich::AlertKind::Caution=>"#9b2929",
  }
 }
}
#[cfg(test)]mod alert_style_tests{
 use super::*;
 #[test]fn note_accent_follows_theme(){
  let doc=crate::rich::parse("Test","> [!NOTE]\n> Example").unwrap();
  let theme=Presentation{accent:"#123456".into(),..Default::default()};
  assert!(crate::html::render_with_theme(&doc,&theme).unwrap().contains("border-left: 3px solid #123456"));
  assert!(crate::typst::render_with_theme(&doc,&theme).unwrap().contains("stroke: 0.5pt + rgb(\"#123456\")"));
 }
}

#[cfg(test)]mod override_tests{use super::*;#[test]fn independent_override(){let mut p=Presentation::default();p.alert_accents.insert("warning".into(),"#123456".into());assert!(p.validate().is_ok());assert_eq!(p.alert_accent(crate::rich::AlertKind::Warning),"#123456");assert_eq!(p.alert_accent(crate::rich::AlertKind::Note),p.accent);}}

impl Presentation{pub fn container_accent(&self,kind:crate::rich::ContainerKind)->&str{self.container_accents.get(kind.name()).map(String::as_str).unwrap_or(&self.accent)}}

#[derive(Debug,Clone,Default,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoxStyle{pub background:Option<String>,pub border_pt:Option<u8>,pub padding_pt:Option<u8>}
pub fn validate_boxes(boxes:&std::collections::BTreeMap<String,BoxStyle>)->Result<(),String>{
 for (key,s) in boxes{if !matches!(key.as_str(),"note"|"tip"|"important"|"warning"|"caution"|"example"|"definition")||s.background.as_ref().is_some_and(|v|v.len()!=7||!v.starts_with('#')||!v.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit))||s.border_pt.is_some_and(|n|!(1..=4).contains(&n))||s.padding_pt.is_some_and(|n|!(2..=24).contains(&n)){return Err("Invalid box style".into());}}
 Ok(())
}
impl Presentation{
 pub fn box_style(&self,key:&str)->BoxStyle{self.boxes.get(key).cloned().unwrap_or_default()}
}
#[cfg(test)]mod box_tests{use super::*;#[test]fn validates_box_tokens(){let mut p=Presentation::default();p.boxes.insert("warning".into(),BoxStyle{background:Some("#FFFEEE".into()),border_pt:Some(2),padding_pt:Some(12)});assert!(p.validate().is_ok());p.boxes.get_mut("warning").unwrap().padding_pt=Some(255);assert!(p.validate().is_err());}}
