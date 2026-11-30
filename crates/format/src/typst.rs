//! Generate Typst from semantic nodes, never interpolate raw markup.
use crate::rich::{Inline,RichDocument};
fn literal(s:&str)->String{
 let mut out=String::from("\"");
 for c in s.chars(){match c{'\\'=>out.push_str("\\\\"),'"'=>out.push_str("\\\""),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),c if c.is_control()=>out.push_str(&format!("\\u{{{:x}}}",c as u32)),c=>out.push(c)}}
 out.push('"');out
}
fn nodes(items:&[Inline],depth:usize,assets:&std::collections::BTreeMap<String,Vec<u8>>)->Result<String,String>{
 if depth>64{return Err("Inline depth limit".into());}
 let mut out=String::new();
 for item in items{
  let part=match item{
   Inline::Text{text}=>format!("#text({})",literal(text)),
   Inline::Code{text}=>format!("#raw({})",literal(text)),
   Inline::FootnoteReference{label}=>format!("#super[#text({})]",literal(&format!("[{label}]"))),
   Inline::SoftBreak=>" ".into(),Inline::HardBreak=>"#linebreak()".into(),
   Inline::Emphasis{children}|Inline::Strong{children}|Inline::Strike{children}=>{
    let function=match item{Inline::Emphasis{..}=>"emph",Inline::Strong{..}=>"strong",_=>"strike"};
    format!("#{function}[{}]",nodes(children,depth+1,assets)?)
   },
   Inline::Link{destination,title,children}=>{
    if !title.is_empty()||destination.chars().any(|c|c.is_control()||c.is_whitespace()||c=='\\')||!(destination.starts_with("https://")||destination.starts_with("http://")||destination.starts_with("mailto:")){return Err("Unsupported PDF link metadata or destination".into());}
    format!("#link({})[{}]",literal(destination),nodes(children,depth+1,assets)?)
   },
   Inline::Image{destination,title,children}=>{
    let bytes=assets.get(destination).ok_or("Missing verified image")?;
    crate::raster::dimensions(bytes)?;
    let format=match crate::raster::mime(bytes)?{"image/png"=>"png","image/jpeg"=>"jpg","image/gif"=>"gif",_=>return Err("Unsupported image".into())};
    if !title.is_empty(){return Err("Unsupported PDF image title".into());}
    let mut alt=String::new();for child in children{match child{Inline::Text{text}=>alt.push_str(text),_=>return Err("Unsupported image alt text".into())}}
    let data=bytes.iter().map(|b|b.to_string()).collect::<Vec<_>>().join(",");
    format!("#image(bytes(({data},)), format: \"{format}\", alt: {})",literal(&alt))
   },
  };
  out.push_str(&part);if out.len()>16*1024*1024{return Err("Typst output size limit".into());}
 }
 Ok(out)
}
pub fn render(doc:&RichDocument)->Result<String,String>{render_with_theme(doc,&crate::presentation::Presentation::default())}
pub fn render_with_theme(doc:&RichDocument,theme:&crate::presentation::Presentation)->Result<String,String>{
 render_with_assets(doc,theme,&std::collections::BTreeMap::new())
}
pub fn render_with_assets(doc:&RichDocument,theme:&crate::presentation::Presentation,assets:&std::collections::BTreeMap<String,Vec<u8>>)->Result<String,String>{
 theme.validate()?;
 crate::raster::validate_asset_set(assets)?;
 if doc.title.len()>4096{return Err("Title size limit".into());}
 let mut out=format!("#set page(paper: \"a4\", margin: 24mm, numbering: \"1\", header: align(right, text(fill: rgb({}), {})))\n#set text(font: \"Libertinus Serif\", size: {}pt)\n",literal(&theme.accent),literal(&theme.brand),theme.body_size);
 out.push_str(&format!("#align(center)[#text(size: {}pt, weight: \"bold\", {})]\n\n",theme.heading_size,literal(&doc.title)));
 let mut active_group=None;
 for block in &doc.blocks{
  if active_group!=block.alert_group{
   if active_group.is_some(){out.push_str("]\n\n");}
   if let Some(kind)=block.alert{out.push_str(&format!("#block(stroke: 0.5pt + rgb({}), inset: 8pt, width: 100%)[#strong[#text({})]\n\n",literal(theme.alert_accent(kind)),literal(kind.label())));}
   active_group=block.alert_group;
  }
  let content=nodes(&block.children,0,assets)?;
  match block.level{None=>out.push_str(&content),Some(n @ 1..=6)=>out.push_str(&format!("#heading(level: {n})[{content}]")),_=>return Err("Invalid heading level".into())}
  out.push_str("\n\n");if out.len()>16*1024*1024{return Err("Typst output size limit".into());}
 }
 if active_group.is_some(){out.push_str("]\n");}
 if !doc.footnotes.is_empty(){
  out.push_str("\n#heading(level: 2)[Footnotes]\n");
  for note in &doc.footnotes{
   out.push_str(&format!("#strong[#text({})] ",literal(&format!("[{}]",note.label))));
   for block in &note.paragraphs{out.push_str(&nodes(&block.children,0,assets)?);out.push_str("\n\n");}
   if out.len()>16*1024*1024{return Err("Typst output size limit".into());}
  }
 }
 Ok(out)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn quotes_untrusted_content(){
  let doc=crate::rich::parse("#include \"secret.typ\"","**bold** and ordinary #eval text").unwrap();
  let result=render(&doc).unwrap();
  assert!(result.contains("#strong[#text(\"bold\")]"));
  assert!(result.contains("#text(\" and ordinary #eval text\")"));
  assert!(render(&crate::rich::parse("Test","![a](a.png)").unwrap()).is_err());
 }
}
