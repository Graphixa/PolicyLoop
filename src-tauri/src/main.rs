#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use policyloop_core::{workspace::Workspace, locking::WriterGuard, library::Entry};
use std::{path::Path, sync::Mutex};
#[derive(Default)]
struct Session(Mutex<Option<WriterGuard>>);
#[tauri::command]
fn open_workspace(source: String, output: String, state: tauri::State<'_, Session>) -> Result<String, String> {
    let mut session = state.0.lock().map_err(|_| "Session unavailable".to_string())?;
    if session.is_some() { return Err("Close the existing workspace first".into()); }
    let workspace = Workspace::open(Path::new(&source), Path::new(&output)).map_err(|e| e.to_string())?;
    let guard = WriterGuard::acquire(&workspace).map_err(|e| e.to_string())?;
    *session = Some(guard);
    Ok(workspace.manifest.name)
}
#[tauri::command]
fn close_workspace(state: tauri::State<'_, Session>) -> Result<(), String> {
    *state.0.lock().map_err(|_| "Session unavailable".to_string())? = None;
    Ok(())
}
#[tauri::command]
fn list_documents(state: tauri::State<'_, Session>) -> Result<Vec<Entry>, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.list_documents().map_err(|e| e.to_string())
}
#[tauri::command]
fn read_document(path: String, state: tauri::State<'_, Session>) -> Result<String, String> {
    state.0.lock().map_err(|_| "Session unavailable".to_string())?.as_ref().ok_or("No open workspace".to_string())?.read_document(Path::new(&path)).map(|d| d.text).map_err(|e| e.to_string())
}
fn main() {
    tauri::Builder::default().manage(Session::default())
        .invoke_handler(tauri::generate_handler![open_workspace, close_workspace, list_documents, read_document])
        .run(tauri::generate_context!())
        .expect("PolicyLoop desktop startup failed");
}
