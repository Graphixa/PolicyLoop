#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use policyloop_core::{library::Entry, locking::WriterGuard, workspace::Workspace};
use std::{path::Path, sync::Mutex};
use tauri::Manager;
#[derive(Default)]
struct Session(Mutex<Option<ActiveWorkspace>>);
struct ActiveWorkspace {
    guard: WriterGuard,
    cache: policyloop_core::index::LibraryCache,
}
impl std::ops::Deref for ActiveWorkspace {
    type Target = WriterGuard;
    fn deref(&self) -> &WriterGuard {
        &self.guard
    }
}
impl ActiveWorkspace {
    fn open(workspace: &Workspace, app: &tauri::AppHandle) -> Result<Self, String> {
        let guard = WriterGuard::acquire(workspace).map_err(|e| e.to_string())?;
        let cache_dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;
        let cache = policyloop_core::index::LibraryCache::open(workspace, &cache_dir)
            .map_err(|e| e.to_string())?;
        Ok(Self { guard, cache })
    }
}
#[tauri::command]
fn open_workspace(
    app: tauri::AppHandle,
    source: String,
    output: String,
    state: tauri::State<'_, Session>,
) -> Result<String, String> {
    let mut session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    if session.is_some() {
        return Err("Close the existing workspace first".into());
    }
    let workspace =
        Workspace::open(Path::new(&source), Path::new(&output)).map_err(|e| e.to_string())?;
    *session = Some(ActiveWorkspace::open(&workspace, &app)?);
    Ok(workspace.manifest.name)
}
#[tauri::command]
fn initialise_workspace(
    app: tauri::AppHandle,
    source: String,
    output: String,
    name: String,
    state: tauri::State<'_, Session>,
) -> Result<String, String> {
    let mut session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    if session.is_some() {
        return Err("Close the existing workspace first".into());
    }
    let workspace = Workspace::initialise(Path::new(&source), Path::new(&output), &name)
        .map_err(|e| e.to_string())?;
    *session = Some(ActiveWorkspace::open(&workspace, &app)?);
    Ok(workspace.manifest.name)
}
#[tauri::command]
fn close_workspace(state: tauri::State<'_, Session>) -> Result<(), String> {
    *state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())? = None;
    Ok(())
}
#[tauri::command]
fn list_documents(
    force: Option<bool>,
    state: tauri::State<'_, Session>,
) -> Result<Vec<Entry>, String> {
    let mut session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    let active = session.as_mut().ok_or("No open workspace".to_string())?;
    active
        .cache
        .entries(&active.guard, force.unwrap_or(true))
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn read_document(path: String, state: tauri::State<'_, Session>) -> Result<Snapshot, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .read_document(Path::new(&path))
        .map(Snapshot::from)
        .map_err(|e| e.to_string())
}
#[derive(serde::Serialize)]
struct Snapshot {
    text: String,
    hash: [u8; 32],
}
impl From<policyloop_core::documents::DocumentSnapshot> for Snapshot {
    fn from(value: policyloop_core::documents::DocumentSnapshot) -> Self {
        Self {
            text: value.text,
            hash: value.hash,
        }
    }
}
#[tauri::command]
fn save_document(
    path: String,
    expected: [u8; 32],
    text: String,
    state: tauri::State<'_, Session>,
) -> Result<Snapshot, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .replace_managed_document(Path::new(&path), expected, &text)
        .map(Snapshot::from)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn create_document(
    path: String,
    text: String,
    state: tauri::State<'_, Session>,
) -> Result<Snapshot, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .create_managed_document(Path::new(&path), &text)
        .map(Snapshot::from)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn list_collections(
    state: tauri::State<'_, Session>,
) -> Result<Vec<policyloop_core::collections::CollectionEntry>, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .list_collections()
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn create_collection(
    id: String,
    schema: policyloop_core::collections::Collection,
    state: tauri::State<'_, Session>,
) -> Result<(), String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .create_collection(&id, schema)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn inspect_recovery(
    state: tauri::State<'_, Session>,
) -> Result<Vec<policyloop_core::recovery::RecoveryReport>, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .inspect_recovery()
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn checkpoint_document(
    path: String,
    expected: [u8; 32],
    summary: String,
    state: tauri::State<'_, Session>,
) -> Result<policyloop_core::revisions::Revision, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .checkpoint(Path::new(&path), expected, &summary)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn list_revisions(
    id: String,
    state: tauri::State<'_, Session>,
) -> Result<Vec<policyloop_core::revisions::Revision>, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .revisions(&id)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn restore_checkpoint(
    path: String,
    expected: [u8; 32],
    number: u64,
    state: tauri::State<'_, Session>,
) -> Result<Snapshot, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .restore_checkpoint(Path::new(&path), expected, number)
        .map(Snapshot::from)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn request_review(
    id: String,
    number: u64,
    reviewer: String,
    state: tauri::State<'_, Session>,
) -> Result<policyloop_core::review::ReviewRequest, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .request_review(&id, number, &reviewer)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn review_request(
    id: String,
    number: u64,
    state: tauri::State<'_, Session>,
) -> Result<Option<policyloop_core::review::ReviewRequest>, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .review_request(&id, number)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn return_to_draft(
    id: String,
    number: u64,
    reason: String,
    state: tauri::State<'_, Session>,
) -> Result<policyloop_core::review::ReturnDecision, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .return_to_draft(&id, number, &reason)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn returned(id: String, number: u64, state: tauri::State<'_, Session>) -> Result<bool, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .returned(&id, number)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn compare_revision(
    before: String,
    after: String,
) -> Result<Vec<policyloop_core::comparison::Change>, String> {
    policyloop_core::comparison::compare(&before, &after)
}
#[tauri::command]
fn document_register(state: tauri::State<'_, Session>) -> Result<String, String> {
    let session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    let entries = session
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .list_documents()
        .map_err(|e| e.to_string())?;
    Ok(policyloop_core::register::csv(&entries))
}
#[tauri::command]
fn read_recovery(
    record: String,
    state: tauri::State<'_, Session>,
) -> Result<policyloop_core::recovery::RecoveryPreview, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .read_recovery(&record)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn restore_recovery(
    record: String,
    expected_record: [u8; 32],
    expected: [u8; 32],
    state: tauri::State<'_, Session>,
) -> Result<Snapshot, String> {
    state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?
        .as_ref()
        .ok_or("No open workspace".to_string())?
        .restore_recovery(&record, expected_record, expected)
        .map(Snapshot::from)
        .map_err(|e| e.to_string())
}
fn main() {
    tauri::Builder::default()
        .manage(Session::default())
        .invoke_handler(tauri::generate_handler![
            open_workspace,
            initialise_workspace,
            close_workspace,
            list_documents,
            read_document,
            save_document,
            create_document,
            list_collections,
            create_collection,
            inspect_recovery,
            read_recovery,
            restore_recovery,
            checkpoint_document,
            list_revisions,
            restore_checkpoint,
            request_review,
            review_request,
            return_to_draft,
            returned,
            compare_revision,
            document_register
        ])
        .run(tauri::generate_context!())
        .expect("PolicyLoop desktop startup failed");
}
