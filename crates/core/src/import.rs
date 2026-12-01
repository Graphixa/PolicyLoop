//! Optional DOCX conversion review. Never writes authoritative documents.
use std::{io,path::Path};
use sha2::{Digest,Sha256};
#[derive(Debug,serde::Serialize)]
pub struct ConversionReview{pub original_hash:[u8;32],pub markdown:String,pub warnings:Vec<String>,pub assets:Vec<ExtractedAsset>}
/// Accept converter output for explicit review; original bytes remain untouched.
pub fn review_conversion(original:&[u8],markdown:&[u8])->io::Result<ConversionReview>{
 if original.len()>32*1024*1024||!original.starts_with(b"PK\x03\x04"){return Err(io::Error::other("Invalid or oversized DOCX container"));}
 if markdown.len()>4*1024*1024{return Err(io::Error::other("Converted Markdown size limit"));}
 let markdown=std::str::from_utf8(markdown).map_err(io::Error::other)?.to_owned();
 if markdown.trim().is_empty()||markdown.contains('\0'){return Err(io::Error::other("Invalid converted Markdown"));}
 Ok(ConversionReview{original_hash:Sha256::digest(original).into(),markdown,assets:Vec::new(),warnings:vec![
  "Review converted content against the original DOCX before saving.".into(),
  "Formatting, tables, images, comments and tracked changes may require manual reconciliation.".into(),
  "Conversion is not approval or publication.".into()]})
}
/// Construct fixed arguments for an explicitly configured Pandoc executable.
/// Execution and sandboxing are separate responsibilities.
pub fn pandoc_arguments(input:&Path,output:&Path)->io::Result<Vec<std::ffi::OsString>>{
 if !input.is_absolute()||!output.is_absolute()||input==output||input.extension().and_then(|s|s.to_str()).map(|s|s.to_ascii_lowercase()).as_deref()!=Some("docx")||output.extension().and_then(|s|s.to_str())!=Some("md"){return Err(io::Error::other("Invalid conversion paths"));}
 Ok(vec!["--sandbox".into(),"--from=docx".into(),"--to=commonmark_x".into(),"--wrap=none".into(),"--output".into(),output.as_os_str().into(),"--".into(),input.as_os_str().into()])
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn conversion_is_review_only(){
  let original=b"PK\x03\x04synthetic";let review=review_conversion(original,b"# Example").unwrap();
  assert_eq!(review.markdown,"# Example");assert_eq!(review.original_hash,<[u8;32]>::from(Sha256::digest(original)));
  assert!(review_conversion(b"invalid",b"text").is_err());assert!(review_conversion(original,b"\xff").is_err());
  assert!(pandoc_arguments(Path::new("relative.docx"),Path::new("relative.md")).is_err());
 }
}

 /// Convert a copy of the original DOCX for review only.
 pub fn convert_docx(original:&[u8],executable:&Path)->io::Result<ConversionReview>{
  if original.len()>32*1024*1024||!original.starts_with(b"PK\x03\x04"){return Err(io::Error::other("Invalid or oversized DOCX container"));}
  validate_docx_directory(original)?;
  let temp=tempfile::tempdir()?;let dir=std::fs::canonicalize(temp.path())?;
  let input=dir.join("original.docx");let output=dir.join("converted.md");
  std::fs::write(&input,original)?;
  let mut args=pandoc_arguments(&input,&output)?;
  args.insert(0,"--extract-media=media".into());
  let bytes=crate::converter::run(executable,&dir,&args,&output,4*1024*1024)?;
  let mut review=review_conversion(original,&bytes)?;
  let media=dir.join("media");
  match std::fs::symlink_metadata(&media){
   Ok(_)=>review.assets=review_extracted_media(&media)?,
   Err(e) if e.kind()==io::ErrorKind::NotFound=>{},Err(e)=>return Err(e)
  }
  validate_conversion_images(&review)?;Ok(review)
 }

#[derive(Debug,serde::Serialize)]
pub struct ExtractedAsset{pub path:String,pub hash:[u8;32],pub bytes:Vec<u8>}
/// Inspect media extracted into an isolated conversion directory. Never imports
/// directly into authoritative workspace storage.
pub fn review_extracted_media(root:&Path)->io::Result<Vec<ExtractedAsset>>{
 use std::{fs,io::Read};
 let meta=fs::symlink_metadata(root)?;
 if !meta.is_dir()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid media root"));}
 let root=fs::canonicalize(root)?;
 fn walk(root:&Path,dir:&Path,depth:usize,total:&mut usize,count:&mut usize,out:&mut Vec<ExtractedAsset>)->io::Result<()>{
  use std::{fs,io::Read};
  if depth>8{return Err(io::Error::other("Media nesting limit"));}
  for item in fs::read_dir(dir)?{
   *count+=1;if *count>512{return Err(io::Error::other("Media entry limit"));}
   let item=item?;let path=item.path();let meta=fs::symlink_metadata(&path)?;
   let name=item.file_name();let name=name.to_str().ok_or_else(||io::Error::other("Invalid media name"))?;
   if name.is_empty()||name.starts_with('.')||name.ends_with('.')||!name.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-.".contains(&b)){return Err(io::Error::other("Unsafe media name"));}
   if meta.file_type().is_symlink()||!fs::canonicalize(&path)?.starts_with(root){return Err(io::Error::other("Unsafe extracted media"));}
   if meta.is_dir(){walk(root,&path,depth+1,total,count,out)?;continue;}
   if !meta.is_file()||meta.len()>4*1024*1024||out.len()>=128{return Err(io::Error::other("Media limit"));}
   let mut bytes=Vec::new();fs::File::open(&path)?.take(4*1024*1024+1).read_to_end(&mut bytes)?;
   *total+=bytes.len();
   if bytes.len()>4*1024*1024||*total>16*1024*1024{return Err(io::Error::other("Media byte limit"));}
   let extension=path.extension().and_then(|s|s.to_str()).unwrap_or("").to_ascii_lowercase();
   let valid=match extension.as_str(){"png"=>bytes.starts_with(b"\x89PNG\r\n\x1a\n"),"jpg"|"jpeg"=>bytes.starts_with(b"\xff\xd8\xff"),"gif"=>bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a"),_=>false};
   if !valid{return Err(io::Error::other("Unsupported or mismatched media type"));}
   policyloop_format::raster::validate_container(&bytes).map_err(io::Error::other)?;
   let relative=path.strip_prefix(root).map_err(io::Error::other)?.to_str().ok_or_else(||io::Error::other("Invalid media path"))?.replace('\\',"/");
   if out.iter().any(|a|a.path.eq_ignore_ascii_case(&relative)){return Err(io::Error::other("Media case collision"));}
   out.push(ExtractedAsset{path:relative,hash:Sha256::digest(&bytes).into(),bytes});
  }
  Ok(())
 }
 let mut out=Vec::new();walk(&root,&root,0,&mut 0,&mut 0,&mut out)?;out.sort_by(|a,b|a.path.cmp(&b.path));Ok(out)
}
#[cfg(test)]
mod media_tests{
 use super::*;
 #[test]fn rejects_mismatched_media_and_captures_hash(){
  let t=tempfile::tempdir().unwrap();
  std::fs::write(t.path().join("a.png"),b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x01\x00\x00\x00\x01").unwrap();
  assert!(review_extracted_media(t.path()).is_err());
  std::fs::write(t.path().join("b.jpg"),b"not an image").unwrap();
  assert!(review_extracted_media(t.path()).is_err());
 }
}

 /// Require every Markdown image to refer to a captured extracted asset.
 pub fn validate_conversion_images(review:&ConversionReview)->io::Result<()>{
  use pulldown_cmark::{Parser,Event,Tag};
  for event in Parser::new(&review.markdown){
   if let Event::Start(Tag::Image{dest_url,..})=event{
    let path=dest_url.strip_prefix("media/").ok_or_else(||io::Error::other("Image outside extracted media"))?;
    let asset=review.assets.iter().find(|a|a.path==path).ok_or_else(||io::Error::other("Missing extracted image"))?;
    let hash:[u8;32]=Sha256::digest(&asset.bytes).into();
    if hash!=asset.hash{return Err(io::Error::other("Extracted image hash mismatch"));}
    policyloop_format::raster::validate_container(&asset.bytes).map_err(io::Error::other)?;
   }
  }
  Ok(())
 }

 /// Bind acceptance to the exact reviewed conversion, including media bytes.
 pub fn conversion_digest(review:&ConversionReview)->io::Result<[u8;32]>{
  if review.markdown.len()>4*1024*1024||review.assets.len()>128||review.assets.iter().any(|a|a.bytes.len()>4*1024*1024)||review.assets.iter().map(|a|a.bytes.len()).sum::<usize>()>16*1024*1024{return Err(io::Error::other("Conversion review size limit"));}
  validate_conversion_images(review)?;
  Ok(Sha256::digest(serde_json::to_vec(review).map_err(io::Error::other)?).into())
 }
 impl crate::locking::WriterGuard{
  /// Accept reviewed media and return rewritten Markdown for a new draft.
  /// Only simple inline image syntax is accepted; unsupported syntax fails closed.
  pub fn accept_conversion_media(&self,review:&ConversionReview,expected:[u8;32],document:&Path)->io::Result<String>{
   use pulldown_cmark::{Parser,Event,Tag};
   if conversion_digest(review)?!=expected{return Err(io::Error::other("Conversion review changed"));}
   if document.extension().and_then(|s|s.to_str())!=Some("md")||document.components().any(|c|!matches!(c,std::path::Component::Normal(_))){return Err(io::Error::other("Invalid draft path"));}
   let mut edits=Vec::new();
   for (event,range) in Parser::new(&review.markdown).into_offset_iter(){
    if let Event::Start(Tag::Image{dest_url,..})=event{
     let raw=&review.markdown[range.clone()];
     let path=dest_url.strip_prefix("media/").ok_or_else(||io::Error::other("Invalid media reference"))?;
     let asset=review.assets.iter().find(|a|a.path==path).ok_or_else(||io::Error::other("Missing media"))?;
     let plain=format!("]({})",dest_url);let angled=format!("](<{}>)",dest_url);
     let (start,end)=if raw.ends_with(&plain){let start=range.end-plain.len()+2;(start,start+dest_url.len())}else if raw.ends_with(&angled){let start=range.end-angled.len()+3;(start,start+dest_url.len())}else{
      // Canonical titled inline images: preserve the title and alt text.
      let marker=format!("]({} ",dest_url);
      let pos=raw.find(&marker).ok_or_else(||io::Error::other("Unsupported image syntax; manual review required"))?;
      if raw.matches(&marker).count()!=1||!raw.ends_with(')'){return Err(io::Error::other("Ambiguous image syntax"));}
      let start=range.start+pos+2;(start,start+dest_url.len())
     };
     if !raw.starts_with("!["){return Err(io::Error::other("Ambiguous image syntax"));}
     edits.push((start,end,asset));
    }
   }
   let mut markdown=review.markdown.clone();
   for (start,end,asset) in edits.into_iter().rev(){
    let stored=self.import_asset(&asset.bytes)?;
    let name=stored.file_name().and_then(|s|s.to_str()).ok_or_else(||io::Error::other("Invalid stored asset"))?;
    markdown.replace_range(start..end,&format!("{}assets/{name}","../".repeat(document.components().count())));
   }
   Ok(markdown)
  }
 }

impl crate::locking::WriterGuard{
 /// Create a new managed draft from an explicitly accepted conversion.
 /// Metadata is supplied separately; converted text cannot supply authority.
 pub fn accept_conversion_draft(&self,review:&ConversionReview,expected:[u8;32],document:&Path,metadata:&std::collections::BTreeMap<String,String>)->io::Result<crate::documents::DocumentSnapshot>{
  if conversion_digest(review)?!=expected{return Err(io::Error::other("Conversion review changed"));}
  if metadata.len()>64||metadata.iter().any(|(k,v)|k.is_empty()||k.len()>80||!k.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')||v.len()>4096||v.chars().any(char::is_control)){return Err(io::Error::other("Invalid import metadata"));}
  if review.markdown.trim_start().starts_with("---"){return Err(io::Error::other("Converted front matter requires manual reconciliation"));}
  let yaml=serde_yaml::to_string(metadata).map_err(io::Error::other)?;
  let prefix=format!("---\n{}---\n\n",yaml);
  self.validate_managed_document(document,&format!("{prefix}{}",review.markdown),false)?;
  let body=self.accept_conversion_media(review,expected,document)?;
  self.create_managed_document(document,&format!("{prefix}{body}"))
 }
}
#[cfg(test)]
mod acceptance_tests{
 use super::*;
 #[test]fn creates_new_draft_only_after_digest_acceptance(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();
  let g=crate::locking::WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  let review=review_conversion(b"PK\x03\x04synthetic",b"Imported body").unwrap();
  let metadata=std::collections::BTreeMap::from([("id".into(),"P001".into()),("title".into(),"Imported".into()),("collection".into(),"policies".into())]);
  let path=Path::new("imported.md");
  assert!(g.accept_conversion_draft(&review,[0;32],path,&metadata).is_err());
  let digest=conversion_digest(&review).unwrap();
  let saved=g.accept_conversion_draft(&review,digest,path,&metadata).unwrap();
  assert!(saved.text.contains("Imported body"));
  assert!(g.accept_conversion_draft(&review,digest,path,&metadata).is_err());
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
}

 /// Bounded ZIP central-directory preflight, not XML or decompression validation.
 pub fn validate_docx_directory(bytes:&[u8])->io::Result<()>{
  let invalid=||io::Error::other("Invalid DOCX ZIP directory");
  if bytes.len()<22||bytes.len()>32*1024*1024{return Err(invalid());}
  let u16at=|p:usize|->io::Result<u16>{Ok(u16::from_le_bytes(bytes.get(p..p+2).ok_or_else(invalid)?.try_into().map_err(|_|invalid())?))};
  let u32at=|p:usize|->io::Result<u32>{Ok(u32::from_le_bytes(bytes.get(p..p+4).ok_or_else(invalid)?.try_into().map_err(|_|invalid())?))};
  let end=(bytes.len().saturating_sub(65557)..=bytes.len()-22).rev().find(|&p|bytes.get(p..p+4)==Some(b"PK\x05\x06")&&u16at(p+20).ok().map(|n|p+22+n as usize)==Some(bytes.len())).ok_or_else(invalid)?;
  let count=u16at(end+10)? as usize;
  if u16at(end+4)?!=0||u16at(end+6)?!=0||u16at(end+8)? as usize!=count||count==0||count>4096{return Err(invalid());}
  let mut p=u32at(end+16)? as usize;let size=u32at(end+12)? as usize;
  if p.checked_add(size)!=Some(end){return Err(invalid());}
  let mut names=std::collections::BTreeSet::new();let mut total=0u64;let mut ranges=Vec::new();let directory_start=p;
  for _ in 0..count{
   if p+46>end||bytes.get(p..p+4)!=Some(b"PK\x01\x02"){return Err(invalid());}
   let flags=u16at(p+8)?;let method=u16at(p+10)?;
   if flags&1!=0||!matches!(method,0|8)||u16at(p+34)?!=0{return Err(invalid());}
   let compressed=u32at(p+20)? as usize;let expanded=u32at(p+24)? as u64;
   total+=expanded;if total>128*1024*1024||expanded>32*1024*1024||compressed>bytes.len(){return Err(invalid());}
   let n=u16at(p+28)? as usize;let extra=u16at(p+30)? as usize;let comment=u16at(p+32)? as usize;
   let next=p+46+n+extra+comment;if next>end{return Err(invalid());}
   let name=std::str::from_utf8(&bytes[p+46..p+46+n]).map_err(io::Error::other)?;
   if name.is_empty()||name.contains('\\')||name.contains(':')||name.chars().any(char::is_control)||name.trim_end_matches('/').split('/').any(|x|x.is_empty()||x=="."||x=="..")||!names.insert(name.to_ascii_lowercase()){return Err(invalid());}
   let local=u32at(p+42)? as usize;if local>=p||bytes.get(local..local+4)!=Some(b"PK\x03\x04"){return Err(invalid());}
   if local+30>directory_start||u16at(local+6)?!=flags||u16at(local+8)?!=method{return Err(invalid());}
   let ln=u16at(local+26)? as usize;let le=u16at(local+28)? as usize;
   let start=local.checked_add(30+ln+le).ok_or_else(invalid)?;
   let finish=start.checked_add(compressed).ok_or_else(invalid)?;
   if finish>directory_start||bytes.get(local+30..local+30+ln)!=Some(name.as_bytes()){return Err(invalid());}
   if flags&8==0&&(u32at(local+14)?!=u32at(p+16)?||u32at(local+18)? as usize!=compressed||u32at(local+22)? as u64!=expanded){return Err(invalid());}
   if method==0&&compressed as u64!=expanded{return Err(invalid());}
   if ranges.iter().any(|&(a,b)|local<b&&a<finish){return Err(invalid());}ranges.push((local,finish));
   p=next;
  }
  if p!=end||!names.contains("[content_types].xml")||!names.contains("word/document.xml")||!names.contains("_rels/.rels"){return Err(invalid());}Ok(())
 }
