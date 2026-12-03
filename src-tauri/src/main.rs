#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod desktop;
use desktop::{
    ExplorerShell, FileRecentStorage, RecentWorkspace, Session, Snapshot, WorkspaceStatus,
};
use policyloop_core::library::Entry;
use std::path::Path;
use tauri::Manager;
#[tauri::command]
fn open_workspace(source: String, output: String, state: tauri::State<'_, Session>) -> Result<String, String> {
    desktop::cmd_open_workspace(&state, &source, &output)
}
#[tauri::command]
fn initialise_workspace(source: String, output: String, name: String, state: tauri::State<'_, Session>) -> Result<String, String> {
    desktop::cmd_initialise_workspace(&state, &source, &output, &name)
}
#[tauri::command]
fn close_workspace(state: tauri::State<'_, Session>) -> Result<(), String> {
    desktop::cmd_close_workspace(&state)
}
#[tauri::command]
fn list_documents(_force: Option<bool>, state: tauri::State<'_, Session>) -> Result<Vec<Entry>, String> {
    desktop::with_workspace(&state, |w| w.list_documents())
}
#[tauri::command]
fn read_document(path: String, state: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    desktop::cmd_read_document(&state, &path)
}
#[tauri::command]
fn save_document(path: String, expected: [u8; 32], text: String, state: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    desktop::cmd_save_document(&state, &path, expected, &text)
}
#[tauri::command]
fn create_document(path: String, text: String, state: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    desktop::with_workspace(&state, |w| w.create_managed_document(Path::new(&path), &text).map(Snapshot::from))
}
#[tauri::command]
fn list_collections(state: tauri::State<'_, Session>) -> Result<Vec<policyloop_core::collections::CollectionEntry>, String> {
    desktop::with_workspace(&state, |w| w.list_collections())
}
#[tauri::command]
fn create_collection(id: String, schema: policyloop_core::collections::Collection, state: tauri::State<'_, Session>) -> Result<(), String> {
    desktop::cmd_create_collection(&state, &id, schema)
}
#[tauri::command]
fn inspect_recovery(state: tauri::State<'_, Session>) -> Result<Vec<policyloop_core::recovery::RecoveryReport>, String> {
    desktop::with_workspace(&state, |w| w.inspect_recovery())
}
#[tauri::command]
fn checkpoint_document(path:String,expected:[u8;32],summary:String,state:tauri::State<'_,Session>)->Result<policyloop_core::revisions::Revision,String>{
 desktop::with_workspace(&state,|w|w.checkpoint(Path::new(&path),expected,&summary))
}
#[tauri::command]
fn list_revisions(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::revisions::Revision>,String>{
 desktop::with_workspace(&state,|w|w.revisions(&id))
}
#[tauri::command]
fn restore_checkpoint(path:String,expected:[u8;32],number:u64,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.restore_checkpoint(Path::new(&path),expected,number).map(Snapshot::from))
}
#[tauri::command]
fn request_review(id:String,number:u64,reviewer:String,state:tauri::State<'_,Session>)->Result<policyloop_core::review::ReviewRequest,String>{
 desktop::with_workspace(&state,|w|w.request_review(&id,number,&reviewer))
}
#[tauri::command]
fn review_request(id:String,number:u64,state:tauri::State<'_,Session>)->Result<Option<policyloop_core::review::ReviewRequest>,String>{
 desktop::with_workspace(&state,|w|w.review_request(&id,number))
}
#[tauri::command]
fn return_to_draft(id:String,number:u64,reason:String,state:tauri::State<'_,Session>)->Result<policyloop_core::review::ReturnDecision,String>{
 desktop::with_workspace(&state,|w|w.return_to_draft(&id,number,&reason))
}
#[tauri::command]
fn returned(id:String,number:u64,state:tauri::State<'_,Session>)->Result<bool,String>{
 desktop::with_workspace(&state,|w|w.returned(&id,number))
}
#[tauri::command]
fn compare_revision(before:String,after:String)->Result<Vec<policyloop_core::comparison::Change>,String>{
 policyloop_core::comparison::compare(&before,&after)
}
#[tauri::command]
fn document_register(state:tauri::State<'_,Session>)->Result<String,String>{
 desktop::with_workspace(&state,|w|Ok(policyloop_core::register::csv(&w.list_documents()?)))
}
#[tauri::command]
fn review_dashboard(today: String, state: tauri::State<'_, Session>) -> Result<Vec<policyloop_core::review_dates::ReviewEntry>, String> {
    desktop::with_workspace(&state, |w| w.review_dashboard(&today))
}
#[tauri::command]
fn restore_recovery(record:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.restore_recovery(&record,expected).map(Snapshot::from))
}
#[tauri::command]
fn resume_rename_document(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.resume_rename_document(Path::new(&from),Path::new(&to),expected).map(Snapshot::from))
}
#[tauri::command]
fn import_document_asset(path:String,bytes:Vec<u8>,state:tauri::State<'_,Session>)->Result<String,String>{
 desktop::with_workspace(&state,|w|w.import_document_asset(Path::new(&path),&bytes))
}
#[tauri::command]
fn metadata_diagnostics(path:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::collections::MetadataDiagnostic>,String>{
 desktop::with_workspace(&state,|w|w.document_metadata_diagnostics(Path::new(&path)))
}
#[tauri::command]
fn published_reviews(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::review_dates::PublishedReviewEntry>,String>{
 desktop::with_workspace(&state,|w|w.published_review_dashboard(&today))
}
#[tauri::command]
fn published_reminders(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::review_dates::PublishedReviewEntry>,String>{
 desktop::with_workspace(&state,|w|w.published_review_reminders(&today))
}
#[tauri::command]
fn current_impact(state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::PublicationImpactReport>,String>{
 desktop::with_workspace(&state,|w|w.current_publication_impact())
}
#[tauri::command]
fn capture_candidate(path:String,number:u64,expected:[u8;32],actor:String,state:tauri::State<'_,Session>)->Result<[u8;32],String>{
 desktop::with_workspace(&state,|w|w.capture_approval_candidate(Path::new(&path),number,expected,&actor).and_then(|c|w.approval_candidate_digest(&c.id,number)))
}
#[tauri::command]
fn candidate_digest(id:String,number:u64,state:tauri::State<'_,Session>)->Result<[u8;32],String>{
 desktop::with_workspace(&state,|w|w.approval_candidate_digest(&id,number))
}
#[tauri::command]
fn approve_candidate(id:String,number:u64,expected:[u8;32],actor:String,state:tauri::State<'_,Session>)->Result<policyloop_core::approval::FinalApproval,String>{
 desktop::with_workspace(&state,|w|w.finalise_approval(&id,number,expected,&actor))
}
#[tauri::command]
fn withdraw_candidate(id:String,number:u64,actor:String,reason:String,state:tauri::State<'_,Session>)->Result<policyloop_core::approval::CandidateWithdrawal,String>{
 desktop::with_workspace(&state,|w|w.withdraw_candidate(&id,number,&actor,&reason))
}
#[tauri::command]
fn supersede_candidate(id:String,number:u64,successor:u64,actor:String,state:tauri::State<'_,Session>)->Result<policyloop_core::approval::CandidateSupersession,String>{
 desktop::with_workspace(&state,|w|w.supersede_candidate(&id,number,successor,&actor))
}
#[tauri::command]
fn candidate_withdrawal(id:String,number:u64,state:tauri::State<'_,Session>)->Result<Option<policyloop_core::approval::CandidateWithdrawal>,String>{
 desktop::with_workspace(&state,|w|w.candidate_withdrawal(&id,number))
}
#[tauri::command]
fn candidate_supersession(id:String,number:u64,state:tauri::State<'_,Session>)->Result<Option<policyloop_core::approval::CandidateSupersession>,String>{
 desktop::with_workspace(&state,|w|w.candidate_supersession(&id,number))
}
#[tauri::command]
fn approved_snapshot(id:String,number:u64,state:tauri::State<'_,Session>)->Result<(policyloop_core::approval::ApprovalCandidate,policyloop_core::approval::FinalApproval),String>{
 desktop::with_workspace(&state,|w|w.approved_snapshot(&id,number))
}
#[tauri::command]
fn list_themes(state:tauri::State<'_,Session>)->Result<std::collections::BTreeMap<String,policyloop_core::theme::Theme>,String>{
 desktop::with_workspace(&state,|w|w.load_themes())
}
#[tauri::command]
fn create_theme(id:String,yaml:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_create_theme(&state,&id,&yaml)
}
#[tauri::command]
fn theme_digest(id:String,state:tauri::State<'_,Session>)->Result<[u8;32],String>{
 desktop::with_workspace(&state,|w|w.theme_digest(&id))
}
#[tauri::command]
fn replace_theme(id:String,expected:[u8;32],yaml:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|policyloop_core::theme::Theme::parse(&yaml).and_then(|t|w.replace_theme(&id,expected,t)))
}
#[tauri::command]
fn draft_preview(path:String,theme:String,state:tauri::State<'_,Session>)->Result<policyloop_core::render::Preview,String>{
 desktop::with_workspace(&state,|w|w.preview_document(Path::new(&path),&theme))
}
fn typst_settings_file(app:&tauri::AppHandle)->Result<std::path::PathBuf,String>{
 let dir=app.path().app_config_dir().map_err(|e|e.to_string())?;
 std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 Ok(dir.join("typst-renderer.json"))
}
/// Search order: bundled resource, chosen location (app settings), POLICYLOOP_TYPST, Program Files.
fn resolve_typst(app:&tauri::AppHandle,state:&Session)->Result<desktop::TypstStatus,String>{
 let search=desktop::TypstSearch{
  resource_dir:app.path().resource_dir().ok(),
  configured:desktop::read_typst_setting(&FileRecentStorage::new(typst_settings_file(app)?)),
  environment:std::env::var_os("POLICYLOOP_TYPST").filter(|v|!v.is_empty()).map(std::path::PathBuf::from),
  program_files:cfg!(windows).then(||std::path::PathBuf::from(desktop::PROGRAM_FILES_TYPST)),
  forbidden:desktop::workspace_roots(state)?,
 };
 Ok(desktop::resolve_typst(&desktop::SystemTypstProbe,&search))
}
#[tauri::command]
fn typst_status(app:tauri::AppHandle,state:tauri::State<'_,Session>)->Result<desktop::TypstStatus,String>{
 resolve_typst(&app,&state)
}
/// Save a vetted Typst location in the app settings, or clear it with `null`.
#[tauri::command]
fn set_typst_path(path:Option<String>,app:tauri::AppHandle,state:tauri::State<'_,Session>)->Result<desktop::TypstStatus,String>{
 desktop::write_typst_setting(&FileRecentStorage::new(typst_settings_file(&app)?),&desktop::SystemTypstProbe,path.as_deref(),&desktop::workspace_roots(&state)?)?;
 resolve_typst(&app,&state)
}
/// Compatibility for recovery and legacy callers: the resolved Typst path from any source.
#[tauri::command]
fn bundled_typst(app:tauri::AppHandle,state:tauri::State<'_,Session>)->Result<String,String>{
 let status=resolve_typst(&app,&state)?;
 status.path.ok_or_else(||status.reason.unwrap_or_else(||"Typst was not found".into()))
}
#[tauri::command]
fn pdf_publishing_status(state:tauri::State<'_,Session>)->Result<policyloop_core::workflow::PdfPublishingStatus,String>{
 desktop::cmd_pdf_publishing_status(&state)
}
#[tauri::command]
fn enable_pdf_publishing(app:tauri::AppHandle,state:tauri::State<'_,Session>)->Result<policyloop_core::workflow::EnablePdfResult,String>{
 let status=resolve_typst(&app,&state)?;
 desktop::cmd_enable_pdf_publishing(&state,&status)
}
#[tauri::command]
fn draft_pdf(path:String,theme:String,executable:String,state:tauri::State<'_,Session>)->Result<Vec<u8>,String>{
 let (executable,_)=desktop::check_typst(&desktop::SystemTypstProbe,Path::new(&executable),None,&desktop::workspace_roots(&state)?).map_err(|r|r.message)?;
 desktop::with_workspace(&state,|w|w.compile_draft_pdf(Path::new(&path),&theme,&executable))
}
#[tauri::command]
fn create_custom_template(id:String,template:policyloop_core::templates::CustomTemplate,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.create_custom_template(&id,&template))
}
#[tauri::command]
fn create_custom_draft(path:String,template:String,id:String,title:String,collection:String,fields:std::collections::BTreeMap<String,String>,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.create_custom_draft(Path::new(&path),&template,&id,&title,&collection,&fields).map(Snapshot::from))
}
#[tauri::command]
fn create_profile(profile:policyloop_core::publication::OutputProfile,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.create_output_profile(&profile))
}
#[tauri::command]
fn read_profile(name:String,state:tauri::State<'_,Session>)->Result<policyloop_core::publication::OutputProfile,String>{
 desktop::with_workspace(&state,|w|w.output_profile(&name))
}
#[tauri::command]
fn replace_profile(expected:policyloop_core::publication::OutputProfile,next:policyloop_core::publication::OutputProfile,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.replace_unused_output_profile(&expected,&next))
}
#[tauri::command]
fn create_automation(yaml:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|policyloop_core::automation::Automation::parse(&yaml).and_then(|a|w.create_automation(&a)))
}
#[tauri::command]
fn automation_plan(id:String,trigger:policyloop_core::automation::Trigger,state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 desktop::with_workspace(&state,|w|w.load_automation(&id).and_then(|a|a.dry_run(trigger).map(|v|v.iter().map(|x|format!("{x:?}")).collect())))
}
#[tauri::command]
fn automation_run(id:String,key:String,trigger:policyloop_core::automation::Trigger,today:String,state:tauri::State<'_,Session>)->Result<policyloop_core::automation::RunOutcome,String>{
 desktop::with_workspace(&state,|w|w.execute_builtin_automation(&id,&key,trigger,&today))
}
#[tauri::command]
fn backup_workspace(destination:String,state:tauri::State<'_,Session>)->Result<policyloop_core::backup::BackupManifest,String>{
 desktop::with_workspace(&state,|w|w.guard.export_backup(Path::new(&destination),&w.output))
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
 desktop::cmd_publication_prepare(&state,&id,&profile,&theme,&selection,renderer.as_deref())
}
#[tauri::command]
fn publication_plan(id:String,state:tauri::State<'_,Session>)->Result<policyloop_core::publication::PublicationJournal,String>{
 desktop::with_workspace(&state,|w|w.prepared_publication(&id))
}
#[tauri::command]
fn publication_stage_html(id:String,name:String,theme:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_stage_html(&state,&id,&name,&theme)
}
#[tauri::command]
fn publication_stage_pdf(id:String,name:String,theme:String,renderer:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.stage_approved_pdf(&id,&name,&theme,Path::new(&renderer)))
}
#[tauri::command]
fn publication_seal(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_seal(&state,&id)
}
#[tauri::command]
fn publication_archive(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_archive(&state,&id)
}
#[tauri::command]
fn publication_ready(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_ready(&state,&id,renderer.as_deref())
}
#[tauri::command]
fn publication_commit(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_commit(&state,&id,renderer.as_deref())
}
#[tauri::command]
fn publication_resume(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_resume(&state,&id,renderer.as_deref())
}
#[tauri::command]
fn publication_abort(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_abort(&state,&id)
}
/// Read-only list of unfinished publication transactions. Recovery uses the existing resume and abort commands.
#[tauri::command]
fn interrupted_publications(state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::InterruptedPublication>,String>{
 desktop::cmd_interrupted_publications(&state)
}
#[tauri::command]
fn publication_stage_inspect(id:String,state:tauri::State<'_,Session>)->Result<String,String>{
 desktop::with_workspace(&state,|w|w.inspect_publication_stage(&id).map(|s|format!("{s:?}")))
}
#[tauri::command]
fn publication_staff_inspect(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::StaffArtifactInspection>,String>{
 desktop::with_workspace(&state,|w|w.inspect_staff_publication(&id))
}
#[tauri::command]
fn publication_rebuild(previous:String,id:String,theme:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.prepare_publication_rebuild(&previous,&id,&theme,renderer.as_deref().map(Path::new)))
}
#[tauri::command]
fn publication_replacement_check(previous:String,id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.validate_publication_replacement(&previous,&id,renderer.as_deref().map(Path::new)))
}
#[tauri::command]
fn publication_replacement_reserve(previous:String,id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_replacement_reserve(&state,&previous,&id,renderer.as_deref())
}
#[tauri::command]
fn publication_manifest_changes(previous:String,id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::ManifestChange>,String>{
 desktop::with_workspace(&state,|w|w.publication_manifest_changes(&previous,&id))
}
#[tauri::command]
fn publication_replacement_events(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::ReplacementEvent>,String>{
 desktop::with_workspace(&state,|w|w.replacement_events(&id))
}
#[tauri::command]
fn publication_replacement_restore(id:String,name:String,previous:bool,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.restore_missing_replacement_artifact(&id,&name,previous,renderer.as_deref().map(Path::new)))
}
#[tauri::command]
fn publication_replacement_rollback(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_replacement_rollback(&state,&id,renderer.as_deref())
}
#[tauri::command]
fn publication_replacement_execute(id:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_publication_replacement_execute(&state,&id,renderer.as_deref())
}
#[tauri::command]
fn publication_replacement_inspect(id:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::ReplacementInspection>,String>{
 desktop::with_workspace(&state,|w|w.inspect_publication_replacement(&id))
}
#[tauri::command]
fn publication_restore_missing(id:String,name:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.restore_missing_committed_artifact(&id,&name,renderer.as_deref().map(Path::new)))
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
 desktop::with_workspace(&state,|w|w.list_component_paths())
}
#[tauri::command]
fn validate_component_reference(path:String,state:tauri::State<'_,Session>)->Result<usize,String>{
 desktop::with_workspace(&state,|w|{
  if !w.list_component_paths()?.contains(&path){return Err(std::io::Error::other("Component not found in workspace"));}
  w.discover_components(&format!("{{{{include:{path}}}}}")).map(|p|p.len())
 })
}
#[tauri::command]
fn component_impact(path:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::dependencies::DependencyImpact>,String>{
 desktop::with_workspace(&state,|w|w.dependency_impact(&path))
}
#[tauri::command]
fn resolve_document_reference(id:String,state:tauri::State<'_,Session>)->Result<policyloop_core::library::DocumentReference,String>{
 desktop::with_workspace(&state,|w|w.resolve_document_reference(&id))
}
#[tauri::command]
fn migration_progress(id:String,state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 desktop::with_workspace(&state,|w|w.migration_progress(&id))
}
#[tauri::command]
fn acknowledge_migration(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.acknowledge_migration(&id))
}
#[tauri::command]
fn linked_move_preview(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<(policyloop_core::documents::LinkedMovePlan,String),String>{
 desktop::with_workspace(&state,|w|w.linked_move_preview(Path::new(&from),Path::new(&to),expected))
}
#[tauri::command]
fn list_linked_migrations(state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 desktop::with_workspace(&state,|w|w.list_linked_migrations())
}
#[tauri::command]
fn rollback_linked_move(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.rollback_linked_move(&id))
}
#[tauri::command]
fn resume_linked_move(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.resume_linked_move(&id).map(|_|()))
}
#[tauri::command]
fn reserve_linked_move(id:String,from:String,to:String,expected:[u8;32],preview_digest:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.reserve_linked_move(&id,Path::new(&from),Path::new(&to),expected,&preview_digest))
}
#[tauri::command]
fn execute_linked_move(id:String,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.execute_linked_move(&id).map(Snapshot::from))
}
#[tauri::command]
fn inspect_linked_move(id:String,state:tauri::State<'_,Session>)->Result<Vec<(std::path::PathBuf,String)>,String>{
 desktop::with_workspace(&state,|w|w.inspect_linked_move(&id))
}
#[tauri::command]
fn linked_move_plan(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<policyloop_core::documents::LinkedMovePlan,String>{
 desktop::with_workspace(&state,|w|w.linked_move_plan(Path::new(&from),Path::new(&to),expected))
}
#[tauri::command]
fn move_preflight(from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<policyloop_core::documents::MovePreflight,String>{
 desktop::with_workspace(&state,|w|w.move_preflight(Path::new(&from),Path::new(&to),expected))
}
#[tauri::command]
fn move_unlinked_document(id:String,from:String,to:String,expected:[u8;32],state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.journalled_move(&id,Path::new(&from),Path::new(&to),expected).map(Snapshot::from))
}
#[tauri::command]
fn custom_default(collection:String,state:tauri::State<'_,Session>)->Result<Option<String>,String>{
 desktop::with_workspace(&state,|w|w.custom_template_default(&collection))
}
#[tauri::command]
fn set_custom_default(collection:String,expected:Option<String>,next:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.set_custom_template_default(&collection,expected.as_deref(),&next))
}
#[tauri::command]
fn create_default_draft(path:String,id:String,title:String,collection:String,fields:std::collections::BTreeMap<String,String>,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.create_default_template_draft(Path::new(&path),&id,&title,&collection,&fields).map(Snapshot::from))
}
#[tauri::command]
fn inspect_move(id:String,state:tauri::State<'_,Session>)->Result<(policyloop_core::documents::MoveRecord,String),String>{
 desktop::with_workspace(&state,|w|w.inspect_move(&id))
}
#[tauri::command]
fn list_custom_templates(state:tauri::State<'_,Session>)->Result<Vec<String>,String>{
 desktop::with_workspace(&state,|w|w.list_custom_templates())
}
#[tauri::command]
fn clear_custom_default(collection:String,expected:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.clear_custom_template_default(&collection,&expected))
}
#[tauri::command]
fn custom_template_snapshot(id:String,state:tauri::State<'_,Session>)->Result<(policyloop_core::templates::CustomTemplate,[u8;32]),String>{
 desktop::with_workspace(&state,|w|w.custom_template_snapshot(&id))
}
#[tauri::command]
fn replace_custom_template(id:String,expected:[u8;32],next:policyloop_core::templates::CustomTemplate,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.replace_custom_template(&id,expected,&next))
}
#[tauri::command]
fn list_move_records(state:tauri::State<'_,Session>)->Result<Vec<(String,policyloop_core::documents::MoveRecord,String)>,String>{
 desktop::with_workspace(&state,|w|w.list_move_records())
}
#[tauri::command]
fn retry_move(id:String,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::with_workspace(&state,|w|w.retry_move(&id).map(Snapshot::from))
}
#[tauri::command]
fn lifecycle_reserve(previous:String,id:String,allow_removal:bool,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_lifecycle_reserve(&state,&previous,&id,allow_removal,renderer.as_deref())
}
#[tauri::command]
fn lifecycle_inspect(id:String,state:tauri::State<'_,Session>)->Result<Vec<(policyloop_core::publication::ManifestChange,String)>,String>{
 desktop::with_workspace(&state,|w|w.inspect_lifecycle(&id))
}
#[tauri::command]
fn lifecycle_cancel(id:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.cancel_lifecycle(&id))
}
#[tauri::command]
fn lifecycle_apply(id:String,rollback:bool,allow_removal:bool,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_lifecycle_apply(&state,&id,rollback,allow_removal,renderer.as_deref())
}
#[tauri::command]
fn list_profiles(state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::publication::OutputProfile>,String>{
 desktop::with_workspace(&state,|w|w.list_output_profiles())
}
#[tauri::command]
fn fork_profile(expected:policyloop_core::publication::OutputProfile,next:policyloop_core::publication::OutputProfile,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::with_workspace(&state,|w|w.fork_output_profile(&expected,&next))
}
#[tauri::command]
fn inspect_builtin_attempts(id:String,key:String,today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::automation::AttemptInspection>,String>{
 desktop::with_workspace(&state,|w|w.inspect_builtin_attempts(&id,&key,&today))
}
#[tauri::command]
fn backup_inspection(path:String)->Result<policyloop_core::backup::BackupInspection,String>{policyloop_core::backup::inspect_backup(std::path::Path::new(&path)).map_err(|e|e.to_string())}
#[tauri::command]
fn backup_reconcile(path:String)->Result<(),String>{policyloop_core::backup::reconcile_backup(std::path::Path::new(&path)).map_err(|e|e.to_string())}
#[tauri::command]
fn prepare_profile_migration(previous:String,id:String,profile:String,theme:String,renderer:Option<String>,state:tauri::State<'_,Session>)->Result<policyloop_core::publication::PublicationJournal,String>{
 desktop::with_workspace(&state,|w|w.prepare_profile_migration(&previous,&id,&profile,&theme,renderer.as_deref().map(std::path::Path::new)))
}
#[tauri::command]
fn resume_backup_export(destination:String,state:tauri::State<'_,Session>)->Result<policyloop_core::backup::BackupManifest,String>{
 desktop::with_workspace(&state,|w|w.guard.resume_backup(std::path::Path::new(&destination),&w.output))
}
#[tauri::command]
fn inspect_restore_target(backup:String,destination:String)->Result<Vec<(String,String)>,String>{
 policyloop_core::backup::inspect_restore(std::path::Path::new(&backup),std::path::Path::new(&destination)).map_err(|e|e.to_string())
}
// ---- Desktop workflow (ADR-015) -------------------------------------------------
#[tauri::command]
fn workspace_status(state:tauri::State<'_,Session>)->Result<Option<WorkspaceStatus>,String>{
 desktop::cmd_workspace_status(&state)
}
#[tauri::command]
fn document_summaries(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::workflow::DocumentSummary>,String>{
 desktop::cmd_document_summaries(&state,&today)
}
#[tauri::command]
fn send_for_approval(path:String,expected:[u8;32],reviewer:String,state:tauri::State<'_,Session>)->Result<u64,String>{
 desktop::cmd_send_for_approval(&state,&path,expected,&reviewer)
}
#[tauri::command]
fn approve_document(path:String,expected:[u8;32],actor:String,state:tauri::State<'_,Session>)->Result<u64,String>{
 desktop::cmd_approve_document(&state,&path,expected,&actor)
}
#[tauri::command]
fn return_document_to_draft(path:String,expected:[u8;32],reason:String,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_return_document_to_draft(&state,&path,expected,&reason)
}
#[tauri::command]
fn publish_document(path:String,expected:[u8;32],mut options:policyloop_core::workflow::PublishOptions,state:tauri::State<'_,Session>)->Result<policyloop_core::workflow::PublishResult,String>{
 desktop::vet_publish_renderer(&state,&mut options,&desktop::SystemTypstProbe)?;
 desktop::cmd_publish_document(&state,&path,expected,&options)
}
#[tauri::command]
fn create_policy(path:String,id:String,title:String,collection:String,fields:std::collections::BTreeMap<String,String>,state:tauri::State<'_,Session>)->Result<Snapshot,String>{
 desktop::cmd_create_policy(&state,&path,&id,&title,&collection,&fields)
}
#[tauri::command]
fn publish_plan(path:String,expected:[u8;32],mut options:policyloop_core::workflow::PublishOptions,state:tauri::State<'_,Session>)->Result<policyloop_core::workflow::PublishPlan,String>{
 desktop::vet_publish_renderer(&state,&mut options,&desktop::SystemTypstProbe)?;
 desktop::cmd_publish_plan(&state,&path,expected,&options)
}
#[tauri::command]
fn published_documents(today:String,state:tauri::State<'_,Session>)->Result<Vec<policyloop_core::workflow::PublishedDocument>,String>{
 desktop::cmd_published_documents(&state,&today)
}
/// Show a file or folder inside the private or staff root in Windows Explorer, or open a staff file.
#[tauri::command]
fn open_in_shell(path:String,reveal:bool,state:tauri::State<'_,Session>)->Result<(),String>{
 desktop::cmd_open_in_shell(&state,&path,reveal,&ExplorerShell)
}

fn recent_file(app:&tauri::AppHandle)->Result<std::path::PathBuf,String>{
 let dir=app.path().app_config_dir().map_err(|e|e.to_string())?;
 std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 Ok(dir.join("recent-workspaces.json"))
}
#[tauri::command]
fn recent_workspaces(app:tauri::AppHandle)->Result<Vec<RecentWorkspace>,String>{
 Ok(desktop::read_recent_from(&FileRecentStorage::new(recent_file(&app)?)))
}
#[tauri::command]
fn remember_workspace(name:String,source:String,output:String,app:tauri::AppHandle)->Result<(),String>{
 desktop::remember_workspace_in(&FileRecentStorage::new(recent_file(&app)?),name,source,output)
}
#[tauri::command]
fn forget_workspace(source:String,app:tauri::AppHandle)->Result<(),String>{
 desktop::forget_workspace_in(&FileRecentStorage::new(recent_file(&app)?),&source)
}
fn main() {
    tauri::Builder::default().plugin(tauri_plugin_dialog::init()).manage(Session::default())
        .invoke_handler(tauri::generate_handler![workspace_status,interrupted_publications,document_summaries,send_for_approval,approve_document,return_document_to_draft,publish_document,publish_plan,create_policy,published_documents,open_in_shell,recent_workspaces,remember_workspace,forget_workspace,resume_backup_export,inspect_restore_target,prepare_profile_migration,list_profiles,fork_profile,inspect_builtin_attempts,backup_inspection,backup_reconcile,lifecycle_apply,lifecycle_reserve,lifecycle_inspect,lifecycle_cancel,publication_manifest_changes,publication_replacement_events, publication_replacement_restore,publication_replacement_rollback,bundled_typst,typst_status,set_typst_path,pdf_publishing_status,enable_pdf_publishing,migration_progress, acknowledge_migration, linked_move_preview, list_linked_migrations, rollback_linked_move, resume_linked_move, reserve_linked_move, execute_linked_move, inspect_linked_move, linked_move_plan, move_preflight,list_component_paths, validate_component_reference, component_impact, open_workspace, initialise_workspace, close_workspace, list_documents, read_document, save_document, create_document, list_collections, create_collection, inspect_recovery, checkpoint_document, list_revisions, restore_checkpoint, request_review, review_request, return_to_draft, returned, compare_revision, document_register, review_dashboard, restore_recovery, resume_rename_document, import_document_asset, metadata_diagnostics, published_reviews, published_reminders, current_impact, capture_candidate, candidate_digest, approve_candidate, withdraw_candidate, supersede_candidate, candidate_withdrawal, candidate_supersession, approved_snapshot, list_themes, create_theme, theme_digest, replace_theme, draft_preview, draft_pdf, create_custom_template, create_custom_draft, create_profile, read_profile, replace_profile, create_automation, automation_plan, automation_run, backup_workspace, verify_backup, restore_backup, publication_prepare, publication_plan, publication_stage_html, publication_stage_pdf, publication_seal, publication_archive, publication_ready, publication_commit, publication_resume, publication_abort, publication_stage_inspect, publication_staff_inspect, publication_rebuild, publication_replacement_check, publication_replacement_reserve, publication_replacement_execute, publication_replacement_inspect, publication_restore_missing, convert_docx_review, accept_docx_review, discard_docx_review, resolve_document_reference, move_unlinked_document, custom_default, set_custom_default, create_default_draft, inspect_move, list_custom_templates, clear_custom_default, custom_template_snapshot, replace_custom_template, list_move_records, retry_move])
        .run(tauri::generate_context!())
        .expect("PolicyLoop desktop startup failed");
}
