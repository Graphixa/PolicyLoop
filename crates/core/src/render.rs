//! Private draft previews. Rendering is not approval or publication.
use crate::{locking::WriterGuard,theme::resolve_theme};
use policyloop_format::{presentation::Presentation,rich};
use std::{io,path::Path};
#[derive(Debug,serde::Serialize)]
pub struct Preview{pub source_hash:[u8;32],pub html:String,pub typst:String}
impl WriterGuard{
 pub fn preview_document(&self,path:&Path,theme:&str)->io::Result<Preview>{
  let snapshot=self.read_document(path)?;
  let source_path=format!("content/{}",path.to_str().ok_or_else(||io::Error::other("Invalid source path"))?.replace('\\',"/"));
  let pins=self.discover_dependency_snapshot(&source_path,&snapshot.text)?;
  self.render_snapshot_with_pins(&snapshot.text,snapshot.hash,theme,&source_path,&pins)
 }
 /// Render captured approved bytes, never the working document.
 pub fn preview_approved(&self,id:&str,number:u64,theme:&str)->io::Result<Preview>{
  let (candidate,_)=self.approved_snapshot(id,number)?;
  self.render_snapshot_with_pins(&candidate.source,candidate.hash,theme,&candidate.source_path,&candidate.dependencies)
 }
 fn render_snapshot_with_pins(&self,source:&str,source_hash:[u8;32],theme:&str,source_path:&str,pins:&[crate::dependencies::PinnedDependency])->io::Result<Preview>{
  let (doc,assets)=prepare_render_source(source_path,source,pins)?;
  let mut themes=self.load_themes()?;
  if theme=="default"&&!themes.contains_key("default"){
   themes.insert("default".into(),crate::theme::Theme{
    schema_version:1,
    extends:None,
    tokens:crate::theme::ThemeTokens{
     brand:Some("PolicyLoop".into()),
     accent:Some("#245b59".into()),
     body_size:Some(11),
     heading_size:Some(18),
     ..Default::default()
    },
   });
  }
  let tokens=resolve_theme(theme,&themes)?;
  let settings=Presentation{
   brand:tokens.brand.ok_or_else(||io::Error::other("Missing brand"))?,
   accent:tokens.accent.ok_or_else(||io::Error::other("Missing accent"))?,
   body_size:tokens.body_size.ok_or_else(||io::Error::other("Missing body size"))?,
   heading_size:tokens.heading_size.ok_or_else(||io::Error::other("Missing heading size"))?,
   alert_accents:tokens.alert_accents,
   container_accents:tokens.container_accents,
   boxes:tokens.boxes,
  };
  Ok(Preview{source_hash,html:policyloop_format::html::render_with_assets(&doc,&settings,&assets).map_err(io::Error::other)?,typst:policyloop_format::typst::render_with_assets(&doc,&settings,&assets).map_err(io::Error::other)?})
 }
}
/// Parse and resolve the same captured bytes for preview, approval and publication.
/// No workspace reads occur here: working previews capture first; approved output uses durable pins.
pub(crate) fn prepare_render_source(source_path:&str,source:&str,pins:&[crate::dependencies::PinnedDependency])->io::Result<(rich::RichDocument,std::collections::BTreeMap<String,Vec<u8>>)>{
 let title=crate::library::metadata_field(source,"title").ok_or_else(||io::Error::other("Missing title"))?;
 let mut lines=source.split_inclusive('\n');
 if lines.next().map(str::trim_end)!=Some("---"){return Err(io::Error::other("Missing frontmatter"));}
 let mut closed=false;
 for line in lines.by_ref(){if line.trim_end()=="---"{closed=true;break;}}
 if !closed{return Err(io::Error::other("Unclosed frontmatter"));}
 let body:String=lines.collect();
 let (body,assets)=crate::dependencies::expand_pinned_render_source(source_path,&body,pins)?;
 for bytes in assets.values(){policyloop_format::raster::validate_container(bytes).map_err(io::Error::other)?;}
 let doc=rich::parse(&title,&body).map_err(io::Error::other)?;
 Ok((doc,assets))
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn preview_preserves_source_and_staff_folder(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  let theme=crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: Example\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18").unwrap();
  g.create_theme("base",theme).unwrap();
  let path=Path::new("a.md");let source="---\ntitle: Example\n---\n\n**Text**";
  let saved=g.create_document(path,source).unwrap();
  let preview=g.preview_document(path,"base").unwrap();
  assert_eq!(preview.source_hash,saved.hash);assert!(preview.html.contains("<strong>Text</strong>"));
  assert_eq!(g.read_document(path).unwrap().text,source);assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
 #[test]fn preview_uses_builtin_default_theme_without_mutating_workspace(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  let path=Path::new("a.md");let source="---\ntitle: Example\n---\n\n**Text**";
  g.create_document(path,source).unwrap();
  let preview=g.preview_document(path,"default").unwrap();
  assert!(preview.html.contains("<strong>Text</strong>"));
  assert!(g.load_themes().unwrap().is_empty());
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
  assert!(g.preview_document(path,"missing-custom").is_err());
 }
}

impl WriterGuard{
 /// Compile generated approved Typst source in an isolated temporary directory.
 /// Pins PDF creation time to the immutable approval timestamp so repeated
 /// compilations of the same approved revision yield identical bytes (ADR-016).
 /// The explicitly configured executable must be trusted.
 pub fn compile_approved_pdf(&self,id:&str,number:u64,theme:&str,executable:&Path)->io::Result<Vec<u8>>{
  let (candidate,approval)=self.approved_snapshot(id,number)?;
  let preview=self.render_snapshot_with_pins(&candidate.source,candidate.hash,theme,&candidate.source_path,&candidate.dependencies)?;
  compile_preview_pdf(&preview,executable,Some(approval.approved_at_unix))
 }
 pub fn compile_draft_pdf(&self,path:&Path,theme:&str,executable:&Path)->io::Result<Vec<u8>>{
  let preview=self.preview_document(path,theme)?;compile_preview_pdf(&preview,executable,None)
 }
}
fn typst_compile_args(dir:&Path,creation_timestamp:Option<u64>)->Vec<std::ffi::OsString>{
 let mut args:Vec<std::ffi::OsString>=vec!["compile".into(),"--root".into(),dir.as_os_str().into(),"--ignore-system-fonts".into()];
 if let Some(ts)=creation_timestamp{args.push("--creation-timestamp".into());args.push(ts.to_string().into());}
 args.push("document.typ".into());args.push("document.pdf".into());
 args
}
fn compile_preview_pdf(preview:&Preview,executable:&Path,creation_timestamp:Option<u64>)->io::Result<Vec<u8>>{
  let temp=tempfile::tempdir()?;
  let dir=std::fs::canonicalize(temp.path())?;
  std::fs::write(dir.join("document.typ"),preview.typst.as_bytes())?;
  let output=dir.join("document.pdf");
  let args=typst_compile_args(&dir,creation_timestamp);
  let bytes=crate::converter::run(executable,&dir,&args,&output,64*1024*1024)?;
  if !valid_pdf_envelope(&bytes){return Err(io::Error::other("Invalid PDF output"));}
  Ok(bytes)
}

fn valid_pdf_envelope(bytes:&[u8])->bool{
 bytes.len()>=16&&bytes.starts_with(b"%PDF-")&&bytes.iter().rposition(|b|!b.is_ascii_whitespace()).is_some_and(|end|bytes[..=end].ends_with(b"%%EOF"))
}
#[cfg(test)]mod pdf_envelope_tests{
 use super::*;
 #[test]fn rejects_truncated_output(){assert!(!valid_pdf_envelope(b"%PDF-1.7\ntruncated"));assert!(valid_pdf_envelope(b"%PDF-1.7\nbody\n%%EOF\n"));}
 #[test]fn typst_args_include_creation_timestamp_only_when_pinned(){
  let dir=Path::new("tmp");
  let pinned=typst_compile_args(dir,Some(1_700_000_000));
  assert!(pinned.windows(2).any(|w|w[0]=="--creation-timestamp"&&w[1]=="1700000000"));
  let unpinned=typst_compile_args(dir,None);
  assert!(!unpinned.iter().any(|a|a=="--creation-timestamp"));
 }
}

#[cfg(test)]
pub(crate) fn pinned_typst_executable()->Option<std::path::PathBuf>{
 const PINNED_VERSION:&str="0.13.1";
 let mut candidates:Vec<(std::path::PathBuf,bool)>=Vec::new();
 if let Ok(path)=std::env::var("POLICYLOOP_TYPST"){
  if !path.trim().is_empty(){candidates.push((std::path::PathBuf::from(path),false));}
 }
 candidates.push((std::path::PathBuf::from(r"C:\Program Files\PolicyLoop\renderer\typst.exe"),false));
 if let Some(paths)=std::env::var_os("PATH"){
  let exe_name=if cfg!(windows){"typst.exe"}else{"typst"};
  for dir in std::env::split_paths(&paths){candidates.push((dir.join(exe_name),true));}
 }
 for (candidate,allow_symlink_wrapper) in candidates{
  let Ok(meta)=std::fs::symlink_metadata(&candidate) else{continue;};
  if !allow_symlink_wrapper&&(!meta.is_file()||meta.file_type().is_symlink()){continue;}
  let Ok(canonical)=std::fs::canonicalize(&candidate) else{continue;};
  let Ok(canon_meta)=std::fs::symlink_metadata(&canonical) else{continue;};
  if !canon_meta.is_file()||canon_meta.file_type().is_symlink(){continue;}
  let Ok(output)=std::process::Command::new(&canonical).arg("--version").output() else{continue;};
  if !output.status.success(){continue;}
  let version=String::from_utf8_lossy(&output.stdout);
  if version.split_whitespace().any(|token|token==PINNED_VERSION){return Some(canonical);}
  eprintln!("skipping Typst candidate {} ({}): expected pinned version {PINNED_VERSION}",canonical.display(),version.trim());
 }
 None
}

#[cfg(test)]
mod draft_pdf_runtime_tests {
 use super::*;
 use std::path::Path;
 #[test]
 fn compiles_happy_path_draft_pdf_when_typst_available(){
  let Some(executable)=pinned_typst_executable() else {eprintln!("skipping: pinned Typst 0.13.1 not available");return;};
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  g.create_theme("base",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: PolicyLoop\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18").unwrap()).unwrap();
  let path=Path::new("policy.md");
  let source="---\ntitle: Example policy\n---\n\n## Purpose\n\n**Approved** text with *emphasis* and [site](https://example.com).\n";
  g.create_document(path,source).unwrap();
  let pdf=g.compile_draft_pdf(path,"base",&executable).unwrap();
  assert!(valid_pdf_envelope(&pdf));
  assert!(pdf.len()>64);
  assert_eq!(g.read_document(path).unwrap().text,source);
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
 #[test]
 fn approved_pdf_is_deterministic_across_seconds(){
  let Some(executable)=pinned_typst_executable() else {eprintln!("skipping: pinned Typst 0.13.1 not available");return;};
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  g.create_theme("base",crate::theme::Theme::parse("schema_version: 1\ntokens:\n  brand: PolicyLoop\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18").unwrap()).unwrap();
  let path=Path::new("policy.md");
  let source="---\nid: POL-1\ntitle: Example policy\ncollection: policies\n---\n\nApproved **PDF** body.\n";
  let saved=g.create_managed_document(path,source).unwrap();
  g.checkpoint(path,saved.hash,"Initial").unwrap();
  g.request_review("POL-1",1,"Reviewer").unwrap();
  g.capture_approval_candidate(path,1,saved.hash,"Approver").unwrap();
  g.finalise_approval("POL-1",1,g.approval_candidate_digest("POL-1",1).unwrap(),"Approver").unwrap();
  let first=g.compile_approved_pdf("POL-1",1,"base",&executable).unwrap();
  std::thread::sleep(std::time::Duration::from_millis(1100));
  let second=g.compile_approved_pdf("POL-1",1,"base",&executable).unwrap();
  assert_eq!(first,second);
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
}

