//! Optional DOCX conversion review. Never writes authoritative documents.
use std::{io,path::Path};
use sha2::{Digest,Sha256};
#[derive(Debug,serde::Serialize)]
pub struct ConversionReview{pub original_hash:[u8;32],pub markdown:String,pub warnings:Vec<String>}
/// Accept converter output for explicit review; original bytes remain untouched.
pub fn review_conversion(original:&[u8],markdown:&[u8])->io::Result<ConversionReview>{
 if original.len()>32*1024*1024||!original.starts_with(b"PK\x03\x04"){return Err(io::Error::other("Invalid or oversized DOCX container"));}
 if markdown.len()>4*1024*1024{return Err(io::Error::other("Converted Markdown size limit"));}
 let markdown=std::str::from_utf8(markdown).map_err(io::Error::other)?.to_owned();
 if markdown.trim().is_empty()||markdown.contains('\0'){return Err(io::Error::other("Invalid converted Markdown"));}
 Ok(ConversionReview{original_hash:Sha256::digest(original).into(),markdown,warnings:vec![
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
  let temp=tempfile::tempdir()?;let dir=std::fs::canonicalize(temp.path())?;
  let input=dir.join("original.docx");let output=dir.join("converted.md");
  std::fs::write(&input,original)?;
  let args=pandoc_arguments(&input,&output)?;
  let bytes=crate::converter::run(executable,&dir,&args,&output,4*1024*1024)?;
  review_conversion(original,&bytes)
 }
