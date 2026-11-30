//! Validated renderer-facing presentation settings.
#[derive(Debug,Clone)]
pub struct Presentation{
 pub brand:String,pub accent:String,pub body_size:u16,pub heading_size:u16,
}
impl Default for Presentation{
 fn default()->Self{Self{brand:"PolicyLoop".into(),accent:"#245b59".into(),body_size:11,heading_size:18}}
}
impl Presentation{
 pub fn validate(&self)->Result<(),String>{
  if self.brand.trim().is_empty()||self.brand.len()>240||self.brand.chars().any(char::is_control)||self.accent.len()!=7||!self.accent.starts_with('#')||!self.accent.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)||!(8..=24).contains(&self.body_size)||!(10..=48).contains(&self.heading_size){return Err("Invalid presentation settings".into());}
  Ok(())
 }
}
