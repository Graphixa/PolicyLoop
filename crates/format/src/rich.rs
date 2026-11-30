//! Renderer-neutral inline semantics. Unsupported block structures fail closed.
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag="type", rename_all="snake_case")]
pub enum Inline {
    Text { text: String },
    Emphasis { children: Vec<Inline> },
    Strong { children: Vec<Inline> },
    Strike { children: Vec<Inline> },
    Code { text: String },
    Link { destination: String, title: String, children: Vec<Inline> },
    Image { destination: String, title: String, children: Vec<Inline> },
    HardBreak,
    SoftBreak,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlock { pub level: Option<u8>, pub children: Vec<Inline>, #[serde(default,skip_serializing_if="Option::is_none")] pub alert: Option<AlertKind>, #[serde(default,skip_serializing_if="Option::is_none")] pub alert_group: Option<u32> }
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum AlertKind{Note,Tip,Important,Warning,Caution}
impl AlertKind{pub fn label(self)->&'static str{match self{Self::Note=>"NOTE",Self::Tip=>"TIP",Self::Important=>"IMPORTANT",Self::Warning=>"WARNING",Self::Caution=>"CAUTION"}}}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct RichDocument { pub title: String, pub blocks: Vec<RichBlock> }

enum Kind { Emphasis, Strong, Strike, Link(String,String), Image(String,String) }
pub fn parse(title: &str, body: &str) -> Result<RichDocument,String> {
    if body.len()>4*1024*1024 { return Err("Document exceeds size limit".into()); }
    if body.lines().any(|l|l.trim_start().starts_with(":::")||l.trim_start().starts_with("{{include:")) {
        return Err("Unsupported directive".into());
    }
    let parser=Parser::new_ext(body,Options::ENABLE_TABLES|Options::ENABLE_FOOTNOTES|Options::ENABLE_STRIKETHROUGH|Options::ENABLE_TASKLISTS|Options::ENABLE_HEADING_ATTRIBUTES|Options::ENABLE_GFM);
    if parser.reference_definitions().iter().next().is_some(){return Err("Unsupported reference definitions".into());}
    let mut blocks=Vec::new();
    let mut current:Option<RichBlock>=None;
    let mut alert=None;
    let mut group=0u32;let mut alert_paragraphs=0usize;
    let mut stack:Vec<(Kind,Vec<Inline>)>=Vec::new();
    fn append(current:&mut Option<RichBlock>,stack:&mut [(Kind,Vec<Inline>)],node:Inline)->Result<(),String>{
        if let Some((_,children))=stack.last_mut(){children.push(node);}
        else {current.as_mut().ok_or("Inline outside block")?.children.push(node);}
        Ok(())
    }
    for event in parser {
        match event {
            Event::Start(Tag::BlockQuote(Some(kind))) if current.is_none()&&alert.is_none()=>{
                use pulldown_cmark::BlockQuoteKind;
                group+=1;alert_paragraphs=0;
                alert=Some(match kind{BlockQuoteKind::Note=>AlertKind::Note,BlockQuoteKind::Tip=>AlertKind::Tip,BlockQuoteKind::Important=>AlertKind::Important,BlockQuoteKind::Warning=>AlertKind::Warning,BlockQuoteKind::Caution=>AlertKind::Caution});
            }
            Event::End(TagEnd::BlockQuote(Some(_))) if current.is_none()&&alert.is_some()=>{if alert_paragraphs==0{return Err("Empty alert".into());}alert=None;}
            Event::Start(Tag::Paragraph) if current.is_none()=>{if alert.is_some(){alert_paragraphs+=1;}current=Some(RichBlock{level:None,children:Vec::new(),alert,alert_group:alert.map(|_|group)});},
            Event::Start(Tag::Heading{level,id,classes,attrs}) if current.is_none()&&alert.is_none()&&id.is_none()&&classes.is_empty()&&attrs.is_empty()=>current=Some(RichBlock{level:Some(level as u8),children:Vec::new(),alert:None,alert_group:None}),
            Event::End(TagEnd::Paragraph)|Event::End(TagEnd::Heading(_)) if stack.is_empty()=>blocks.push(current.take().ok_or("Unexpected block end")?),
            Event::Start(tag) if current.is_some()=>{
                let kind=match tag{
                    Tag::Emphasis=>Kind::Emphasis,Tag::Strong=>Kind::Strong,Tag::Strikethrough=>Kind::Strike,
                    Tag::Link{dest_url,title,..}=>Kind::Link(dest_url.into_string(),title.into_string()),
                    Tag::Image{dest_url,title,..}=>Kind::Image(dest_url.into_string(),title.into_string()),
                    other=>return Err(format!("Unsupported inline: {other:?}")),
                };
                if stack.len()>=64{return Err("Inline nesting limit exceeded".into());}
                stack.push((kind,Vec::new()));
            }
            Event::End(end)=>{
                let (kind,children)=stack.pop().ok_or("Unexpected inline end")?;
                let node=match (kind,end){
                    (Kind::Emphasis,TagEnd::Emphasis)=>Inline::Emphasis{children},
                    (Kind::Strong,TagEnd::Strong)=>Inline::Strong{children},
                    (Kind::Strike,TagEnd::Strikethrough)=>Inline::Strike{children},
                    (Kind::Link(destination,title),TagEnd::Link)=>Inline::Link{destination,title,children},
                    (Kind::Image(destination,title),TagEnd::Image)=>Inline::Image{destination,title,children},
                    _=>return Err("Mismatched inline end".into()),
                };
                append(&mut current,&mut stack,node)?;
            }
            Event::Text(t)=>append(&mut current,&mut stack,Inline::Text{text:t.into_string()})?,
            Event::Code(t)=>append(&mut current,&mut stack,Inline::Code{text:t.into_string()})?,
            Event::HardBreak=>append(&mut current,&mut stack,Inline::HardBreak)?,
            Event::SoftBreak=>append(&mut current,&mut stack,Inline::SoftBreak)?,
            other=>return Err(format!("Unsupported Markdown event: {other:?}")),
        }
    }
    if current.is_some()||alert.is_some()||!stack.is_empty(){return Err("Unclosed semantic structure".into());}
    Ok(RichDocument{title:title.into(),blocks})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn preserves_nested_marks_and_link_metadata(){
        let doc=parse("Test","**a *b*** [link](https://example.com \"Title\")").unwrap();
        assert!(matches!(&doc.blocks[0].children[0],Inline::Strong{children} if children.iter().any(|n|matches!(n,Inline::Emphasis{..}))));
        assert!(doc.blocks[0].children.iter().any(|n|matches!(n,Inline::Link{destination,title,..} if destination=="https://example.com"&&title=="Title")));
    }
    #[test]
    fn rejects_unimplemented_blocks(){
        for source in ["- item","<script>bad</script>",":::note","[ref]: /local"]{
            assert!(parse("Test",source).is_err(),"{source}");
        }
    }
}

/** Serialise the supported subset, rejecting any output that changes semantics. */
pub fn serialise(doc:&RichDocument)->Result<String,String>{
    fn escape(text:&str)->String{
        let mut out=String::new();
        for c in text.chars(){
            if c.is_ascii_punctuation(){out.push('\\');}
            out.push(c);
        }
        out
    }
    fn inline(nodes:&[Inline],depth:usize)->Result<String,String>{
        if depth>64{return Err("Inline nesting limit exceeded".into());}
        let mut out=String::new();
        for node in nodes{
            let part=match node{
                Inline::Text{text}=>escape(text),
                Inline::Emphasis{children}=>format!("*{}*",inline(children,depth+1)?),
                Inline::Strong{children}=>format!("**{}**",inline(children,depth+1)?),
                Inline::Strike{children}=>format!("~~{}~~",inline(children,depth+1)?),
                Inline::Code{text}=>{
                    let mut fence=String::from("`");
                    while text.contains(&fence){fence.push('`');}
                    format!("{fence} {text} {fence}")
                },
                Inline::Link{destination,title,children}|Inline::Image{destination,title,children}=>{
                    if destination.chars().any(|c|c.is_control()||c=='<'||c=='>'||c=='\\')||title.chars().any(char::is_control){return Err("Unsupported link characters".into());}
                    let dest=destination.replace('&',"&amp;");
                    let title=title.replace('\\',"\\\\").replace('"',"\\\"").replace('&',"&amp;");
                    let prefix=if matches!(node,Inline::Image{..}){"!"}else{""};
                    format!("{prefix}[{}](<{dest}> \"{title}\")",inline(children,depth+1)?)
                },
                Inline::HardBreak=>"  \n".into(),
                Inline::SoftBreak=>"\n".into(),
            };
            out.push_str(&part);
            if out.len()>4*1024*1024{return Err("Serialised document exceeds size limit".into());}
        }
        Ok(out)
    }
    let mut blocks=Vec::new();
    let mut previous_group=None;
    for block in &doc.blocks{
        let body=inline(&block.children,0)?;
        if let Some(kind)=block.alert{
            if block.level.is_some(){return Err("Alert heading unsupported".into());}
            let group=block.alert_group.ok_or("Missing alert group")?;
            let quoted=body.lines().map(|l|format!("> {l}")).collect::<Vec<_>>().join("\n");
            if previous_group==Some(group){let last: &mut String=blocks.last_mut().ok_or("Missing alert block")?;last.push_str("\n>\n");last.push_str(&quoted);}else{blocks.push(format!("> [!{}]\n{quoted}",kind.label()));}
            previous_group=Some(group);
            continue;
        }
        previous_group=None;
        blocks.push(match block.level{
            Some(level @ 1..=6)=>format!("{} {body}","#".repeat(level as usize)),
            Some(_)=>return Err("Invalid heading level".into()),
            None=>body,
        });
    }
    let body=blocks.join("\n\n");
    if parse(&doc.title,&body)?!=*doc{return Err("Serialisation would change semantic structure".into());}
    Ok(body)
}
#[cfg(test)]
mod serialisation_tests{
    use super::*;
    #[test]
    fn round_trips_supported_inline_examples(){
        for body in ["![Diagram](assets/diagram.png \"Diagram title\")","## Heading","**bold** and *italic*","~~strike~~","[link](https://example.com \"Title\")","`a+b`","first  \nsecond","first\nsecond"]{
            let doc=parse("Test",body).unwrap();
            let output=serialise(&doc).unwrap();
            assert_eq!(parse("Test",&output).unwrap(),doc);
        }
    }
    #[test]
    fn rejects_unrepresentable_tree(){
        let doc=RichDocument{title:"Test".into(),blocks:vec![RichBlock{level:Some(7),children:vec![],alert:None,alert_group:None}]};
        assert!(serialise(&doc).is_err());
    }
}

#[cfg(test)]mod alert_tests{
 use super::*;
 #[test]fn single_paragraph_alert_round_trip(){
  let doc=parse("Test","> [!WARNING]\n> **Check** equipment").unwrap();
  assert_eq!(doc.blocks[0].alert,Some(AlertKind::Warning));
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
}

#[cfg(test)]mod alert_group_tests{
 use super::*;
 #[test]fn preserves_group_boundaries(){
  let doc=parse("Test","> [!NOTE]\n> First\n>\n> Second\n\n> [!NOTE]\n> Separate").unwrap();
  assert_eq!(doc.blocks[0].alert_group,doc.blocks[1].alert_group);
  assert_ne!(doc.blocks[1].alert_group,doc.blocks[2].alert_group);
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
}
