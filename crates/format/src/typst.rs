//! Generate Typst from semantic nodes, never interpolate raw markup.
use crate::rich::{Inline,RichDocument};
fn literal(s:&str)->String{
 let mut out=String::from("\"");
 for c in s.chars(){match c{'\\'=>out.push_str("\\\\"),'"'=>out.push_str("\\\""),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),c if c.is_control()=>out.push_str(&format!("\\u{{{:x}}}",c as u32)),c=>out.push(c)}}
 out.push('"');out
}
fn nodes(items:&[Inline],depth:usize,assets:&std::collections::BTreeMap<String,Vec<u8>>,notes:&std::collections::BTreeMap<String,(usize,String)>,seen:&mut std::collections::BTreeSet<String>)->Result<String,String>{
 if depth>64{return Err("Inline depth limit".into());}
 let mut out=String::new();
 for item in items{
  let part=match item{
   Inline::Text{text}=>format!("#text({})",literal(text)),
   Inline::Code{text}=>format!("#raw({})",literal(text)),
   Inline::FootnoteReference{label}=>{
    let (index,content)=notes.get(label).ok_or("Missing footnote definition")?;
    if seen.insert(label.clone()){format!("#footnote[{content}] <pl-note-{index}>")}else{format!("#footnote(<pl-note-{index}>)")}
   },
   Inline::ParagraphBreak=>return Err("Paragraph break outside list item".into()),
   Inline::SoftBreak=>" ".into(),Inline::HardBreak=>"#linebreak()".into(),
   Inline::Emphasis{children}|Inline::Strong{children}|Inline::Strike{children}=>{
    let function=match item{Inline::Emphasis{..}=>"emph",Inline::Strong{..}=>"strong",_=>"strike"};
    format!("#{function}[{}]",nodes(children,depth+1,assets,notes,seen)?)
   },
   Inline::Link{destination,title,children}=>{
    if !title.is_empty()||destination.chars().any(|c|c.is_control()||c.is_whitespace()||c=='\\')||!(destination.starts_with("https://")||destination.starts_with("http://")||destination.starts_with("mailto:")){return Err("Unsupported PDF link metadata or destination".into());}
    format!("#link({})[{}]",literal(destination),nodes(children,depth+1,assets,notes,seen)?)
   },
   Inline::Image{destination,title,children,width_percent,alignment,caption}=>{
    if caption.as_ref().is_some_and(|c|c.trim().is_empty()||c.len()>1024||c.chars().any(char::is_control)){return Err("Invalid image caption".into());}
    if width_percent.is_some_and(|w|!(1..=100).contains(&w)){return Err("Invalid image width".into());}
    let bytes=assets.get(destination).ok_or("Missing verified image")?;
    crate::raster::dimensions(bytes)?;
    let format=match crate::raster::mime(bytes)?{"image/png"=>"png","image/jpeg"=>"jpg","image/gif"=>"gif",_=>return Err("Unsupported image".into())};
    if title.len()>1024||title.chars().any(char::is_control){return Err("Invalid PDF image title".into());}
    let mut alt=String::new();for child in children{match child{Inline::Text{text}=>alt.push_str(text),_=>return Err("Unsupported image alt text".into())}}
    let data=bytes.iter().map(|b|b.to_string()).collect::<Vec<_>>().join(",");
    let sizing=width_percent.map(|w|format!(", width: {w}%")).unwrap_or_default();
    let image=format!("#image(bytes(({data},)), format: \"{format}\", alt: {}{sizing})",literal(&alt));
    let image=if let Some(c)=caption.as_ref().or(if title.is_empty(){None}else{Some(title)}){format!("#figure([{image}], caption: text({}))",literal(c))}else{image};
    if let Some(a)=alignment{let pos=match a{crate::rich::ImageAlignment::Left=>"left",crate::rich::ImageAlignment::Centre=>"center",crate::rich::ImageAlignment::Right=>"right"};format!("#align({pos})[{image}]")}else{image}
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
 let mut notes=std::collections::BTreeMap::new();
 let mut seen=std::collections::BTreeSet::new();
 for (index,note) in doc.footnotes.iter().enumerate(){
  let mut content=String::new();
  for block in &note.paragraphs{content.push_str(&nodes(&block.children,0,assets,&std::collections::BTreeMap::new(),&mut seen)?);content.push_str("\n\n");}
  if notes.insert(note.label.clone(),(index+1,content)).is_some(){return Err("Duplicate footnote".into());}
 }
 let mut active_group=None;
 let mut active_list:Vec<(u32,bool)>=Vec::new();
 let mut containers:Vec<crate::rich::Container>=Vec::new();
 for block in &doc.blocks{
  let depth=block.list.as_ref().map(|l|l.depth);
  let keep=depth.map(|d|d+1).unwrap_or(0);
  if keep>active_list.len()+1||keep>9{return Err("Invalid list depth".into());}
  while active_list.len()>keep{let (_,ordered)=active_list.pop().unwrap();let _=ordered;out.push_str("], )");}
  if let Some(item)=&block.list{
   let key=(item.group,item.start.is_some());
   if active_list.len()==keep{
    if active_list.last()==Some(&key){out.push_str("], ");}
    else{let (_,ordered)=active_list.pop().unwrap();let _=ordered;out.push_str("], )");}
   }
   if active_list.len()<keep{
    if let Some(start)=item.start{out.push_str(&format!("#enum(start: {start}, "));}else{out.push_str("#list(");}
    active_list.push(key);
   }
  }
  if let Some(t)=&block.table{
   if t.alignments.is_empty()||t.alignments.len()>32||t.rows.is_empty()||t.rows.len()>512{return Err("Invalid table shape".into());}
   let align=t.alignments.iter().map(|a|match a.as_str(){"left"|"none"=>Ok("left"),"center"=>Ok("center"),"right"=>Ok("right"),_=>Err("Invalid alignment")}).collect::<Result<Vec<_>,_>>()?;
   out.push_str(&format!("#table(columns: {}, align: ({} ,), table.header(",t.alignments.len(),align.join(", ")));
   for (i,row) in t.rows.iter().enumerate(){if row.len()!=t.alignments.len(){return Err("Invalid table row".into());}for cell in row{out.push_str(&format!("[{}], ",nodes(cell,0,assets,&notes,&mut seen)?));}if i==0{out.push_str("), ");}}
   out.push_str(")\n\n");if out.len()>16*1024*1024{return Err("Typst output size limit".into());}continue;
  }
  if block.list.is_some(){
   let paragraphs=block.children.split(|n|matches!(n,Inline::ParagraphBreak)).map(|p|nodes(p,0,assets,&notes,&mut seen)).collect::<Result<Vec<_>,_>>()?;
   out.push_str(&format!("[{}",paragraphs.join("\n\n")));
   if out.len()>16*1024*1024{return Err("Typst output size limit".into());}continue;
  }

  let common=containers.iter().zip(&block.containers).take_while(|(a,b)|a==b).count();
  if common!=containers.len()||common!=block.containers.len(){
   if active_group.is_some(){out.push_str("]\n\n");active_group=None;}
   for _ in common..containers.len(){out.push_str("]\n\n");}
   for container in &block.containers[common..]{out.push_str(&format!("#block(inset: {}pt, stroke: {}pt + rgb({}){})[#strong[#text({})]\n\n",theme.box_style(container.kind.name()).padding_pt.unwrap_or(8),theme.box_style(container.kind.name()).border_pt.map(f32::from).unwrap_or(0.5),literal(theme.container_accent(container.kind)),box_fill(theme,container.kind.name()),literal(container.kind.name())));}
   containers=block.containers.clone();
  }
  if active_group!=block.alert_group{
   if active_group.is_some(){out.push_str("]\n\n");}
   if let Some(kind)=block.alert{out.push_str(&format!("#block(stroke: {}pt + rgb({}), inset: {}pt, width: 100%{})[#strong[#text({})]\n\n",theme.box_style(&kind.label().to_ascii_lowercase()).border_pt.map(f32::from).unwrap_or(0.5),literal(theme.alert_accent(kind)),theme.box_style(&kind.label().to_ascii_lowercase()).padding_pt.unwrap_or(8),box_fill(theme,&kind.label().to_ascii_lowercase()),literal(kind.label())));}
   active_group=block.alert_group;
  }
  let content=nodes(&block.children,0,assets,&notes,&mut seen)?;
  match block.level{None=>out.push_str(&content),Some(n @ 1..=6)=>out.push_str(&format!("#heading(level: {n})[{content}]")),_=>return Err("Invalid heading level".into())}
  out.push_str("\n\n");if out.len()>16*1024*1024{return Err("Typst output size limit".into());}
 }
 while active_list.pop().is_some(){out.push_str("], )");}
 if active_group.is_some(){out.push_str("]\n");}
 for _ in &containers{out.push_str("]\n");}
 if seen.len()!=notes.len(){return Err("Unused footnote".into());}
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

#[cfg(test)]mod native_note_tests{
 use super::*;
 #[test]fn repeated_reference_reuses_native_note(){
  let doc=crate::rich::parse("Test","First[^a] and second[^a].\n\n[^a]: Detail.").unwrap();
  let source=render(&doc).unwrap();
  assert_eq!(source.matches("#footnote[").count(),1);
  assert!(source.contains("#footnote(<pl-note-1>)"));
  assert!(!source.contains("#heading(level: 2)[Footnotes]"));
 }
}

fn box_fill(theme:&crate::presentation::Presentation,key:&str)->String{theme.box_style(key).background.map(|bg|format!(", fill: rgb({})",literal(&bg))).unwrap_or_default()}
