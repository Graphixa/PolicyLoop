//! Offline HTML for the supported rich semantic subset. No raw HTML or remote assets.
use crate::rich::{Inline,RichDocument};
fn escape(s:&str)->String{
 s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&#39;")
}
fn safe_link(s:&str)->bool{
 !s.chars().any(|c|c.is_control()||c.is_whitespace()||c=='\\')&&(s.starts_with("https://")||s.starts_with("http://")||s.starts_with("mailto:")||s.starts_with('#'))
}
fn inline(nodes:&[Inline],out:&mut String,depth:usize,assets:&std::collections::BTreeMap<String,Vec<u8>>,refs:&mut std::collections::BTreeMap<String,usize>)->Result<(),String>{
 if depth>64{return Err("Inline depth limit".into());}
 for node in nodes{
  match node{
   Inline::Text{text}=>out.push_str(&escape(text)),
   Inline::Code{text}=>out.push_str(&format!("<code>{}</code>",escape(text))),
   Inline::FootnoteReference{label}=>{let n=refs.entry(label.clone()).or_default();*n+=1;out.push_str(&format!("<sup id=\"fnref-{}-{}\"><a href=\"#fn-{}\">[{}]</a></sup>",escape(label),n,escape(label),escape(label)));},
   Inline::HardBreak=>out.push_str("<br>"),
   Inline::ParagraphBreak=>return Err("Paragraph break outside list item".into()),
   Inline::SoftBreak=>out.push(' '),
   Inline::Emphasis{children}|Inline::Strong{children}|Inline::Strike{children}=>{
    let tag=match node{Inline::Emphasis{..}=>"em",Inline::Strong{..}=>"strong",_=>"del"};
    out.push_str(&format!("<{tag}>"));inline(children,out,depth+1,assets,refs)?;out.push_str(&format!("</{tag}>"));
   }
   Inline::Link{destination,title,children}=>{
    if !safe_link(destination){return Err("Unsupported link destination".into());}
    out.push_str(&format!("<a href=\"{}\" title=\"{}\" rel=\"noreferrer\">",escape(destination),escape(title)));
    inline(children,out,depth+1,assets,refs)?;out.push_str("</a>");
   }
   Inline::Image{destination,title,children,width_percent,alignment,caption}=>{
    if caption.as_ref().is_some_and(|c|c.trim().is_empty()||c.len()>1024||c.chars().any(char::is_control)){return Err("Invalid image caption".into());}
    if width_percent.is_some_and(|w|!(1..=100).contains(&w)){return Err("Invalid image width".into());}
    let bytes=assets.get(destination).ok_or("Missing verified image")?;
    crate::raster::dimensions(bytes)?;
    let mime=crate::raster::mime(bytes)?;
    let mut alt=String::new();
    for child in children{match child{Inline::Text{text}=>alt.push_str(text),_=>return Err("Unsupported image alt text".into())}}
    let mut css=width_percent.map(|w|format!("width: {w}%; height: auto; max-width: 100%;")).unwrap_or_default();
    if let Some(a)=alignment{css.push_str(match a{crate::rich::ImageAlignment::Left=>"display:block;margin-right:auto;",crate::rich::ImageAlignment::Centre=>"display:block;margin-left:auto;margin-right:auto;",crate::rich::ImageAlignment::Right=>"display:block;margin-left:auto;"});}
    let sizing=if css.is_empty(){String::new()}else{format!(" style=\"{css}\"")};
    if caption.is_some(){out.push_str("<span role=\"group\" style=\"display:block\">");}
    out.push_str(&format!("<img src=\"data:{mime};base64,{}\" alt=\"{}\" title=\"{}\"{sizing}>",crate::raster::base64(bytes),escape(&alt),escape(title)));
    if let Some(c)=caption{out.push_str(&format!("<span style=\"display:block;text-align:center\">{}</span></span>",escape(c)));}
   },
  }
  if out.len()>16*1024*1024{return Err("HTML output size limit".into());}
 }
 Ok(())
}
pub fn render(doc:&RichDocument)->Result<String,String>{render_with_theme(doc,&crate::presentation::Presentation::default())}
pub fn render_with_theme(doc:&RichDocument,theme:&crate::presentation::Presentation)->Result<String,String>{
 render_with_assets(doc,theme,&std::collections::BTreeMap::new())
}
pub fn render_with_assets(doc:&RichDocument,theme:&crate::presentation::Presentation,assets:&std::collections::BTreeMap<String,Vec<u8>>)->Result<String,String>{
 theme.validate()?;
 crate::raster::validate_asset_set(assets)?;
 if doc.title.len()>4096{return Err("Title size limit".into());}
 let title=escape(&doc.title);
 let mut out=format!("<!doctype html><html lang=\"en-AU\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\"><title>{title}</title><style>body{{font-size:{}pt}} h1{{font-size:{}pt;color:{}}}</style></head><body><header>{}</header><main><h1>{title}</h1>",theme.body_size,theme.heading_size,theme.accent,escape(&theme.brand));
 let mut active_group=None;
 let mut active_list:Vec<(u32,bool)>=Vec::new();
 let mut containers:Vec<crate::rich::Container>=Vec::new();
 let mut refs=std::collections::BTreeMap::new();
 for block in &doc.blocks{
  let depth=block.list.as_ref().map(|l|l.depth);
  let keep=depth.map(|d|d+1).unwrap_or(0);
  if keep>active_list.len()+1||keep>9{return Err("Invalid list depth".into());}
  while active_list.len()>keep{let (_,ordered)=active_list.pop().unwrap();out.push_str(if ordered{"</li></ol>"}else{"</li></ul>"});}
  if let Some(item)=&block.list{
   let key=(item.group,item.start.is_some());
   if active_list.len()==keep{
    if active_list.last()==Some(&key){out.push_str("</li>");}
    else{let (_,ordered)=active_list.pop().unwrap();out.push_str(if ordered{"</li></ol>"}else{"</li></ul>"});}
   }
   if active_list.len()<keep{
    if let Some(start)=item.start{out.push_str(&format!("<ol start=\"{start}\">"));}else{out.push_str("<ul>");}
    active_list.push(key);
   }
  }
  if let Some(t)=&block.table{
   if t.alignments.is_empty()||t.alignments.len()>32||t.rows.is_empty()||t.rows.len()>512{return Err("Invalid table shape".into());}
   out.push_str("<table style=\"border-collapse:collapse;width:100%\"><thead>");
   for (i,row) in t.rows.iter().enumerate(){
    if row.len()!=t.alignments.len(){return Err("Invalid table row".into());}
    if i==1{out.push_str("</thead><tbody>");}
    out.push_str("<tr>");
    for (j,cell) in row.iter().enumerate(){let align=match t.alignments[j].as_str(){"left"|"none"=>"left","center"=>"center","right"=>"right",_=>return Err("Invalid alignment".into())};let tag=if i==0{"th"}else{"td"};let scope=if i==0{" scope=\"col\""}else{""};out.push_str(&format!("<{tag}{scope} style=\"text-align:{align};border:1px solid #888;padding:4pt\">"));inline(cell,&mut out,0,assets,&mut refs)?;out.push_str(&format!("</{tag}>"));}
    out.push_str("</tr>");}
   out.push_str(if t.rows.len()==1{"</thead></table>"}else{"</tbody></table>"});continue;
  }
  if let Some(item)=&block.list{
   out.push_str("<li>");
   for paragraph in block.children.split(|n|matches!(n,Inline::ParagraphBreak)){
    if item.loose{out.push_str("<p>");}
    inline(paragraph,&mut out,0,assets,&mut refs)?;
    if item.loose{out.push_str("</p>");}
   }
   if out.len()>16*1024*1024{return Err("HTML output size limit".into());}
   continue;
  }

  let common=containers.iter().zip(&block.containers).take_while(|(a,b)|a==b).count();
  if common!=containers.len()||common!=block.containers.len(){
   if active_group.is_some(){out.push_str("</aside>");active_group=None;}
   for _ in common..containers.len(){out.push_str("</section>");}
   for container in &block.containers[common..]{out.push_str(&format!("<section class=\"semantic-container\" style=\"border: 1px solid {}; padding: 0.75em; margin: 1em 0;{}\" aria-label=\"{}\"><strong>{}</strong>",theme.container_accent(container.kind),box_css(theme,container.kind.name(),false),container.kind.name(),container.kind.name()));}
   containers=block.containers.clone();
  }
  if active_group!=block.alert_group{
   if active_group.is_some(){out.push_str("</aside>");}
   if let Some(kind)=block.alert{out.push_str(&format!("<aside class=\"alert\" style=\"border-left: 3px solid {}; padding: 0.75em; margin: 1em 0;{}\" aria-label=\"{}\"><strong>{}</strong>",theme.alert_accent(kind),box_css(theme,&kind.label().to_ascii_lowercase(),true),kind.label(),kind.label()));}
   active_group=block.alert_group;
  }
  let tag=match block.level{None=>"p".into(),Some(n @ 1..=6)=>format!("h{n}"),_=>return Err("Invalid heading".into())};
  out.push_str(&format!("<{tag}>"));inline(&block.children,&mut out,0,assets,&mut refs)?;out.push_str(&format!("</{tag}>"));
  if out.len()>16*1024*1024{return Err("HTML output size limit".into());}
 }
 while let Some((_,ordered))=active_list.pop(){out.push_str(if ordered{"</li></ol>"}else{"</li></ul>"});}
 if active_group.is_some(){out.push_str("</aside>");}
 for _ in &containers{out.push_str("</section>");}
 if !doc.footnotes.is_empty(){
  out.push_str("<section aria-label=\"Footnotes\"><h2>Footnotes</h2>");
  for note in &doc.footnotes{
   out.push_str(&format!("<div id=\"fn-{}\"><strong>[{}]</strong>",escape(&note.label),escape(&note.label)));
   for block in &note.paragraphs{out.push_str("<p>");inline(&block.children,&mut out,0,assets,&mut refs)?;out.push_str("</p>");}
   for n in 1..=refs.get(&note.label).copied().unwrap_or(0){out.push_str(&format!("<a href=\"#fnref-{}-{n}\" aria-label=\"Return to reference {n}\">Return {n}</a> ",escape(&note.label)));}
   out.push_str("</div>");
  }
  out.push_str("</section>");
 }
 out.push_str("</main></body></html>");Ok(out)
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn escapes_content_and_rejects_unsafe_destinations(){
  let doc=crate::rich::parse("<script>","**bold** & text [safe](https://example.com)").unwrap();
  let html=render(&doc).unwrap();assert!(html.contains("&lt;script&gt;"));assert!(html.contains("<strong>bold</strong>"));assert!(!html.contains("<script>"));
  for source in ["[bad](javascript:alert%281%29)","![remote](https://example.com/a.png)"]{assert!(render(&crate::rich::parse("Test",source).unwrap()).is_err());}
 }
}

#[cfg(test)]
mod offline_image_tests{
 use super::*;
 #[test]fn embeds_only_supplied_bytes(){
  let doc=crate::rich::parse("Test","![Diagram](asset-a)").unwrap();
  let bytes=b"GIF89a\x01\x00\x01\x00".to_vec();
  let assets=std::collections::BTreeMap::from([("asset-a".into(),bytes)]);
  let html=render_with_assets(&doc,&crate::presentation::Presentation::default(),&assets).unwrap();
  assert!(html.contains("data:image/gif;base64,"));
  assert!(html.contains("alt=\"Diagram\""));
  assert!(html.contains("img-src data:"));
  assert!(render(&doc).is_err());
 }
}

#[cfg(test)]mod footnote_navigation_tests{
 use super::*;
 #[test]fn repeated_references_have_distinct_return_targets(){
  let doc=crate::rich::parse("Test","First[^a] and second[^a].\n\n[^a]: Detail.").unwrap();
  let html=render(&doc).unwrap();
  for n in 1..=2{assert!(html.contains(&format!("id=\"fnref-a-{n}\"")));assert!(html.contains(&format!("href=\"#fnref-a-{n}\"")));}
 }
}

fn box_css(theme:&crate::presentation::Presentation,key:&str,alert:bool)->String{
 let s=theme.box_style(key);
 let mut css=String::new();
 if let Some(bg)=s.background{css.push_str(&format!("background-color:{bg};"));}
 if let Some(n)=s.border_pt{css.push_str(&format!("{}:{n}pt;",if alert{"border-left-width"}else{"border-width"}));}
 if let Some(n)=s.padding_pt{css.push_str(&format!("padding:{n}pt;"));}
 css
}
