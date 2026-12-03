#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use policyloop_core::{workspace::Workspace, locking::WriterGuard, library::Entry};
use std::{path::Path, sync::Mutex};
use tauri::Manager;
#[derive(Default)]
struct Session(Mutex<Option<ActiveWorkspace>>);
struct ActiveWorkspace { guard: WriterGuard, cache: policyloop_core::index::LibraryCache, output:std::path::PathBuf, source:std::path::PathBuf, name:String, conversion:Option<policyloop_core::import::ConversionReview> }
impl std::ops::Deref for ActiveWorkspace {
 type Target=WriterGuard;
 fn deref(&self)->&WriterGuard { &self.guard }
}
impl ActiveWorkspace {
 fn open(workspace:&Workspace)->Result<Self,String>{
  let guard=WriterGuard::acquire(workspace).map_err(|e|e.to_string())?;
  let cache=policyloop_core::index::LibraryCache::persistent(&workspace.roots.source).map_err(|e|e.to_string())?;
  Ok(Self{guard,cache,output:workspace.roots.output.clone(),source:workspace.roots.source.clone(),name:workspace.manifest.name.clone(),conversion:None})
 }
}
#[tauri::command]
fn open_workspace(source: String, output: String, state: tauri::State<'_, Session>) -> Result<String, String> {
    let mut session = state.0.lock().map_err(|_| "Session unavailable".to_string())?;
    if session.is_some() { return Err("Close the existing workspace first".into()); }
    let workspace = Workspace::open(Path::new(&source), Path::new(&output)).map_err(|e| e.to_string())?;
    *session = Some(ActiveWorkspace::open(&workspace)?);
    Ok(workspace.manifest.name)
}
#[tauri::command]
fn initialise_workspace(source: String, output: String, name: String, state: tauri::State<'_, Session>) -> Result<String, String> {
    let mut session = state.0.lock().map_err(|_| "Session unavailable".to_string())?;
    if session.is_some() { return Err("Close the existing workspace first".into()); }
    let workspace = Workspace::initialise(Path::new(&source), Path::new(&output), &name).map_err(|e| e.to_string())?;
    *session = Some(ActiveWorkspace::open(&workspace)?);
    Ok(workspace.manifest.name)
}
#[tauri::command]
fn close_workspace(state: tauri::State<'_, Session>) -> Result<(), String> {
    *state.0.lock().map_err(|_| "Session unavailable".to_string())? = None;
    Ok(())
}
#[tauri::command]
fn list_documents(force: Option<bool>, state: tauri::State<'_, Session>) -> Result<Vec<Entry>, String> {
    let mut session=state.0.lock().map_err(|_| "Session unavailable".to_string())?;
    let active=session.as_mut().ok_or("No open workspace".to_string())?;
    active.cache.entries(&active.guard,force.unwrap_or(true)).map_err(|e|e.to_string())
}
#[tauri::command]
fn read_document(path: String, state: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.read_document(Path::new(&path)).map(Snapshot::from).map_err(|e| e.to_string())
}
#[derive(serde::Serialize)]
struct Snapshot { text: String, hash: [u8; 32] }
impl From<policyloop_core::documents::DocumentSnapshot> for Snapshot {
    fn from(value: policyloop_core::documents::DocumentSnapshot) -> Self { Self { text: value.text, hash: value.hash } }
}
#[tauri::command]
fn save_document(path: String, expected: [u8; 32], text: String, state: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.replace_managed_document(Path::new(&path), expected, &text).map(Snapshot::from).map_err(|e| e.to_string())
}
#[tauri::command]
fn create_document(path: String, text: String, state: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.create_managed_document(Path::new(&path), &text).map(Snapshot::from).map_err(|e| e.to_string())
}
#[tauri::command]
fn list_collections(state: tauri::State<'_, Session>) -> Result<Vec<policyloop_core::collections::CollectionEntry>, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.list_collections().map_err(|e|e.to_string())
}
#[tauri::command]
fn create_collection(id: String, schema: policyloop_core::collections::Collection, state: tauri::State<'_, Session>) -> Result<(), String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.create_collection(&id,schema).map_err(|e|e.to_string())
}
#[tauri::command]
fn inspect_recovery(state: tauri::State<'_, Session>) -> Result<Vec<policyloop_core::recovery::RecoveryReport>, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.inspect_recovery().map_err(|e|e.to_string())
}
#[tauri::command]
fn checkpoint_document(path:String,expected:[u8;32],summary:String,state:tauri::State<'_,Session>)->Result<policyloop_core::revisions::Revision,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.checkpoint(Path::new(&path),expected,&summary).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_revisions(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::revisions::Revision>,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.revisions(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn restore_checkpoint(path:String,expected:[u8;32],number:u64,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.restore_checkpoint(Path::new(&path),expected,number).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn request_review(id:String,number:u64,reviewer:String,state:tauri::State<'_,Session>)->Result<policyloop_core::review::ReviewRequest,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.request_review(&id,number,&reviewer).map_err(|e|e.to_string())
}
#[tauri::command]
fn review_request(id:String,number:u64,state:tauri::State<'_,Session>)->Result<Option<policyloop_core::review::ReviewRequest>,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.review_request(&id,number).map_err(|e|e.to_string())
}
#[tauri::command]
fn return_to_draft(id:String,number:u64,reason:String,state:tauri::State<'_,Session>)->Result<policyloop_core::review::ReturnDecision,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.return_to_draft(&id,number,&reason).map_err(|e|e.to_string())
}
#[tauri::command]
fn returned(id:String,number:u64,state:tauri::State<'_,Session>)->Result<bool,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.returned(&id,number).map_err(|e|e.to_string())
}
#[tauri::command]
fn compare_revision(before:String,after:String)->Result<Vec<policyloop_core::comparison::Change>,String>{
 policyloop_core::comparison::compare(&before,&after)
}
#[tauri::command]
fn document_register(state:tauri::State<'_,Session>)->Result<String,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 let entries=session.as_ref().ok_or("No open workspace".to_string())?.list_documents().map_err(|e|e.to_string())?;
 Ok(policyloop_core::register::csv(&entries))
}
#[tauri::command]
fn review_dashboard(today: String, state: tauri::State<'_, Session>) -> Result<Vec<policyloop_core::review_dates::ReviewEntry>, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref()
        .ok_or("No open workspace".to_string())?.review_dashboard(&today).map_err(|e| e.to_string())
}
#[tauri::command]
fn restore_recovery(record:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.restore_recovery(&record,expected).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn rename_document(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.rename_document(Path::new(&from),Path::new(&to),expected).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn resume_rename_document(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.resume_rename_document(Path::new(&from),Path::new(&to),expected).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn import_document_asset(path:String,bytes:Vec<u8>,state:tauri::State<'_,Session>)->Result<String,String>{
 state.0.lock().map_err(|_|"Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.import_document_asset(Path::new(&path),&bytes).map_err(|e|e.to_string())
}
#[tauri::command]
fn metadata_diagnostics(path:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::collections::MetadataDiagnostic>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.document_metadata_diagnostics(Path::new(&path)).map_err(|e|e.to_string())
}
#[tauri::command]
fn published_reviews(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::review_dates::PublishedReviewEntry>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.published_review_dashboard(&today).map_err(|e|e.to_string())
}
#[tauri::command]
fn published_reminders(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::review_dates::PublishedReviewEntry>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.published_review_reminders(&today).map_err(|e|e.to_string())
}
#[tauri::command]
fn current_impact(state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::PublicationImpactReport>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.current_publication_impact().map_err(|e|e.to_string())
}
#[tauri::command]
fn capture_candidate(path:String,number:u64,expected:[u8;32],actor:String,state:tauri::State<'_,Session>)->Result<[u8;32],String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.capture_approval_candidate(Path::new(&path),number,expected,&actor).and_then(|c|g.approval_candidate_digest(&c.id,number)).map_err(|e|e.to_string())
}
#[tauri::command]
fn candidate_digest(id:String,number:u64,state:tauri::State<'_,Session>)->Result<[u8;32],String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.approval_candidate_digest(&id,number).map_err(|e|e.to_string())
}
#[tauri::command]
fn approve_candidate(id:String,number:u64,expected:[u8;32],actor:String,state:tauri::State<'_,Session>)->Result<policyloop_core::approval::FinalApproval,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.finalise_approval(&id,number,expected,&actor).map_err(|e|e.to_string())
}
#[tauri::command]
fn withdraw_candidate(id:String,number:u64,actor:String,reason:String,state:tauri::State<'_,Session>)->Result<policyloop_core::approval::CandidateWithdrawal,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.withdraw_candidate(&id,number,&actor,&reason).map_err(|e|e.to_string())
}
#[tauri::command]
fn supersede_candidate(id:String,number:u64,successor:u64,actor:String,state:tauri::State<'_,Session>)->Result<policyloop_core::approval::CandidateSupersession,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.supersede_candidate(&id,number,successor,&actor).map_err(|e|e.to_string())
}
#[tauri::command]
fn candidate_withdrawal(id:String,number:u64,state:tauri::State<'_,Session>)->Result<Option<policyloop_core::approval::CandidateWithdrawal>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.candidate_withdrawal(&id,number).map_err(|e|e.to_string())
}
#[tauri::command]
fn candidate_supersession(id:String,number:u64,state:tauri::State<'_,Session>)->Result<Option<policyloop_core::approval::CandidateSupersession>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.candidate_supersession(&id,number).map_err(|e|e.to_string())
}
#[tauri::command]
fn approved_snapshot(id:String,number:u64,state:tauri::State<'_,Session>)->Result<(policyloop_core::approval::ApprovalCandidate,policyloop_core::approval::FinalApproval),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.approved_snapshot(&id,number).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_themes(state:tauri::State<'_,Session>)->Result<std::collections::BTreeMap<String,policyloop_core::theme::Theme>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.load_themes().map_err(|e|e.to_string())
}
#[tauri::command]
fn create_theme(id:String,yaml:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 policyloop_core::theme::Theme::parse(&yaml).and_then(|t|g.create_theme(&id,t)).map_err(|e|e.to_string())
}
#[tauri::command]
fn theme_digest(id:String,state:tauri::State<'_,Session>)->Result<[u8;32],String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.theme_digest(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn replace_theme(id:String,expected:[u8;32],yaml:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 policyloop_core::theme::Theme::parse(&yaml).and_then(|t|g.replace_theme(&id,expected,t)).map_err(|e|e.to_string())
}
#[tauri::command]
fn draft_preview(path:String,theme:String,state:tauri::State<'_,Session>)->Result<policyloop_core::render::Preview,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.preview_document(Path::new(&path),&theme).map_err(|e|e.to_string())
}
#[tauri::command]
fn bundled_typst(app:tauri::AppHandle)->Result<String,String>{
 let root=app.path().resource_dir().map_err(|e|e.to_string())?;
 let path=root.join("renderer").join(if cfg!(windows){"typst.exe"}else{"typst"});
 let meta=std::fs::symlink_metadata(&path).map_err(|_|"Bundled Typst is not installed".to_string())?;
 if !meta.is_file()||meta.file_type().is_symlink(){return Err("Invalid bundled renderer".into());}
 let canonical=std::fs::canonicalize(&path).map_err(|e|e.to_string())?;
 if !canonical.starts_with(std::fs::canonicalize(root).map_err(|e|e.to_string())?){return Err("Renderer escapes resource directory".into());}
 let output=std::process::Command::new(&canonical).arg("--version").output().map_err(|e|e.to_string())?;
 if !output.status.success(){return Err("Bundled Typst failed identity check".into());}
 let version=String::from_utf8_lossy(&output.stdout);
 if !version.contains("0.13.1"){return Err(format!("Unexpected bundled Typst version: {}",version.trim()));}
 canonical.into_os_string().into_string().map_err(|_|"Renderer path is not UTF-8".into())
}
#[tauri::command]
fn draft_pdf(path:String,theme:String,executable:String,state:tauri::State<'_,Session>)->Result<Vec<u8>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.compile_draft_pdf(Path::new(&path),&theme,Path::new(&executable)).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_custom_template(id:String,template:policyloop_core::templates::CustomTemplate,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.create_custom_template(&id,&template).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_custom_draft(path:String,template:String,id:String,title:String,collection:String,fields:std::collections::BTreeMap<String,String>,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.create_custom_draft(Path::new(&path),&template,&id,&title,&collection,&fields).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_profile(profile:policyloop_core::publication::OutputProfile,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.create_output_profile(&profile).map_err(|e|e.to_string())
}
#[tauri::command]
fn read_profile(name:String,state:tauri::State<'_,Session>)->Result<policyloop_core::publication::OutputProfile,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.output_profile(&name).map_err(|e|e.to_string())
}
#[tauri::command]
fn replace_profile(expected:policyloop_core::publication::OutputProfile,next:policyloop_core::publication::OutputProfile,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.replace_unused_output_profile(&expected,&next).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_automation(yaml:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 policyloop_core::automation::Automation::parse(&yaml).and_then(|a|g.create_automation(&a)).map_err(|e|e.to_string())
}
#[tauri::command]
fn automation_plan(id:String,trigger:policyloop_core::automation::Trigger,state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.load_automation(&id).and_then(|a|a.dry_run(trigger).map(|v|v.iter().map(|x|format!("{x:?}")).collect())).map_err(|e|e.to_string())
}
#[tauri::command]
fn automation_run(id:String,key:String,trigger:policyloop_core::automation::Trigger,today:String,state:tauri::State<'_,Session>)->Result<policyloop_core::automation::RunOutcome,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.execute_builtin_automation(&id,&key,trigger,&today).map_err(|e|e.to_string())
}
#[tauri::command]
fn automation_inspect(id:String,key:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::automation::AttemptInspection>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.inspect_automation_run(&id,&key).map_err(|e|e.to_string())
}
#[tauri::command]
fn backup_workspace(destination:String,state:tauri::State<'_,Session>)->Result<policyloop_core::backup::BackupManifest,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let active=session.as_ref().ok_or("No open workspace".to_string())?;
 active.guard.export_backup(Path::new(&destination),&active.output).map_err(|e|e.to_string())
}
#[tauri::command]
fn verify_backup(path:String)->Result<usize,String>{
 let root=Path::new(&path);let m=policyloop_core::backup::BackupManifest::load(root).map_err(|e|e.to_string())?;m.verify_complete(root).map_err(|e|e.to_string())?;Ok(m.entries.len())
}
#[tauri::command]
fn restore_backup(backup:String,destination:String,staff:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;if session.is_some(){return Err("Close the workspace before restoring".into());}
 policyloop_core::backup::restore_backup(Path::new(&backup),Path::new(&destination),Path::new(&staff)).map(|_|()).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_prepare(id:String,profile:String,theme:String,selection:Vec<policyloop_core::publication::PublicationSelection>,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<policyloop_core::publication::PublicationJournal,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.prepare_selected_publication(&id,&profile,&theme,&selection,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_plan(id:String,state:tauri::State<'_,Session>)->Result<policyloop_core::publication::PublicationJournal,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.prepared_publication(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_stage_html(id:String,name:String,theme:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.stage_approved_html(&id,&name,&theme).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_stage_pdf(id:String,name:String,theme:String,renderer:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.stage_approved_pdf(&id,&name,&theme,Path::new(&renderer)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_seal(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.seal_publication_stage(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_archive(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.archive_sealed_stage(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_ready(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.mark_publication_ready_with_renderer(&id,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_commit(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.commit_new_publication(&id,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_resume(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.resume_new_publication(&id,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_abort(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.abort_publication(&id).map_err(|e|e.to_string())
}
/// Read-only list of unfinished publication transactions. Recovery uses the existing resume and abort commands.
#[tauri::command]
fn interrupted_publications(state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::InterruptedPublication>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.interrupted_publications().map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_stage_inspect(id:String,state:tauri::State<'_,Session>)->Result<String,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.inspect_publication_stage(&id).map(|s|format!("{s:?}")).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_staff_inspect(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::StaffArtifactInspection>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.inspect_staff_publication(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_rebuild(previous:String,id:String,theme:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.prepare_publication_rebuild(&previous,&id,&theme,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_replacement_check(previous:String,id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.validate_publication_replacement(&previous,&id,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_replacement_reserve(previous:String,id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.reserve_publication_replacement(&previous,&id,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_manifest_changes(previous:String,id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::ManifestChange>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.publication_manifest_changes(&previous,&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_replacement_events(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::ReplacementEvent>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.replacement_events(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_replacement_restore(id:String,name:String,previous:bool,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.restore_missing_replacement_artifact(&id,&name,previous,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_replacement_rollback(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.rollback_publication_replacement(&id,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_replacement_execute(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.execute_publication_replacement(&id,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_replacement_inspect(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::ReplacementInspection>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.inspect_publication_replacement(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn publication_restore_missing(id:String,name:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.restore_missing_committed_artifact(&id,&name,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[derive(serde::Serialize)]
struct ConversionPreview{digest:[u8;32],markdown:String,warnings:Vec<String>,assets:Vec<String>}
#[tauri::command]
fn convert_docx_review(bytes:Vec<u8>,executable:String,state:tauri::State<'_,Session>)->Result<ConversionPreview,String>{
 let mut session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 let active=session.as_mut().ok_or("No open workspace".to_string())?;
 active.conversion=None;
 let review=policyloop_core::import::convert_docx(&bytes,Path::new(&executable)).map_err(|e|e.to_string())?;
 let digest=policyloop_core::import::conversion_digest(&review).map_err(|e|e.to_string())?;
 let preview=ConversionPreview{digest,markdown:review.markdown.clone(),warnings:review.warnings.clone(),assets:review.assets.iter().map(|a|a.path.clone()).collect()};
 active.conversion=Some(review);Ok(preview)
}
#[tauri::command]
fn accept_docx_review(path:String,expected:[u8;32],metadata:std::collections::BTreeMap<String,String>,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 let mut session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 let active=session.as_mut().ok_or("No open workspace".to_string())?;
 let review=active.conversion.as_ref().ok_or("No pending conversion".to_string())?;
 let snapshot=active.guard.accept_conversion_draft(review,expected,Path::new(&path),&metadata).map_err(|e|e.to_string())?;
 active.conversion=None;Ok(Snapshot::from(snapshot))
}
#[tauri::command]
fn discard_docx_review(state:tauri::State<'_,Session>)->Result<(),String>{
 let mut session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 session.as_mut().ok_or("No open workspace".to_string())?.conversion=None;Ok(())
}
#[tauri::command]
fn list_component_paths(state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.list_component_paths().map_err(|e|e.to_string())
}
#[tauri::command]
fn validate_component_reference(path:String,state:tauri::State<'_,Session>)->Result<usize,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 if !g.list_component_paths().map_err(|e|e.to_string())?.contains(&path){return Err("Component not found in workspace".into());}
 g.discover_components(&format!("{{{{include:{path}}}}}")).map(|p|p.len()).map_err(|e|e.to_string())
}
#[tauri::command]
fn component_impact(path:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::dependencies::DependencyImpact>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.dependency_impact(&path).map_err(|e|e.to_string())
}
#[tauri::command]
fn resolve_document_reference(id:String,state:tauri::State<'_,Session>)->Result<policyloop_core::library::DocumentReference,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.resolve_document_reference(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn migration_progress(id:String,state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.migration_progress(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn acknowledge_migration(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.acknowledge_migration(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn linked_move_preview(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<(policyloop_core::documents::LinkedMovePlan,String),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.linked_move_preview(Path::new(&from),Path::new(&to),expected).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_linked_migrations(state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.list_linked_migrations().map_err(|e|e.to_string())
}
#[tauri::command]
fn rollback_linked_move(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.rollback_linked_move(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn resume_linked_move(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.resume_linked_move(&id).map(|_|()).map_err(|e|e.to_string())
}
#[tauri::command]
fn linked_move_digest(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<String,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.linked_move_digest(Path::new(&from),Path::new(&to),expected).map_err(|e|e.to_string())
}
#[tauri::command]
fn reserve_linked_move(id:String,from:String,to:String,expected:[u8;32],preview_digest:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.reserve_linked_move(&id,Path::new(&from),Path::new(&to),expected,&preview_digest).map_err(|e|e.to_string())
}
#[tauri::command]
fn execute_linked_move(id:String,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 let saved=g.execute_linked_move(&id).map_err(|e|e.to_string())?;Ok(Snapshot{text:saved.text,hash:saved.hash})
}
#[tauri::command]
fn inspect_linked_move(id:String,state:tauri::State<'_,Session>)->Result<Vec<(std::path::PathBuf,String)>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.inspect_linked_move(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn linked_move_plan(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<policyloop_core::documents::LinkedMovePlan,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.linked_move_plan(Path::new(&from),Path::new(&to),expected).map_err(|e|e.to_string())
}
#[tauri::command]
fn move_preflight(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<policyloop_core::documents::MovePreflight,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.move_preflight(Path::new(&from),Path::new(&to),expected).map_err(|e|e.to_string())
}
#[tauri::command]
fn move_unlinked_document(id:String,from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;let g=&session.as_ref().ok_or("No open workspace".to_string())?.guard;
 g.journalled_move(&id,Path::new(&from),Path::new(&to),expected).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn custom_default(collection:String,state:tauri::State<'_,Session>)->Result<Option<String>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 session.as_ref().ok_or("No open workspace".to_string())?.guard.custom_template_default(&collection).map_err(|e|e.to_string())
}
#[tauri::command]
fn set_custom_default(collection:String,expected:Option<String>,next:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 session.as_ref().ok_or("No open workspace".to_string())?.guard.set_custom_template_default(&collection,expected.as_deref(),&next).map_err(|e|e.to_string())
}
#[tauri::command]
fn create_default_draft(path:String,id:String,title:String,collection:String,fields:std::collections::BTreeMap<String,String>,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 session.as_ref().ok_or("No open workspace".to_string())?.guard.create_default_template_draft(Path::new(&path),&id,&title,&collection,&fields).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn inspect_move(id:String,state:tauri::State<'_,Session>)->Result<(policyloop_core::documents::MoveRecord,String),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 session.as_ref().ok_or("No open workspace".to_string())?.guard.inspect_move(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_custom_templates(state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 session.as_ref().ok_or("No open workspace".to_string())?.guard.list_custom_templates().map_err(|e|e.to_string())
}
#[tauri::command]
fn clear_custom_default(collection:String,expected:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 session.as_ref().ok_or("No open workspace".to_string())?.guard.clear_custom_template_default(&collection,&expected).map_err(|e|e.to_string())
}
#[tauri::command]
fn custom_template_snapshot(id:String,state:tauri::State<'_,Session>)->Result<(policyloop_core::templates::CustomTemplate,[u8;32]),String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.custom_template_snapshot(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn replace_custom_template(id:String,expected:[u8;32],next:policyloop_core::templates::CustomTemplate,state:tauri::State<'_,Session>)->Result<(),String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.replace_custom_template(&id,expected,&next).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_move_records(state:tauri::State<'_,Session>)->Result<Vec<(String,policyloop_core::documents::MoveRecord,String)>,String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.list_move_records().map_err(|e|e.to_string())
}
#[tauri::command]
fn retry_move(id:String,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.retry_move(&id).map(Snapshot::from).map_err(|e|e.to_string())
}
#[tauri::command]
fn lifecycle_reserve(previous:String,id:String,allow_removal:bool,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.reserve_lifecycle(&previous,&id,allow_removal,renderer.as_deref().map(Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn lifecycle_inspect(id:String,state:tauri::State<'_,Session>)->Result<Vec<(policyloop_core::publication::ManifestChange,String)>,String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.inspect_lifecycle(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn lifecycle_cancel(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.cancel_lifecycle(&id).map_err(|e|e.to_string())
}
#[tauri::command]
fn lifecycle_apply(id:String,rollback:bool,allow_removal:bool,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.apply_lifecycle(&id,rollback,allow_removal,renderer.as_deref().map(std::path::Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn list_profiles(state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::OutputProfile>,String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.list_output_profiles().map_err(|e|e.to_string())
}
#[tauri::command]
fn fork_profile(expected:policyloop_core::publication::OutputProfile,next:policyloop_core::publication::OutputProfile,state:tauri::State<'_,Session>)->Result<(),String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.fork_output_profile(&expected,&next).map_err(|e|e.to_string())
}
#[tauri::command]
fn inspect_builtin_attempts(id:String,key:String,today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::automation::AttemptInspection>,String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.inspect_builtin_attempts(&id,&key,&today).map_err(|e|e.to_string())
}
#[tauri::command]
fn backup_inspection(path:String)->Result<policyloop_core::backup::BackupInspection,String>{policyloop_core::backup::inspect_backup(std::path::Path::new(&path)).map_err(|e|e.to_string())}
#[tauri::command]
fn backup_reconcile(path:String)->Result<(),String>{policyloop_core::backup::reconcile_backup(std::path::Path::new(&path)).map_err(|e|e.to_string())}
#[tauri::command]
fn prepare_profile_migration(previous:String,id:String,profile:String,theme:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<policyloop_core::publication::PublicationJournal,String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 s.as_ref().ok_or("No open workspace".to_string())?.guard.prepare_profile_migration(&previous,&id,&profile,&theme,renderer.as_deref().map(std::path::Path::new)).map_err(|e|e.to_string())
}
#[tauri::command]
fn resume_backup_export(destination:String,state:tauri::State<'_,Session>)->Result<policyloop_core::backup::BackupManifest,String>{
 let s=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 let w=s.as_ref().ok_or("No open workspace".to_string())?;
 w.guard.resume_backup(std::path::Path::new(&destination),&w.output).map_err(|e|e.to_string())
}
#[tauri::command]
fn inspect_restore_target(backup:String,destination:String)->Result<Vec<(String,String)>,String>{
 policyloop_core::backup::inspect_restore(std::path::Path::new(&backup),std::path::Path::new(&destination)).map_err(|e|e.to_string())
}
// ---- Desktop workflow (ADR-015) -------------------------------------------------
fn with_workspace<T>(state:&tauri::State<'_,Session>,action:impl FnOnce(&ActiveWorkspace)->std::io::Result<T>)->Result<T,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 let workspace=session.as_ref().ok_or("No open workspace".to_string())?;
 action(workspace).map_err(|e|e.to_string())
}
#[derive(serde::Serialize)]
struct WorkspaceStatus{name:String,source:String,output:String}
fn display_path(path:&Path)->String{
 let text=path.to_string_lossy().into_owned();
 text.strip_prefix(r"\\?\").map(str::to_owned).unwrap_or(text)
}
#[tauri::command]
fn workspace_status(state:tauri::State<'_,Session>)->Result<Option<WorkspaceStatus>,String>{
 let session=state.0.lock().map_err(|_|"Session unavailable".to_string())?;
 Ok(session.as_ref().map(|w|WorkspaceStatus{name:w.name.clone(),source:display_path(&w.source),output:display_path(&w.output)}))
}
#[tauri::command]
fn document_summaries(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::workflow::DocumentSummary>,String>{
 with_workspace(&state,|w|w.guard.document_summaries(&today))
}
#[tauri::command]
fn send_for_approval(path:String,expected:[u8;32],reviewer:String,state:tauri::State<'_,Session>)->Result<u64,String>{
 with_workspace(&state,|w|w.guard.send_for_approval(Path::new(&path),expected,&reviewer))
}
#[tauri::command]
fn approve_document(path:String,expected:[u8;32],actor:String,state:tauri::State<'_,Session>)->Result<u64,String>{
 with_workspace(&state,|w|w.guard.approve_document(Path::new(&path),expected,&actor))
}
#[tauri::command]
fn return_document_to_draft(path:String,expected:[u8;32],reason:String,state:tauri::State<'_,Session>)->Result<(),String>{
 with_workspace(&state,|w|w.guard.return_document_to_draft(Path::new(&path),expected,&reason))
}
#[tauri::command]
fn publish_document(path:String,expected:[u8;32],options:policyloop_core::workflow::PublishOptions,state:tauri::State<'_,Session>)->Result<policyloop_core::workflow::PublishResult,String>{
 with_workspace(&state,|w|w.guard.publish_document(Path::new(&path),expected,&options))
}
#[tauri::command]
fn create_policy(path:String,id:String,title:String,collection:String,fields:std::collections::BTreeMap<String,String>,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 with_workspace(&state,|w|w.guard.create_policy(Path::new(&path),&id,&title,&collection,&fields).map(Snapshot::from))
}
#[tauri::command]
fn publish_plan(path:String,expected:[u8;32],options:policyloop_core::workflow::PublishOptions,state:tauri::State<'_,Session>)->Result<policyloop_core::workflow::PublishPlan,String>{
 with_workspace(&state,|w|w.guard.publish_plan(Path::new(&path),expected,&options))
}
#[tauri::command]
fn published_documents(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::workflow::PublishedDocument>,String>{
 with_workspace(&state,|w|w.guard.published_documents(&today))
}
/// Show a file or folder inside the private or staff root in Windows Explorer, or open a staff file.
#[tauri::command]
fn open_in_shell(path:String,reveal:bool,state:tauri::State<'_,Session>)->Result<(),String>{
 with_workspace(&state,|w|{
  let target=std::fs::canonicalize(&path)?;
  let inside_staff=target.starts_with(&w.output);
  if !inside_staff&&!target.starts_with(&w.source){return Err(std::io::Error::other("Path is outside the workspace folders"));}
  if !reveal&&(!inside_staff||!target.is_file()){return Err(std::io::Error::other("Only published files can be opened"));}
  open_with_shell(&target,reveal)
 })
}
#[cfg(windows)]
fn open_with_shell(target:&Path,reveal:bool)->std::io::Result<()>{
 let shown=display_path(target);
 let mut command=std::process::Command::new("explorer.exe");
 if reveal&&target.is_file(){command.arg(format!("/select,{shown}"));}else{command.arg(&shown);}
 // Explorer reports success with a non-zero exit code, so only spawn failures are errors.
 command.spawn().map(|_|())
}
#[cfg(not(windows))]
fn open_with_shell(_target:&Path,_reveal:bool)->std::io::Result<()>{Err(std::io::Error::other("Opening files is supported on Windows only"))}

#[derive(serde::Serialize,serde::Deserialize,Clone)]
struct RecentWorkspace{name:String,source:String,output:String}
fn recent_file(app:&tauri::AppHandle)->Result<std::path::PathBuf,String>{
 let dir=app.path().app_config_dir().map_err(|e|e.to_string())?;
 std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 Ok(dir.join("recent-workspaces.json"))
}
fn read_recent(path:&Path)->Vec<RecentWorkspace>{
 use std::io::Read;
 let mut bytes=Vec::new();
 if std::fs::File::open(path).and_then(|f|f.take(65537).read_to_end(&mut bytes)).is_err()||bytes.len()>65536{return Vec::new();}
 serde_json::from_slice(&bytes).unwrap_or_default()
}
fn valid_recent(text:&str)->bool{!text.trim().is_empty()&&text.len()<=1024&&!text.chars().any(char::is_control)}
#[tauri::command]
fn recent_workspaces(app:tauri::AppHandle)->Result<Vec<RecentWorkspace>,String>{Ok(read_recent(&recent_file(&app)?))}
#[tauri::command]
fn remember_workspace(name:String,source:String,output:String,app:tauri::AppHandle)->Result<(),String>{
 if !valid_recent(&name)||!valid_recent(&source)||!valid_recent(&output){return Err("Invalid workspace record".into());}
 let file=recent_file(&app)?;
 let mut list=read_recent(&file);
 list.retain(|r|!r.source.eq_ignore_ascii_case(&source));
 list.insert(0,RecentWorkspace{name,source,output});list.truncate(8);
 let temp=file.with_extension("json.tmp");
 std::fs::write(&temp,serde_json::to_vec(&list).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 std::fs::rename(&temp,&file).map_err(|e|e.to_string())
}
#[tauri::command]
fn forget_workspace(source:String,app:tauri::AppHandle)->Result<(),String>{
 let file=recent_file(&app)?;
 let mut list=read_recent(&file);
 list.retain(|r|!r.source.eq_ignore_ascii_case(&source));
 let temp=file.with_extension("json.tmp");
 std::fs::write(&temp,serde_json::to_vec(&list).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 std::fs::rename(&temp,&file).map_err(|e|e.to_string())
}
fn main() {
    tauri::Builder::default().plugin(tauri_plugin_dialog::init()).manage(Session::default())
        .invoke_handler(tauri::generate_handler![workspace_status,interrupted_publications,document_summaries,send_for_approval,approve_document,return_document_to_draft,publish_document,publish_plan,create_policy,published_documents,open_in_shell,recent_workspaces,remember_workspace,forget_workspace,resume_backup_export,inspect_restore_target,prepare_profile_migration,list_profiles,fork_profile,inspect_builtin_attempts,backup_inspection,backup_reconcile,lifecycle_apply,lifecycle_reserve,lifecycle_inspect,lifecycle_cancel,publication_manifest_changes,publication_replacement_events, publication_replacement_restore,publication_replacement_rollback,bundled_typst,migration_progress, acknowledge_migration, linked_move_preview, list_linked_migrations, rollback_linked_move, resume_linked_move, linked_move_digest, reserve_linked_move, execute_linked_move, inspect_linked_move, linked_move_plan, move_preflight,list_component_paths, validate_component_reference, component_impact, open_workspace, initialise_workspace, close_workspace, list_documents, read_document, save_document, create_document, list_collections, create_collection, inspect_recovery, checkpoint_document, list_revisions, restore_checkpoint, request_review, review_request, return_to_draft, returned, compare_revision, document_register, review_dashboard, restore_recovery, rename_document, resume_rename_document, import_document_asset, metadata_diagnostics, published_reviews, published_reminders, current_impact, capture_candidate, candidate_digest, approve_candidate, withdraw_candidate, supersede_candidate, candidate_withdrawal, candidate_supersession, approved_snapshot, list_themes, create_theme, theme_digest, replace_theme, draft_preview, draft_pdf, create_custom_template, create_custom_draft, create_profile, read_profile, replace_profile, create_automation, automation_plan, automation_run, automation_inspect, backup_workspace, verify_backup, restore_backup, publication_prepare, publication_plan, publication_stage_html, publication_stage_pdf, publication_seal, publication_archive, publication_ready, publication_commit, publication_resume, publication_abort, publication_stage_inspect, publication_staff_inspect, publication_rebuild, publication_replacement_check, publication_replacement_reserve, publication_replacement_execute, publication_replacement_inspect, publication_restore_missing, convert_docx_review, accept_docx_review, discard_docx_review, resolve_document_reference, move_unlinked_document, custom_default, set_custom_default, create_default_draft, inspect_move, list_custom_templates, clear_custom_default, custom_template_snapshot, replace_custom_template, list_move_records, retry_move])
        .run(tauri::generate_context!())
        .expect("PolicyLoop desktop startup failed");
}
