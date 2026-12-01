//! Local CLI. Explicit first-time approved HTML publication only.
use policyloop_core::{workspace::Workspace,locking::WriterGuard,register,backup,automation::{Trigger,RunOutcome}};
use std::{io::{self,Write},path::PathBuf};
fn run(args:Vec<std::ffi::OsString>,out:&mut impl Write)->io::Result<()>{
 let command=args.first().and_then(|a|a.to_str()).ok_or_else(||io::Error::other("Usage: policyloop <validate|register|reminders|backup|verify-backup|restore|automation-plan|automation-run|build-preview|publish-new|publish-resume|publish-inspect|automation-inspect|build-approved-pdf|convert-docx|publish-ready-renderer|publish-new-renderer|publish-resume-renderer|publish-replacement-check|publish-replacement-reserve|publish-replacement-execute|publish-replacement-inspect|publish-restore-missing|build-draft-pdf|template-default|template-create|theme-list|publication-impact|current-impact|published-reviews|published-reminders|metadata-diagnostics|custom-template-create|custom-draft> ..."))?;
 let count=match command{"validate"|"register"|"theme-list"|"publication-impact"|"current-impact"=>3,"published-reviews"|"published-reminders"|"metadata-diagnostics"|"template-default"|"reminders"|"backup"|"restore"|"publish-new"|"publish-resume"|"publish-inspect"|"publish-replacement-inspect"=>4,"automation-inspect"|"publish-ready-renderer"|"publish-new-renderer"|"publish-resume-renderer"|"publish-replacement-execute"=>5,"publish-replacement-check"|"publish-replacement-reserve"|"publish-restore-missing"=>6,"verify-backup"=>2,"automation-plan"=>5,"automation-run"|"build-approved-pdf"=>7,"convert-docx"=>3,"build-preview"|"build-draft-pdf"=>6,"template-create"=>7,"custom-template-create"=>5,"custom-draft"=>8,_=>return Err(io::Error::other("Unsupported command"))};
 if args.len()!=count{return Err(io::Error::other("Incorrect argument count"));}
 if command=="convert-docx"{
  use std::io::Read;
  let path=PathBuf::from(&args[1]);let meta=std::fs::symlink_metadata(&path)?;
  if !meta.is_file()||meta.file_type().is_symlink()||meta.len()>32*1024*1024{return Err(io::Error::other("Invalid DOCX input"));}
  let mut bytes=Vec::new();std::fs::File::open(path)?.take(32*1024*1024+1).read_to_end(&mut bytes)?;
  let review=policyloop_core::import::convert_docx(&bytes,&PathBuf::from(&args[2]))?;
  serde_json::to_writer_pretty(&mut *out,&review).map_err(io::Error::other)?;writeln!(out)?;return Ok(());
 }
 if command=="verify-backup"{
  let root=PathBuf::from(&args[1]);let manifest=backup::BackupManifest::load(&root)?;manifest.verify_complete(&root)?;
  writeln!(out,"Verified {} files",manifest.entries.len())?;return Ok(());
 }
 if command=="restore"{
  backup::restore_backup(&PathBuf::from(&args[1]),&PathBuf::from(&args[2]),&PathBuf::from(&args[3]))?;
  writeln!(out,"Restored new private workspace")?;return Ok(());
 }
 let workspace=Workspace::open(&PathBuf::from(&args[1]),&PathBuf::from(&args[2]))?;
 let guard=WriterGuard::acquire(&workspace)?;
 if matches!(command,"current-impact"|"published-reviews"|"published-reminders"|"metadata-diagnostics"){
  match command{
   "current-impact"=>serde_json::to_writer_pretty(&mut *out,&guard.current_publication_impact()?),
   "published-reviews"=>serde_json::to_writer_pretty(&mut *out,&guard.published_review_dashboard(args[3].to_str().ok_or_else(||io::Error::other("Invalid date"))?)?),
   "published-reminders"=>serde_json::to_writer_pretty(&mut *out,&guard.published_review_reminders(args[3].to_str().ok_or_else(||io::Error::other("Invalid date"))?)?),
   _=>serde_json::to_writer_pretty(&mut *out,&guard.document_metadata_diagnostics(&PathBuf::from(&args[3]))?)
  }.map_err(io::Error::other)?;writeln!(out)?;return Ok(());
 }
 if command=="custom-template-create"{
  use std::io::Read;let mut bytes=Vec::new();std::fs::File::open(PathBuf::from(&args[4]))?.take(2*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>2*1024*1024{return Err(io::Error::other("Template size limit"));}
  let template=serde_json::from_slice(&bytes).map_err(io::Error::other)?;guard.create_custom_template(args[3].to_str().ok_or_else(||io::Error::other("Invalid template ID"))?,&template)?;writeln!(out,"Template created")?;return Ok(());
 }
 if command=="custom-draft"{let arg=|i:usize|args[i].to_str().ok_or_else(||io::Error::other("Invalid draft argument"));guard.create_custom_draft(&PathBuf::from(&args[3]),arg(4)?,arg(5)?,arg(6)?,arg(7)?,&Default::default())?;writeln!(out,"Draft created")?;return Ok(());}
 if command=="theme-list"{serde_json::to_writer_pretty(&mut *out,&guard.load_themes()?).map_err(io::Error::other)?;writeln!(out)?;return Ok(());}
 if command=="publication-impact"{serde_json::to_writer_pretty(&mut *out,&guard.workspace_publication_impact()?).map_err(io::Error::other)?;writeln!(out)?;return Ok(());}
 if command=="template-default"{let collection=args[3].to_str().ok_or_else(||io::Error::other("Invalid collection"))?;writeln!(out,"{}",guard.template_default(collection)?.map(|t|t.key()).unwrap_or("none"))?;return Ok(());}
 if command=="template-create"{let arg=|i:usize|args[i].to_str().ok_or_else(||io::Error::other("Invalid template argument"));guard.create_default_template_draft(&PathBuf::from(&args[3]),arg(4)?,arg(5)?,arg(6)?,&Default::default())?;writeln!(out,"Draft created")?;return Ok(());}
 if command=="build-draft-pdf"{let theme=args[4].to_str().ok_or_else(||io::Error::other("Invalid theme"))?;out.write_all(&guard.compile_draft_pdf(&PathBuf::from(&args[3]),theme,&PathBuf::from(&args[5]))?)?;return Ok(());}
 if command=="backup"{
  let manifest=guard.export_backup(&PathBuf::from(&args[3]),&workspace.roots.output)?;
  writeln!(out,"Exported {} files",manifest.entries.len())?;return Ok(());
 }
 if matches!(command,"automation-plan"|"automation-run"){
  let arg=|i:usize|args[i].to_str().ok_or_else(||io::Error::other("Invalid automation argument"));
  let id=arg(3)?;
  let trigger=match arg(4)?{"manual"=>Trigger::Manual,"review_due"=>Trigger::ReviewDue,_=>return Err(io::Error::other("Invalid trigger"))};
  if command=="automation-plan"{
   let config=guard.load_automation(id)?;
   serde_json::to_writer_pretty(&mut *out,&config.dry_run(trigger)?).map_err(io::Error::other)?;writeln!(out)?;
  }else{
   let outcome=guard.execute_builtin_automation(id,arg(5)?,trigger,arg(6)?)?;
   if outcome!=RunOutcome::Succeeded{return Err(io::Error::other("Automation failed; inspect private run records"));}
   writeln!(out,"Automation succeeded")?;
  }
  return Ok(());
 }
 if command=="publish-replacement-inspect"{
  let id=args[3].to_str().ok_or_else(||io::Error::other("Invalid transaction ID"))?;
  serde_json::to_writer_pretty(&mut *out,&guard.inspect_publication_replacement(id)?).map_err(io::Error::other)?;writeln!(out)?;return Ok(());
 }
 if matches!(command,"publish-replacement-reserve"|"publish-replacement-execute"|"publish-restore-missing"){
  let id=args[3].to_str().ok_or_else(||io::Error::other("Invalid transaction ID"))?;
  if command=="publish-replacement-execute"{guard.execute_publication_replacement(id,Some(&PathBuf::from(&args[4])))?;}
  else{
   let value=args[4].to_str().ok_or_else(||io::Error::other("Invalid argument"))?;
   let renderer=PathBuf::from(&args[5]);
   if command=="publish-replacement-reserve"{guard.reserve_publication_replacement(id,value,Some(&renderer))?;}
   else{guard.restore_missing_committed_artifact(id,value,Some(&renderer))?;}
  }
  writeln!(out,"Operation succeeded")?;return Ok(());
 }
 if matches!(command,"publish-ready-renderer"|"publish-new-renderer"|"publish-resume-renderer"|"publish-replacement-check"){
  let id=args[3].to_str().ok_or_else(||io::Error::other("Invalid transaction ID"))?;
  if command=="publish-replacement-check"{
   let next=args[4].to_str().ok_or_else(||io::Error::other("Invalid replacement ID"))?;
   guard.validate_publication_replacement(id,next,Some(&PathBuf::from(&args[5])))?;
  }else{
   let renderer=PathBuf::from(&args[4]);
   match command{
    "publish-ready-renderer"=>guard.mark_publication_ready_with_renderer(id,Some(&renderer))?,
    "publish-new-renderer"=>guard.commit_new_publication(id,Some(&renderer))?,
    "publish-resume-renderer"=>guard.resume_new_publication(id,Some(&renderer))?,
    _=>unreachable!()
   }
  }
  writeln!(out,"Operation succeeded")?;return Ok(());
 }
 if matches!(command,"publish-new"|"publish-resume"|"publish-inspect"){
  let id=args[3].to_str().ok_or_else(||io::Error::other("Invalid transaction ID"))?;
  match command{
   "publish-new"=>{guard.commit_new_html_publication(id)?;writeln!(out,"Publication committed")?;},
   "publish-resume"=>{guard.resume_new_html_publication(id)?;writeln!(out,"Publication recovered")?;},
   "publish-inspect"=>{serde_json::to_writer_pretty(&mut *out,&guard.inspect_staff_publication(id)?).map_err(io::Error::other)?;writeln!(out)?;},
   _=>unreachable!()
  }
  return Ok(());
 }
 if command=="automation-inspect"{
  let id=args[3].to_str().ok_or_else(||io::Error::other("Invalid automation ID"))?;
  let key=args[4].to_str().ok_or_else(||io::Error::other("Invalid run key"))?;
  serde_json::to_writer_pretty(&mut *out,&guard.inspect_automation_run(id,key)?).map_err(io::Error::other)?;writeln!(out)?;return Ok(());
 }
 if command=="build-approved-pdf"{
  let id=args[3].to_str().ok_or_else(||io::Error::other("Invalid document ID"))?;
  let revision=args[4].to_str().and_then(|s|s.parse::<u64>().ok()).filter(|n|*n>0).ok_or_else(||io::Error::other("Invalid revision"))?;
  let theme=args[5].to_str().ok_or_else(||io::Error::other("Invalid theme"))?;
  let bytes=guard.compile_approved_pdf(id,revision,theme,&PathBuf::from(&args[6]))?;
  out.write_all(&bytes)?;return Ok(());
 }
 if command=="build-preview"{
  let theme=args[4].to_str().ok_or_else(||io::Error::other("Invalid theme"))?;
  let preview=guard.preview_document(&PathBuf::from(&args[3]),theme)?;
  match args[5].to_str(){
   Some("html")=>out.write_all(preview.html.as_bytes())?,
   Some("typst")=>out.write_all(preview.typst.as_bytes())?,
   _=>return Err(io::Error::other("Unsupported preview format"))
  }
  return Ok(());
 }
 let entries=guard.list_documents()?;
 match command{
  "validate"=>{
   guard.list_collections()?;
   for entry in &entries{
    let snapshot=guard.read_document(&entry.path)?;
    guard.validate_managed_document(&entry.path,&snapshot.text,true)?;
   }
   writeln!(out,"Validated {} documents",entries.len())?;
  },
  "register"=>out.write_all(register::csv(&entries).as_bytes())?,
  "reminders"=>{
   let today=args[3].to_str().ok_or_else(||io::Error::other("Invalid date"))?;
   serde_json::to_writer_pretty(&mut *out,&guard.review_reminders(today)?).map_err(io::Error::other)?;
   writeln!(out)?;
  },
  _=>unreachable!(),
 }
 Ok(())
}
fn main()->std::process::ExitCode{
 match run(std::env::args_os().skip(1).collect(),&mut io::stdout().lock()){
  Ok(())=>std::process::ExitCode::SUCCESS,
  Err(e)=>{eprintln!("PolicyLoop: {e}");std::process::ExitCode::FAILURE}
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn rejects_unknown_commands_and_missing_arguments(){
  assert!(run(vec![],&mut Vec::new()).is_err());
  assert!(run(vec!["publish".into(),"private".into(),"staff".into()],&mut Vec::new()).is_err());
 }
 #[test]fn backup_verify_restore_commands(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");let b=t.path().join("backup");let d=t.path().join("restored");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();Workspace::initialise(&s,&o,"Test").unwrap();
  let mut out=Vec::new();
  run(vec!["backup".into(),s.into_os_string(),o.clone().into_os_string(),b.clone().into_os_string()],&mut out).unwrap();
  run(vec!["verify-backup".into(),b.clone().into_os_string()],&mut out).unwrap();
  run(vec!["restore".into(),b.into_os_string(),d.clone().into_os_string(),o.into_os_string()],&mut out).unwrap();
  assert!(d.join("workspace.yaml").is_file());
 }
 #[test]fn validates_empty_workspace_and_exports_register(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();Workspace::initialise(&s,&o,"Test").unwrap();
  let args=|cmd:&str|vec![cmd.into(),s.clone().into_os_string(),o.clone().into_os_string()];
  let mut out=Vec::new();run(args("validate"),&mut out).unwrap();assert_eq!(out,b"Validated 0 documents\n");
  out.clear();run(args("register"),&mut out).unwrap();assert!(out.starts_with(b"ID,Title,Path"));
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
}
