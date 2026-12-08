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
    Image { destination: String, title: String, children: Vec<Inline>, #[serde(default,skip_serializing_if="Option::is_none")] width_percent: Option<u8>, #[serde(default,skip_serializing_if="Option::is_none")] alignment: Option<ImageAlignment>, #[serde(default,skip_serializing_if="Option::is_none")] caption: Option<String> },
    FootnoteReference { label: String },
    HardBreak,
    SoftBreak,
    ParagraphBreak,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ImageAlignment{Left,Centre,Right}
impl ImageAlignment{pub fn name(self)->&'static str{match self{Self::Left=>"left",Self::Centre=>"centre",Self::Right=>"right"}}}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlock { pub level: Option<u8>, pub children: Vec<Inline>, #[serde(default,skip_serializing_if="Option::is_none")] pub alert: Option<AlertKind>, #[serde(default,skip_serializing_if="Option::is_none")] pub alert_group: Option<u32>, #[serde(default,skip_serializing_if="Vec::is_empty")] pub containers: Vec<Container>, #[serde(default,skip_serializing_if="Option::is_none")] pub list: Option<ListItem>, #[serde(default,skip_serializing_if="Option::is_none")] pub table: Option<Table> }
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct Container{pub id:u32,pub kind:ContainerKind}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ContainerKind{Example,Definition}
impl ContainerKind{pub fn name(self)->&'static str{match self{Self::Example=>"example",Self::Definition=>"definition"}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum AlertKind{Note,Tip,Important,Warning,Caution}
impl AlertKind{pub fn label(self)->&'static str{match self{Self::Note=>"NOTE",Self::Tip=>"TIP",Self::Important=>"IMPORTANT",Self::Warning=>"WARNING",Self::Caution=>"CAUTION"}}}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct RichDocument { pub title: String, pub blocks: Vec<RichBlock>, #[serde(default,skip_serializing_if="Vec::is_empty")] pub footnotes: Vec<Footnote> }
#[derive(Debug,PartialEq,Serialize,Deserialize)]
pub struct Footnote{pub label:String,pub paragraphs:Vec<RichBlock>}
fn valid_footnote_label(s:&str)->bool{!s.is_empty()&&s.len()<=80&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-".contains(&b))}

#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct ListItem{pub group:u32,pub start:Option<u64>,#[serde(default,skip_serializing_if="is_zero_depth")] pub depth:usize,#[serde(default,skip_serializing_if="std::ops::Not::not")] pub loose:bool}
fn is_zero_depth(depth:&usize)->bool{*depth==0}
#[derive(Debug,PartialEq,Serialize,Deserialize)]
pub struct Table{pub alignments:Vec<String>,pub rows:Vec<Vec<Vec<Inline>>>}
enum Kind { Emphasis, Strong, Strike, Link(String,String), Image(String,String) }
pub fn parse(title:&str,body:&str)->Result<RichDocument,String>{
 if body.len()>4*1024*1024{return Err("Document exceeds size limit".into());}
 if !body.lines().any(|l|l.trim_start().starts_with(":::")){return parse_plain(title,body,true);}
 let mut stack:Vec<Container>=Vec::new();let mut blocks=Vec::new();let mut chunk=String::new();let mut id=0u32;let mut alert_offset=0u32;let mut footnotes:Vec<Footnote>=Vec::new();
 fn flush(title:&str,chunk:&mut String,stack:&[Container],blocks:&mut Vec<RichBlock>,offset:&mut u32,footnotes:&mut Vec<Footnote>)->Result<(),String>{
  let doc=parse_plain(title,chunk,false)?;
  if !stack.is_empty()&&!doc.footnotes.is_empty(){return Err("Footnote definitions inside containers unsupported".into());}
  for note in doc.footnotes{if footnotes.len()>=128||footnotes.iter().any(|f|f.label.eq_ignore_ascii_case(&note.label)){return Err("Invalid or duplicate footnote".into());}footnotes.push(note); }
  let mut max=0;
  if doc.blocks.iter().any(|b|b.list.is_some()||b.table.is_some()){return Err("Lists within directive documents unsupported".into());}
  for mut block in doc.blocks{if let Some(g)=block.alert_group{max=max.max(g);block.alert_group=Some(g+*offset);}block.containers=stack.to_vec();blocks.push(block);}
  *offset+=max;chunk.clear();Ok(())
 }
 for line in body.lines(){
  if line.trim_start().starts_with(":::"){
   if line!=line.trim(){return Err("Indented directive unsupported".into());}
   flush(title,&mut chunk,&stack,&mut blocks,&mut alert_offset,&mut footnotes)?;
   match line{
    ":::"=>{let closed=stack.pop().ok_or("Unexpected directive close")?;if !blocks.last().is_some_and(|b|b.containers.contains(&closed)){return Err("Empty container".into());}},
    ":::example"|":::definition"=>{if stack.len()>=8||id>=128{return Err("Container limit".into());}id+=1;stack.push(Container{id,kind:if line==":::example"{ContainerKind::Example}else{ContainerKind::Definition}});},
    _=>return Err("Unknown directive".into()),
   }
  }else{chunk.push_str(line);chunk.push('\n');}
 }
 flush(title,&mut chunk,&stack,&mut blocks,&mut alert_offset,&mut footnotes)?;
 if !stack.is_empty(){return Err("Unclosed directive".into());}
 let mut references=std::collections::BTreeSet::new();
 fn collect(nodes:&[Inline],refs:&mut std::collections::BTreeSet<String>){for node in nodes{match node{Inline::FootnoteReference{label}=>{refs.insert(label.clone());},Inline::Emphasis{children}|Inline::Strong{children}|Inline::Strike{children}|Inline::Link{children,..}|Inline::Image{children,..}=>collect(children,refs),_=>{}}}}
 for block in &blocks{collect(&block.children,&mut references);}
 if references.len()!=footnotes.len()||footnotes.iter().any(|f|!references.contains(&f.label)){return Err("Missing or unused footnote definition".into());}
 Ok(RichDocument{title:title.into(),blocks,footnotes})
}
fn parse_plain(title: &str, body: &str, validate_references:bool) -> Result<RichDocument,String> {
    if body.len()>4*1024*1024 { return Err("Document exceeds size limit".into()); }
    if body.lines().any(|l|l.trim_start().starts_with(":::")||l.trim_start().starts_with("{{include:")) {
        return Err("Unsupported directive".into());
    }
    let mut options=Options::ENABLE_TABLES|Options::ENABLE_FOOTNOTES|Options::ENABLE_STRIKETHROUGH|Options::ENABLE_TASKLISTS|Options::ENABLE_HEADING_ATTRIBUTES|Options::ENABLE_GFM;
    // Directive chunks may reference definitions in other chunks. The final document validates the complete reference set.
    if !validate_references { options.insert(Options::ENABLE_OLD_FOOTNOTES); }
    let parser=Parser::new_ext(body,options);
    if parser.reference_definitions().iter().next().is_some(){return Err("Unsupported reference definitions".into());}
    let mut blocks=Vec::new();
    let mut footnotes:Vec<Footnote>=Vec::new();let mut definition:Option<Footnote>=None;
    let mut references=std::collections::BTreeSet::new();
    let mut current:Option<RichBlock>=None;
    let mut table:Option<Table>=None;let mut row:Option<Vec<Vec<Inline>>>=None;
    let mut list:Option<ListItem>=None;let mut list_group=0u32;let mut in_item=false;let mut parents:Vec<ListItem>=Vec::new();
    let mut alert=None;
    let mut group=0u32;let mut alert_paragraphs=0usize;
    let mut stack:Vec<(Kind,Vec<Inline>)>=Vec::new();
    fn append(current:&mut Option<RichBlock>,stack:&mut [(Kind,Vec<Inline>)],node:Inline)->Result<(),String>{
        let children=if let Some((_,children))=stack.last_mut(){children}else{&mut current.as_mut().ok_or("Inline outside block")?.children};
        // Parser text event boundaries depend on escaping; they are not semantic boundaries.
        if let Inline::Text{text}= &node { if let Some(Inline::Text{text:previous})=children.last_mut(){previous.push_str(text);return Ok(());} }
        children.push(node);
        Ok(())
    }
    let mut events=parser.into_offset_iter().peekable();
    while let Some((event,range))=events.next(){
        match event {
            Event::Start(Tag::FootnoteDefinition(label)) if current.is_none()&&alert.is_none()&&definition.is_none()=>{
                if !valid_footnote_label(&label)||footnotes.len()>=128||footnotes.iter().any(|f|f.label.eq_ignore_ascii_case(&label)){return Err("Invalid or duplicate footnote".into());}
                definition=Some(Footnote{label:label.into_string(),paragraphs:Vec::new()});
            }
            Event::End(TagEnd::FootnoteDefinition) if current.is_none()&&definition.is_some()=>{let note=definition.take().unwrap();if note.paragraphs.is_empty(){return Err("Empty footnote".into());}footnotes.push(note);}
            Event::FootnoteReference(label) if definition.is_none()=>{if !valid_footnote_label(&label){return Err("Invalid footnote reference".into());}references.insert(label.to_string());append(&mut current,&mut stack,Inline::FootnoteReference{label:label.into_string()})?;}
            Event::Start(Tag::BlockQuote(Some(kind))) if current.is_none()&&alert.is_none()&&definition.is_none()=>{
                use pulldown_cmark::BlockQuoteKind;
                group+=1;alert_paragraphs=0;
                alert=Some(match kind{BlockQuoteKind::Note=>AlertKind::Note,BlockQuoteKind::Tip=>AlertKind::Tip,BlockQuoteKind::Important=>AlertKind::Important,BlockQuoteKind::Warning=>AlertKind::Warning,BlockQuoteKind::Caution=>AlertKind::Caution});
            }
            Event::End(TagEnd::BlockQuote(Some(_))) if current.is_none()&&alert.is_some()=>{if alert_paragraphs==0{return Err("Empty alert".into());}alert=None;}
            Event::Start(Tag::Table(alignments)) if current.is_none()&&table.is_none()&&list.is_none()&&alert.is_none()&&definition.is_none()=>{
                if alignments.is_empty()||alignments.len()>32{return Err("Table column limit".into());}
                table=Some(Table{alignments:alignments.iter().map(|a|format!("{a:?}").to_ascii_lowercase()).collect(),rows:vec![]});
            }
            Event::Start(Tag::TableHead|Tag::TableRow) if table.is_some()&&row.is_none()=>{row=Some(vec![]);}
            Event::Start(Tag::TableCell) if row.is_some()&&current.is_none()=>{current=Some(RichBlock{level:None,children:vec![],alert:None,alert_group:None,containers:vec![],list:None,table:None});}
            Event::End(TagEnd::TableCell) if row.is_some()&&stack.is_empty()=>{row.as_mut().unwrap().push(current.take().ok_or("Missing cell")?.children);}
            Event::End(TagEnd::TableHead|TagEnd::TableRow) if current.is_none()&&row.is_some()=>{let t=table.as_mut().ok_or("Missing table")?;let r=row.take().unwrap();if r.len()!=t.alignments.len()||t.rows.len()>=512{return Err("Table shape or row limit".into());}t.rows.push(r);}
            Event::End(TagEnd::Table) if row.is_none()&&current.is_none()=>{let t=table.take().ok_or("Missing table")?;if t.rows.is_empty(){return Err("Empty table".into());}blocks.push(RichBlock{level:None,children:vec![],alert:None,alert_group:None,containers:vec![],list:None,table:Some(t)});}
            Event::Start(Tag::List(start)) if alert.is_none()&&definition.is_none()&&table.is_none()&&stack.is_empty()=>{
                 if let Some(parent)=list.take(){
                    if !in_item||parents.len()>=8{return Err("Invalid list nesting".into());}
                    if let Some(block)=current.take(){if block.children.is_empty(){return Err("Empty parent item".into());}blocks.push(block);}
                    parents.push(parent);
                }
                 else if current.is_some(){return Err("List inside block".into());}
                 list_group+=1;list=Some(ListItem{group:list_group,start,depth:parents.len(),loose:false});in_item=false;
             }
            Event::Start(Tag::Item) if list.is_some()&&!in_item&&current.is_none()=>{in_item=true;current=Some(RichBlock{level:None,children:vec![],alert:None,alert_group:None,containers:vec![],list:list.clone(),table:None});}
            Event::End(TagEnd::Item) if in_item&&stack.is_empty()=>{if let Some(block)=current.take(){if block.children.is_empty(){return Err("Empty list item".into());}blocks.push(block);}in_item=false;}
            Event::End(TagEnd::List(_)) if list.is_some()&&!in_item&&current.is_none()=>{list=parents.pop();in_item=list.is_some();}
            // Retain paragraph boundaries within loose items instead of flattening procedure steps.
            Event::Start(Tag::Paragraph) if in_item&&current.as_ref().is_some_and(|b|b.list.is_some())=>{
                let block=current.as_mut().unwrap();
                if !block.children.is_empty(){block.children.push(Inline::ParagraphBreak);}
                if let Some(item)=block.list.as_mut(){item.loose=true;}
                if let Some(item)=list.as_mut(){item.loose=true;}
            }
            Event::End(TagEnd::Paragraph) if in_item&&current.as_ref().is_some_and(|b|b.list.is_some())&&stack.is_empty()=>{}
            Event::Start(Tag::Paragraph) if in_item&&current.is_none()=>return Err("Paragraph after nested list unsupported".into()),
            Event::Start(Tag::Paragraph) if current.is_none()=>{if alert.is_some(){alert_paragraphs+=1;}current=Some(RichBlock{level:None,children:Vec::new(),alert,alert_group:alert.map(|_|group),containers:vec![],list:None,table:None});},
            Event::Start(Tag::Heading{level,id,classes,attrs}) if current.is_none()&&alert.is_none()&&definition.is_none()&&id.is_none()&&classes.is_empty()&&attrs.is_empty()=>current=Some(RichBlock{level:Some(level as u8),children:Vec::new(),alert:None,alert_group:None,containers:vec![],list:None,table:None}),
            Event::End(TagEnd::Paragraph)|Event::End(TagEnd::Heading(_)) if stack.is_empty()=>{let block=current.take().ok_or("Unexpected block end")?;if let Some(note)=definition.as_mut(){note.paragraphs.push(block);}else{blocks.push(block);}},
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
                    (Kind::Image(destination,title),TagEnd::Image)=>{
                        let mut width_percent=None;let mut alignment=None;let mut caption=None;
                        if body[range.end..].starts_with('{'){
                            let (_,next_range)=events.peek().ok_or("Missing image attributes")?;
                            let raw=&body[next_range.clone()];
                            let attrs=raw.strip_prefix('{').and_then(|s|s.strip_suffix('}')).ok_or("Unsupported image attributes")?;
                            if attrs.is_empty(){return Err("Empty image attributes".into());}
                            for attr in attrs.split_ascii_whitespace(){
                             if let Some(value)=attr.strip_prefix("width=").and_then(|s|s.strip_suffix('%')){let width=value.parse::<u8>().map_err(|_|"Invalid image width")?;if width_percent.is_some()||!(1..=100).contains(&width){return Err("Invalid or duplicate width".into());}width_percent=Some(width);}
                             else if let Some(value)=attr.strip_prefix("align="){if alignment.is_some(){return Err("Duplicate alignment".into());}alignment=Some(match value{"left"=>ImageAlignment::Left,"centre"=>ImageAlignment::Centre,"right"=>ImageAlignment::Right,_=>return Err("Invalid image alignment".into())});}
                             else if let Some(value)=attr.strip_prefix("caption="){if caption.is_some(){return Err("Duplicate caption".into());}caption=Some(decode_caption(value)?);}
                             else{return Err("Unsupported image attribute".into());}
                            }
                            if next_range.start!=range.end{return Err("Invalid image attribute boundary".into());}
                            events.next();
                        }
                        Inline::Image{destination,title,children,width_percent,alignment,caption}
                    },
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
    if table.is_some()||row.is_some()||list.is_some()||in_item||current.is_some()||alert.is_some()||definition.is_some()||!stack.is_empty(){return Err("Unclosed semantic structure".into());}
    if validate_references&&(references.len()!=footnotes.len()||footnotes.iter().any(|f|!references.contains(&f.label))){return Err("Missing or unused footnote definition".into());}
    Ok(RichDocument{title:title.into(),blocks,footnotes})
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
        for source in ["<script>bad</script>",":::note","[ref]: /local","- [x] task","## Heading {#anchor}","[unused]: https://example.com","Paragraph\n\n[unused]: /local","[used]: /local\n\n[used]"]{
            assert!(parse("Test",source).is_err(),"{source}");
        }
        assert!(parse("Test", "Ordinary [bracketed] text.").is_ok());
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
                Inline::Link{destination,title,children}|Inline::Image{destination,title,children,..}=>{
                    if destination.chars().any(|c|c.is_control()||c=='<'||c=='>'||c=='\\')||title.chars().any(char::is_control){return Err("Unsupported link characters".into());}
                    let dest=destination.replace('&',"&amp;");
                    let title=title.replace('\\',"\\\\").replace('"',"\\\"").replace('&',"&amp;");
                    let prefix=if matches!(node,Inline::Image{..}){"!"}else{""};
                    let mut result=format!("{prefix}[{}](<{dest}> \"{title}\")",inline(children,depth+1)?);
                    if let Inline::Image{width_percent,alignment,caption,..}=node{
                        let mut attrs=Vec::new();
                        if let Some(width)=width_percent{if !(1..=100).contains(width){return Err("Invalid image width".into());}attrs.push(format!("width={width}%"));}
                        if let Some(a)=alignment{attrs.push(format!("align={}",a.name()));}
                        if let Some(value)=caption{attrs.push(format!("caption={}",encode_caption(value)?));}
                        if !attrs.is_empty(){result.push_str(&format!("{{{}}}",attrs.join(" ")));}
                    }
                    result
                },
                Inline::FootnoteReference{label}=>{if !valid_footnote_label(label){return Err("Invalid footnote label".into());}format!("[^{label}]")},
                Inline::HardBreak=>"  \n".into(),
                Inline::SoftBreak=>"\n".into(),
                Inline::ParagraphBreak if depth==0=>"\n\n".into(),
                Inline::ParagraphBreak=>return Err("Nested paragraph break".into()),
            };
            out.push_str(&part);
            if out.len()>4*1024*1024{return Err("Serialised document exceeds size limit".into());}
        }
        Ok(out)
    }
    let mut blocks=Vec::new();
    let mut previous_group=None;
    let mut previous_list:Option<u32>=None;let mut previous_depth=0usize;let mut indents:Vec<usize>=Vec::new();
    let mut active:Vec<Container>=Vec::new();
    for block in &doc.blocks{
        let common=active.iter().zip(&block.containers).take_while(|(a,b)|a==b).count();
        if common!=active.len()||common!=block.containers.len(){previous_group=None;}
        for _ in common..active.len(){blocks.push(":::".into());}
        for container in &block.containers[common..]{blocks.push(format!(":::{}",container.kind.name()));}
        active=block.containers.clone();
        let body=inline(&block.children,0)?;
        if let Some(table)=&block.table{
            let mut lines=Vec::new();
            for (i,row) in table.rows.iter().enumerate(){
                let cells=row.iter().map(|cell|inline(cell,0)).collect::<Result<Vec<_>,_>>()?;
                if cells.iter().any(|c|c.contains('\n')){return Err("Multiline table cell".into());}
                lines.push(format!("| {} |",cells.join(" | ")));
                if i==0{let marks=table.alignments.iter().map(|a|match a.as_str(){"left"=>Ok(":---"),"right"=>Ok("---:"),"center"=>Ok(":---:"),"none"=>Ok("---"),_=>Err("Invalid alignment")}).collect::<Result<Vec<_>,_>>()?;lines.push(format!("| {} |",marks.join(" | ")));}
            }
            blocks.push(lines.join("\n"));previous_list=None;previous_group=None;continue;
        }
        if let Some(item)=&block.list{
            if block.level.is_some()||block.alert.is_some(){return Err("Unsupported list item".into());}
            let marker=item.start.map(|n|format!("{n}.")).unwrap_or("-".into());
            if item.depth>8||item.depth>indents.len(){return Err("Invalid list depth".into());}
             indents.truncate(item.depth);let indent:usize=indents.iter().sum();indents.push(marker.len()+1);
             let continuation=format!("\n{}"," ".repeat(indent+marker.len()+1));
             let body=body.replace('\n',&continuation);
             let line=format!("{}{marker} {body}"," ".repeat(indent));
            if previous_list==Some(item.group)||item.depth>0||previous_list.is_some()&&previous_depth>0{
                let last:&mut String=blocks.last_mut().ok_or("Missing list")?;
                last.push_str(if item.loose||item.depth==0&&doc.blocks.iter().any(|b|b.list.as_ref().is_some_and(|l|l.group==item.group&&l.loose)){"\n\n"}else{"\n"});
                last.push_str(&line);
            }else{blocks.push(line);}
            previous_list=Some(item.group);previous_depth=item.depth;previous_group=None;continue;
        }
        previous_list=None;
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
    for _ in &active{blocks.push(":::".into());}
    for note in &doc.footnotes{
        if !valid_footnote_label(&note.label)||note.paragraphs.is_empty(){return Err("Invalid footnote".into());}
        let mut paragraphs=Vec::new();for block in &note.paragraphs{if block.level.is_some()||block.alert.is_some(){return Err("Unsupported footnote block".into());}paragraphs.push(inline(&block.children,0)?);}
        let content=paragraphs.join("\n\n");let mut lines=content.lines();let first=lines.next().ok_or("Empty footnote")?;
        let mut text=format!("[^{}]: {first}",note.label);for line in lines{text.push_str("\n    ");text.push_str(line);}blocks.push(text);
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
        let doc=RichDocument{title:"Test".into(),blocks:vec![RichBlock{level:Some(7),children:vec![],alert:None,alert_group:None,containers:vec![],list:None,table:None}],footnotes:vec![]};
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

#[cfg(test)]mod footnote_tests{
 use super::*;
 #[test]fn footnote_round_trip(){
  let doc=parse("Test","Statement[^a].\n\n[^a]: Supporting **detail**.").unwrap();
  assert_eq!(doc.footnotes.len(),1);
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
}

#[cfg(test)]mod footnote_validation_tests{
 use super::*;
 #[test]fn rejects_unused_duplicate_and_nested_definitions(){
  for body in ["Plain.\n\n[^a]: Unused.","Text[^a].\n\n[^a]: First.\n\n[^a]: Duplicate.","Text[^a].\n\n[^a]: Nested[^b].\n\n[^b]: Detail."]{
   assert!(parse("Test",body).is_err(),"{body}");
  }
 }
 #[test]fn repeated_references_round_trip(){
  let doc=parse("Test","First[^a] and second[^a].\n\n[^a]: Detail.").unwrap();
  assert_eq!(doc.footnotes.len(),1);
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
}

#[cfg(test)]mod container_tests{
 use super::*;
 #[test]fn nested_round_trip(){
  let doc=parse("Test",":::example\nFirst\n\n:::definition\nSecond\n:::\n:::").unwrap();
  assert_eq!(doc.blocks[1].containers.len(),2);
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
 #[test]fn malformed_directives_rejected(){
  for body in [":::",":::example",":::example\n:::",":::unknown\nText\n:::"]{assert!(parse("Test",body).is_err());}
 }
}

#[cfg(test)]mod container_note_tests{
 use super::*;
 #[test]fn external_definition_round_trip(){
  let doc=parse("Test",":::example\nText[^a].\n:::\n\n[^a]: Detail.").unwrap();
  assert_eq!(doc.footnotes.len(),1);
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
}

#[cfg(test)]mod image_width_tests{
 use super::*;
 #[test]fn percentage_width_round_trip(){
  let doc=parse("Test","![Diagram](asset-a){width=50%}").unwrap();
  assert!(matches!(&doc.blocks[0].children[0],Inline::Image{width_percent:Some(50),..}));
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
 #[test]fn rejects_invalid_width(){
  for width in ["0","101","-1"]{assert!(parse("Test",&format!("![Diagram](asset-a){{width={width}%}}")).is_err());}
 }
}

#[cfg(test)]mod alignment_tests{
 use super::*;
 #[test]fn combined_attributes_round_trip(){
  let doc=parse("Test","![Diagram](asset-a){width=50% align=centre}").unwrap();
  assert!(matches!(&doc.blocks[0].children[0],Inline::Image{width_percent:Some(50),alignment:Some(ImageAlignment::Centre),..}));
  assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 }
}

fn encode_caption(value:&str)->Result<String,String>{
 if value.trim().is_empty()||value.len()>1024||value.chars().any(char::is_control){return Err("Invalid image caption".into());}
 let mut out=String::new();for b in value.bytes(){if b.is_ascii_alphanumeric()||b"-_.".contains(&b){out.push(b as char);}else{out.push_str(&format!("%{b:02X}"));}}Ok(out)
}
fn decode_caption(value:&str)->Result<String,String>{
 if value.len()>3072{return Err("Caption size limit".into());}
 let mut bytes=Vec::new();let mut i=0;let raw=value.as_bytes();
 while i<raw.len(){if raw[i]==b'%'{
  let pair=raw.get(i+1..i+3).ok_or("Invalid caption escape")?;
  let hex=std::str::from_utf8(pair).map_err(|_|"Invalid caption escape")?;
  bytes.push(u8::from_str_radix(hex,16).map_err(|_|"Invalid caption escape")?);i+=3;
 }else{if !raw[i].is_ascii_alphanumeric()&&!b"-_.".contains(&raw[i]){return Err("Invalid caption character".into());}bytes.push(raw[i]);i+=1;}}
 let text=String::from_utf8(bytes).map_err(|_|"Invalid caption UTF-8")?;encode_caption(&text)?;Ok(text)
}
#[cfg(test)]mod caption_tests{
 use super::*;
 #[test]fn caption_encoding(){let text="Workflow – stage 1";assert_eq!(decode_caption(&encode_caption(text).unwrap()).unwrap(),text);assert!(decode_caption("%00").is_err());}
 #[test]fn caption_round_trip(){let doc=parse("Test","![Alt](asset-a){caption=Stage%201}").unwrap();assert!(matches!(&doc.blocks[0].children[0],Inline::Image{caption:Some(c),..} if c=="Stage 1"));assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);}
}

#[cfg(test)]mod flat_list_tests{use super::*;#[test]fn flat_lists_roundtrip(){for body in ["- One\n- **Two**","3. First\n4. Second"]{let doc=parse("Test",body).unwrap();assert_eq!(doc.blocks.len(),2);assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);}}}
#[cfg(test)]mod loose_list_tests{use super::*;#[test]fn loose_lists_roundtrip(){
 let doc=parse("Test","- One\n\n- **Two**").unwrap();
 assert!(doc.blocks.iter().all(|b|b.list.as_ref().is_some_and(|l|l.loose)));
 assert_eq!(parse("Test",&serialise(&doc).unwrap()).unwrap(),doc);
 let html=crate::html::render(&doc).unwrap();
 assert!(html.contains("<li><p>"),"{html}");
 assert!(crate::typst::render(&doc).unwrap().contains("#list("));
}}

#[cfg(test)]mod table_tests{use super::*;#[test]fn table_roundtrip(){let d=parse("Test","| Name | Value |\n| :--- | ---: |\n| **A** | B |").unwrap();assert_eq!(d.blocks[0].table.as_ref().unwrap().rows.len(),2);assert_eq!(parse("Test",&serialise(&d).unwrap()).unwrap(),d);}}

#[cfg(test)]mod table_renderer_tests{use super::*;#[test]fn renders_headers_and_alignment(){let d=parse("Test","| Name | Value |\n| :--- | ---: |\n| **A** | B |").unwrap();let html=crate::html::render(&d).unwrap();assert!(html.contains("<th scope=\"col\""));assert!(html.contains("text-align:right"));assert!(html.contains("<strong>A</strong>"));let typst=crate::typst::render(&d).unwrap();assert!(typst.contains("table.header("));assert!(typst.contains("columns: 2"));}}

#[cfg(test)] mod nested_list_tests { use super::*; #[test] fn nested_tight_roundtrip(){let d=parse("Test","- Parent\n  - Child\n- Next").unwrap();assert_eq!(d.blocks[1].list.as_ref().unwrap().depth,1);assert_eq!(parse("Test",&serialise(&d).unwrap()).unwrap(),d);assert!(crate::html::render(&d).unwrap().contains("<li>Parent<ul><li>Child</li></ul></li>"));assert!(crate::typst::render(&d).unwrap().contains("#list("));} }

#[cfg(test)]
mod shared_tight_list_parity {
    use super::*;
    #[test]
    fn matches_frontend_projection() {
        let fixtures: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../tests/fixtures/tight-list-parity.json")).unwrap();
        for fixture in fixtures {
            let doc = parse("Synthetic", fixture["body"].as_str().unwrap()).unwrap();
            let items: Vec<_> = doc.blocks.iter().map(|block| {
                let item = block.list.as_ref().unwrap();
                let text = match block.children.as_slice() {
                    [Inline::Text{text}] => text,
                    _ => panic!("Unexpected list inline structure"),
                };
                serde_json::json!({"group":item.group,"start":item.start,"depth":item.depth,"text":text})
            }).collect();
            assert_eq!(serde_json::json!(items), fixture["items"]);
            assert_eq!(parse("Synthetic", &serialise(&doc).unwrap()).unwrap(), doc);
        }
    }
}

#[cfg(test)]
mod shared_rich_inline_parity {
    use super::*;
    #[test]
    fn parses_and_serialises_frontend_corpus() {
        let fixtures: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../tests/fixtures/rich-inline-parity.json")).unwrap();
        for fixture in fixtures {
            let body = fixture["body"].as_str().unwrap();
            let doc = parse("Synthetic", body).unwrap();
            assert!(crate::html::render(&doc).is_ok(), "{body}");
            assert!(crate::typst::render(&doc).is_ok(), "{body}");
            assert_eq!(parse("Synthetic", &serialise(&doc).unwrap()).unwrap(), doc, "{body}");
        }
    }
}

#[cfg(test)]
mod shared_semantic_parity {
    use super::*;
    #[test]
    fn matches_frontend_semantic_corpus() {
        let fixtures: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../tests/fixtures/semantic-parity.json")).unwrap();
        for fixture in fixtures {
            let title = fixture["title"].as_str().unwrap();
            let body = fixture["body"].as_str().unwrap();
            let doc = parse(title, body).unwrap();
            let blocks: Vec<_> = doc.blocks.iter().map(|block| {
                let text = match block.children.as_slice() {
                    [Inline::Text { text }] => text,
                    _ => panic!("Unexpected inline structure in semantic-parity fixture"),
                };
                match block.level {
                    Some(level) => serde_json::json!({ "type": "heading", "level": level, "text": text }),
                    None => serde_json::json!({ "type": "paragraph", "text": text }),
                }
            }).collect();
            assert_eq!(serde_json::json!(blocks), fixture["blocks"]);
            assert_eq!(parse(title, &serialise(&doc).unwrap()).unwrap(), doc);
        }
    }
}

#[cfg(test)]
mod procedure_tests {
 use super::*;
 #[test]
 fn multi_paragraph_steps_keep_paragraphs_substeps_and_numbering(){
  let fixtures:Vec<serde_json::Value>=serde_json::from_str(include_str!("../../../tests/fixtures/procedure-parity.json")).unwrap();
  for fixture in fixtures {
   let body=fixture["body"].as_str().unwrap();
   let doc=parse("Procedure",body).unwrap();
   assert_eq!(parse("Procedure",fixture["canonical"].as_str().unwrap()).unwrap(),doc);
   let paragraphs:Vec<String>=doc.blocks.iter().flat_map(|b|b.children.split(|n|matches!(n,Inline::ParagraphBreak)).map(|p|p.iter().map(|n|match n{Inline::Text{text}=>text.as_str(),_=>panic!("Unexpected fixture inline")}).collect::<String>())).collect();
   assert_eq!(serde_json::to_value(paragraphs).unwrap(),fixture["paragraphs"]);
   let saved=serialise(&doc).unwrap();
   assert_eq!(parse("Procedure",&saved).unwrap(),doc);
   let html=crate::html::render(&doc).unwrap();
   assert!(html.contains("</p><p>"));
   let typst=crate::typst::render(&doc).unwrap();
   assert!(typst.contains("\n\n"));
  }
 }
 #[test]
 fn trailing_parent_paragraph_is_rejected_rather_than_reordered(){
  assert!(parse("Procedure","1. Parent\n   - Child\n\n   After child.").is_err());
 }
}
