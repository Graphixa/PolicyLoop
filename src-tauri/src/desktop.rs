//! Tauri-independent desktop command helpers, path safety validation, and recent-workspace storage.
use policyloop_core::{
    collections::Collection,
    documents::DocumentSnapshot,
    import::ConversionReview,
    locking::WriterGuard,
    publication::{InterruptedPublication, PublicationJournal, PublicationSelection},
    theme::Theme,
    workflow::{
        DocumentSummary, EnablePdfResult, PdfPublishingStatus, PublishOptions, PublishPlan,
        PublishResult, PublishedDocument,
    },
    workspace::Workspace,
};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
};

const MAX_RECENT_BYTES: usize = 65_536;
const MAX_RECENT_ITEMS: usize = 8;
const MAX_SHELL_PATH_LEN: usize = 4_096;
const MAX_DRAFT_PDF_BYTES: usize = 64 * 1024 * 1024;
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Default)]
pub struct Session(pub Mutex<Option<ActiveWorkspace>>);

pub struct ActiveWorkspace {
    pub guard: WriterGuard,
    pub output: PathBuf,
    pub source: PathBuf,
    pub name: String,
    pub conversion: Option<ConversionReview>,
}

impl std::ops::Deref for ActiveWorkspace {
    type Target = WriterGuard;
    fn deref(&self) -> &WriterGuard {
        &self.guard
    }
}

impl ActiveWorkspace {
    pub fn open(workspace: &Workspace) -> Result<Self, String> {
        let guard = WriterGuard::acquire(workspace).map_err(|e| e.to_string())?;
        Ok(Self {
            guard,
            output: workspace.roots.output.clone(),
            source: workspace.roots.source.clone(),
            name: workspace.manifest.name.clone(),
            conversion: None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Snapshot {
    pub text: String,
    pub hash: [u8; 32],
}

impl From<DocumentSnapshot> for Snapshot {
    fn from(value: DocumentSnapshot) -> Self {
        Self {
            text: value.text,
            hash: value.hash,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WorkspaceStatus {
    pub name: String,
    pub source: String,
    pub output: String,
}

pub fn display_path(path: &Path) -> String {
    let text = path.to_string_lossy().into_owned();
    text.strip_prefix(r"\\?\")
        .map(str::to_owned)
        .unwrap_or(text)
}

pub fn with_workspace<T>(
    state: &Session,
    action: impl FnOnce(&ActiveWorkspace) -> io::Result<T>,
) -> Result<T, String> {
    let session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    let workspace = session
        .as_ref()
        .ok_or_else(|| "No open workspace".to_string())?;
    action(workspace).map_err(|e| e.to_string())
}

// ---- Workflow & recovery command helpers ------------------------------------

pub fn cmd_open_workspace(state: &Session, source: &str, output: &str) -> Result<String, String> {
    let mut session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    if session.is_some() {
        return Err("Close the existing workspace first".into());
    }
    let workspace =
        Workspace::open(Path::new(source), Path::new(output)).map_err(|e| e.to_string())?;
    *session = Some(ActiveWorkspace::open(&workspace)?);
    Ok(workspace.manifest.name)
}

pub fn cmd_initialise_workspace(
    state: &Session,
    source: &str,
    output: &str,
    name: &str,
) -> Result<String, String> {
    let mut session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    if session.is_some() {
        return Err("Close the existing workspace first".into());
    }
    let workspace = Workspace::initialise(Path::new(source), Path::new(output), name)
        .map_err(|e| e.to_string())?;
    *session = Some(ActiveWorkspace::open(&workspace)?);
    Ok(workspace.manifest.name)
}

pub fn cmd_close_workspace(state: &Session) -> Result<(), String> {
    *state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())? = None;
    Ok(())
}

pub fn cmd_workspace_status(state: &Session) -> Result<Option<WorkspaceStatus>, String> {
    let session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    Ok(session.as_ref().map(|w| WorkspaceStatus {
        name: w.name.clone(),
        source: display_path(&w.source),
        output: display_path(&w.output),
    }))
}

pub fn cmd_create_collection(state: &Session, id: &str, schema: Collection) -> Result<(), String> {
    with_workspace(state, |w| w.guard.create_collection(id, schema))
}

pub fn cmd_read_document(state: &Session, path: &str) -> Result<Snapshot, String> {
    with_workspace(state, |w| {
        w.guard.read_document(Path::new(path)).map(Snapshot::from)
    })
}

pub fn cmd_save_document(
    state: &Session,
    path: &str,
    expected: [u8; 32],
    text: &str,
) -> Result<Snapshot, String> {
    with_workspace(state, |w| {
        w.guard
            .replace_managed_document(Path::new(path), expected, text)
            .map(Snapshot::from)
    })
}

pub fn cmd_create_policy(
    state: &Session,
    path: &str,
    id: &str,
    title: &str,
    collection: &str,
    fields: &BTreeMap<String, String>,
) -> Result<Snapshot, String> {
    with_workspace(state, |w| {
        w.guard
            .create_policy(Path::new(path), id, title, collection, fields)
            .map(Snapshot::from)
    })
}

pub fn cmd_document_summaries(
    state: &Session,
    today: &str,
) -> Result<Vec<DocumentSummary>, String> {
    with_workspace(state, |w| w.guard.document_summaries(today))
}

pub fn cmd_send_for_approval(
    state: &Session,
    path: &str,
    expected: [u8; 32],
    reviewer: &str,
) -> Result<u64, String> {
    with_workspace(state, |w| {
        w.guard
            .send_for_approval(Path::new(path), expected, reviewer)
    })
}

pub fn cmd_approve_document(
    state: &Session,
    path: &str,
    expected: [u8; 32],
    actor: &str,
) -> Result<u64, String> {
    with_workspace(state, |w| {
        w.guard.approve_document(Path::new(path), expected, actor)
    })
}

pub fn cmd_return_document_to_draft(
    state: &Session,
    path: &str,
    expected: [u8; 32],
    reason: &str,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard
            .return_document_to_draft(Path::new(path), expected, reason)
    })
}

pub fn cmd_publish_plan(
    state: &Session,
    path: &str,
    expected: [u8; 32],
    options: &PublishOptions,
) -> Result<PublishPlan, String> {
    with_workspace(state, |w| {
        w.guard.publish_plan(Path::new(path), expected, options)
    })
}

pub fn cmd_publish_document(
    state: &Session,
    path: &str,
    expected: [u8; 32],
    options: &PublishOptions,
) -> Result<PublishResult, String> {
    with_workspace(state, |w| {
        w.guard.publish_document(Path::new(path), expected, options)
    })
}

pub fn cmd_published_documents(
    state: &Session,
    today: &str,
) -> Result<Vec<PublishedDocument>, String> {
    with_workspace(state, |w| w.guard.published_documents(today))
}

pub fn cmd_interrupted_publications(
    state: &Session,
) -> Result<Vec<InterruptedPublication>, String> {
    with_workspace(state, |w| w.guard.interrupted_publications())
}

pub fn cmd_publication_resume(
    state: &Session,
    id: &str,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard.resume_new_publication(id, renderer.map(Path::new))
    })
}

pub fn cmd_publication_abort(state: &Session, id: &str) -> Result<(), String> {
    with_workspace(state, |w| w.guard.abort_publication(id))
}

pub fn cmd_lifecycle_apply(
    state: &Session,
    id: &str,
    rollback: bool,
    allow_removal: bool,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard
            .apply_lifecycle(id, rollback, allow_removal, renderer.map(Path::new))
    })
}

pub fn cmd_publication_replacement_execute(
    state: &Session,
    id: &str,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard
            .execute_publication_replacement(id, renderer.map(Path::new))
    })
}

pub fn cmd_publication_replacement_rollback(
    state: &Session,
    id: &str,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard
            .rollback_publication_replacement(id, renderer.map(Path::new))
    })
}

pub fn cmd_create_theme(state: &Session, id: &str, yaml: &str) -> Result<(), String> {
    with_workspace(state, |w| {
        Theme::parse(yaml).and_then(|t| w.guard.create_theme(id, t))
    })
}

pub fn cmd_publication_prepare(
    state: &Session,
    id: &str,
    profile: &str,
    theme: &str,
    selection: &[PublicationSelection],
    renderer: Option<&str>,
) -> Result<PublicationJournal, String> {
    with_workspace(state, |w| {
        w.guard
            .prepare_selected_publication(id, profile, theme, selection, renderer.map(Path::new))
    })
}

pub fn cmd_publication_stage_html(
    state: &Session,
    id: &str,
    name: &str,
    theme: &str,
) -> Result<(), String> {
    with_workspace(state, |w| w.guard.stage_approved_html(id, name, theme))
}

pub fn cmd_publication_seal(state: &Session, id: &str) -> Result<(), String> {
    with_workspace(state, |w| w.guard.seal_publication_stage(id))
}

pub fn cmd_publication_archive(state: &Session, id: &str) -> Result<(), String> {
    with_workspace(state, |w| w.guard.archive_sealed_stage(id))
}

pub fn cmd_publication_ready(
    state: &Session,
    id: &str,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard
            .mark_publication_ready_with_renderer(id, renderer.map(Path::new))
    })
}

pub fn cmd_publication_commit(
    state: &Session,
    id: &str,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard.commit_new_publication(id, renderer.map(Path::new))
    })
}

pub fn cmd_lifecycle_reserve(
    state: &Session,
    previous: &str,
    id: &str,
    allow_removal: bool,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard
            .reserve_lifecycle(previous, id, allow_removal, renderer.map(Path::new))
    })
}

pub fn cmd_publication_replacement_reserve(
    state: &Session,
    previous: &str,
    id: &str,
    renderer: Option<&str>,
) -> Result<(), String> {
    with_workspace(state, |w| {
        w.guard
            .reserve_publication_replacement(previous, id, renderer.map(Path::new))
    })
}

// ---- Shell path validation & DI launcher ------------------------------------

pub trait ShellOpener {
    fn open(&self, target: &Path, reveal: bool) -> io::Result<()>;
}

pub struct ExplorerShell;

impl ShellOpener for ExplorerShell {
    #[cfg(windows)]
    fn open(&self, target: &Path, reveal: bool) -> io::Result<()> {
        let shown = display_path(target);
        let mut command = std::process::Command::new("explorer.exe");
        if reveal && target.is_file() {
            command.arg(format!("/select,{shown}"));
        } else {
            command.arg(&shown);
        }
        // Explorer reports success with a non-zero exit code, so only spawn failures are errors.
        command.spawn().map(|_| ())
    }

    #[cfg(not(windows))]
    fn open(&self, _target: &Path, _reveal: bool) -> io::Result<()> {
        Err(io::Error::other(
            "Opening files is supported on Windows only",
        ))
    }
}

fn same_component_name(a: Option<&std::ffi::OsStr>, b: Option<&std::ffi::OsStr>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    #[cfg(windows)]
    {
        a.to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

fn valid_pdf_envelope(bytes: &[u8]) -> bool {
    !bytes.is_empty()
        && bytes.len() <= MAX_DRAFT_PDF_BYTES
        && bytes.starts_with(b"%PDF-")
        && bytes
            .iter()
            .rposition(|b| !b.is_ascii_whitespace())
            .is_some_and(|end| bytes[..=end].ends_with(b"%%EOF"))
}

fn safe_draft_pdf_name(doc_path: &str) -> io::Result<String> {
    if doc_path.trim().is_empty()
        || doc_path.len() > 1024
        || doc_path.chars().any(char::is_control)
        || Path::new(doc_path)
            .components()
            .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid draft path",
        ));
    }
    let stem = Path::new(doc_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("draft")
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();
    let trimmed = stem.trim_matches('-');
    let base = if trimmed.is_empty() {
        "draft"
    } else if trimmed.len() > 64 {
        &trimmed[..64]
    } else {
        trimmed
    };
    Ok(format!("{base}-draft-preview.pdf"))
}

fn ensure_preview_root(
    preview_root: &Path,
    source: &Path,
    output: &Path,
) -> io::Result<PathBuf> {
    if !preview_root.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Draft preview folder must be an absolute path",
        ));
    }
    if preview_root
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Draft preview path traversal is not allowed",
        ));
    }
    fs::create_dir_all(preview_root)?;
    let meta = fs::symlink_metadata(preview_root)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(io::Error::other("Invalid draft preview folder"));
    }
    let canon = fs::canonicalize(preview_root)?;
    if canon.starts_with(output)
        || output.starts_with(&canon)
        || canon.starts_with(source)
        || source.starts_with(&canon)
    {
        return Err(io::Error::other(
            "Draft preview folder overlaps workspace folders",
        ));
    }
    Ok(canon)
}

/// Write a compiled draft PDF into the bounded app/temp preview folder (never the
/// private or staff workspace roots) and return its canonical display path.
pub fn save_draft_pdf_preview(
    preview_root: &Path,
    source: &Path,
    output: &Path,
    doc_path: &str,
    bytes: &[u8],
) -> io::Result<String> {
    if !valid_pdf_envelope(bytes) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid draft PDF data",
        ));
    }
    let canon_root = ensure_preview_root(preview_root, source, output)?;
    let name = safe_draft_pdf_name(doc_path)?;
    let target = canon_root.join(&name);
    if let Ok(meta) = fs::symlink_metadata(&target) {
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err(io::Error::other("Invalid draft preview destination"));
        }
    }
    let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = canon_root.join(format!("draft-preview.{}.{n}.tmp", std::process::id()));
    let write_result = (|| -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, &target)?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    write_result?;
    Ok(display_path(&target))
}

pub fn cmd_save_draft_pdf(
    state: &Session,
    preview_root: &Path,
    doc_path: &str,
    bytes: &[u8],
) -> Result<String, String> {
    with_workspace(state, |w| {
        save_draft_pdf_preview(preview_root, &w.source, &w.output, doc_path, bytes)
    })
}

pub fn validate_shell_target_with_preview(
    source: &Path,
    output: &Path,
    preview_root: Option<&Path>,
    raw_path: &str,
    reveal: bool,
) -> io::Result<PathBuf> {
    if raw_path.trim().is_empty()
        || raw_path.len() > MAX_SHELL_PATH_LEN
        || raw_path.chars().any(char::is_control)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid shell path",
        ));
    }
    let path = Path::new(raw_path);
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Absolute path required",
        ));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Path traversal is not allowed",
        ));
    }
    let leaf_meta = fs::symlink_metadata(path)?;
    if leaf_meta.file_type().is_symlink() {
        return Err(io::Error::other("Symlinks cannot be opened"));
    }

    let target = fs::canonicalize(path)?;
    let (matched_root, inside_staff, inside_preview) = if target.starts_with(output) {
        (output.to_path_buf(), true, false)
    } else if target.starts_with(source) {
        (source.to_path_buf(), false, false)
    } else if let Some(preview) = preview_root.filter(|p| fs::symlink_metadata(p).is_ok()) {
        let meta = fs::symlink_metadata(preview)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(io::Error::other("Invalid draft preview folder"));
        }
        let preview_canon = fs::canonicalize(preview)?;
        if preview_canon.starts_with(output)
            || output.starts_with(&preview_canon)
            || preview_canon.starts_with(source)
            || source.starts_with(&preview_canon)
        {
            return Err(io::Error::other(
                "Draft preview folder overlaps workspace folders",
            ));
        }
        if target.starts_with(&preview_canon) {
            (preview_canon, false, true)
        } else {
            return Err(io::Error::other("Path is outside the workspace folders"));
        }
    } else {
        return Err(io::Error::other("Path is outside the workspace folders"));
    };

    let mut cursor = Some(path);
    let mut reached_root = false;
    while let Some(cur) = cursor {
        let meta = fs::symlink_metadata(cur)?;
        if meta.file_type().is_symlink() {
            return Err(io::Error::other("Symlinks cannot be opened"));
        }
        let canonical_cur = fs::canonicalize(cur)?;
        if canonical_cur == matched_root {
            reached_root = true;
            break;
        }
        let Some(parent) = cur.parent() else {
            break;
        };
        let canonical_parent = fs::canonicalize(parent)?;
        if canonical_cur.parent() != Some(canonical_parent.as_path())
            || !same_component_name(canonical_cur.file_name(), cur.file_name())
        {
            return Err(io::Error::other(
                "Path escapes workspace via link or junction",
            ));
        }
        cursor = Some(parent);
    }
    if !reached_root {
        return Err(io::Error::other(
            "Path does not reside within workspace root",
        ));
    }

    if inside_preview {
        let is_pdf = target
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
        if !reveal || !target.is_file() || !is_pdf {
            return Err(io::Error::other(
                "Draft previews can only be revealed as PDF files",
            ));
        }
    } else if !reveal && (!inside_staff || !target.is_file()) {
        return Err(io::Error::other("Only published files can be opened"));
    }
    Ok(target)
}

#[cfg(test)]
pub fn cmd_open_in_shell(
    state: &Session,
    path: &str,
    reveal: bool,
    opener: &dyn ShellOpener,
) -> Result<(), String> {
    cmd_open_in_shell_with_preview(state, None, path, reveal, opener)
}

pub fn cmd_open_in_shell_with_preview(
    state: &Session,
    preview_root: Option<&Path>,
    path: &str,
    reveal: bool,
    opener: &dyn ShellOpener,
) -> Result<(), String> {
    with_workspace(state, |w| {
        let target =
            validate_shell_target_with_preview(&w.source, &w.output, preview_root, path, reveal)?;
        opener.open(&target, reveal)
    })
}

// ---- Recent-workspaces store with filesystem DI -----------------------------

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RecentWorkspace {
    pub name: String,
    pub source: String,
    pub output: String,
}

pub trait RecentStorage {
    fn read_bytes(&self, limit: usize) -> io::Result<Option<Vec<u8>>>;
    fn write_bytes(&self, bytes: &[u8]) -> io::Result<()>;
}

/// Small JSON file in the app config folder (recent workspaces, Typst location).
pub struct FileRecentStorage {
    path: PathBuf,
}

impl FileRecentStorage {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl RecentStorage for FileRecentStorage {
    fn read_bytes(&self, limit: usize) -> io::Result<Option<Vec<u8>>> {
        let meta = match fs::symlink_metadata(&self.path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err(io::Error::other("Invalid recent workspaces file"));
        }
        let mut bytes = Vec::new();
        fs::File::open(&self.path)?
            .take((limit as u64) + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > limit {
            return Err(io::Error::other(
                "Recent workspaces file exceeds size limit",
            ));
        }
        Ok(Some(bytes))
    }

    fn write_bytes(&self, bytes: &[u8]) -> io::Result<()> {
        if let Ok(meta) = fs::symlink_metadata(&self.path) {
            if !meta.is_file() || meta.file_type().is_symlink() {
                return Err(io::Error::other("Invalid recent workspaces destination"));
            }
        }
        let parent = self
            .path
            .parent()
            .ok_or_else(|| io::Error::other("Recent workspaces path has no parent directory"))?;
        fs::create_dir_all(parent)?;
        let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let stem = self
            .path
            .file_stem()
            .map_or_else(|| "settings".into(), |s| s.to_string_lossy());
        let temp = parent.join(format!("{stem}.{}.{n}.tmp", std::process::id()));
        let write_result = (|| -> io::Result<()> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &self.path)?;
            Ok(())
        })();
        if write_result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        write_result
    }
}

pub fn valid_recent(text: &str) -> bool {
    !text.trim().is_empty() && text.len() <= 1024 && !text.chars().any(char::is_control)
}

pub fn read_recent_from(storage: &dyn RecentStorage) -> Vec<RecentWorkspace> {
    let Ok(Some(bytes)) = storage.read_bytes(MAX_RECENT_BYTES) else {
        return Vec::new();
    };
    let Ok(items) = serde_json::from_slice::<Vec<RecentWorkspace>>(&bytes) else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter(|r| valid_recent(&r.name) && valid_recent(&r.source) && valid_recent(&r.output))
        .take(MAX_RECENT_ITEMS)
        .collect()
}

pub fn remember_workspace_in(
    storage: &dyn RecentStorage,
    name: String,
    source: String,
    output: String,
) -> Result<(), String> {
    if !valid_recent(&name) || !valid_recent(&source) || !valid_recent(&output) {
        return Err("Invalid workspace record".into());
    }
    let mut list = read_recent_from(storage);
    list.retain(|r| !r.source.eq_ignore_ascii_case(&source));
    list.insert(
        0,
        RecentWorkspace {
            name,
            source,
            output,
        },
    );
    list.truncate(MAX_RECENT_ITEMS);
    let bytes = serde_json::to_vec(&list).map_err(|e| e.to_string())?;
    storage.write_bytes(&bytes).map_err(|e| e.to_string())
}

pub fn forget_workspace_in(storage: &dyn RecentStorage, source: &str) -> Result<(), String> {
    let mut list = read_recent_from(storage);
    list.retain(|r| !r.source.eq_ignore_ascii_case(source));
    let bytes = serde_json::to_vec(&list).map_err(|e| e.to_string())?;
    storage.write_bytes(&bytes).map_err(|e| e.to_string())
}

// ---- Typst renderer discovery with filesystem/process DI --------------------

pub use policyloop_core::workflow::PINNED_TYPST_VERSION;
pub const TYPST_EXE: &str = if cfg!(windows) { "typst.exe" } else { "typst" };
pub const PROGRAM_FILES_TYPST: &str = r"C:\Program Files\PolicyLoop\renderer\typst.exe";
const MAX_TYPST_SETTINGS_BYTES: usize = 8_192;
const MAX_TYPST_VERSION_BYTES: u64 = 4_096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TypstSource {
    Bundled,
    Configured,
    Environment,
    ProgramFiles,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TypstStatus {
    pub path: Option<String>,
    pub version: Option<String>,
    pub source: TypstSource,
    /// Why no usable Typst was found; `None` when `path` is set.
    pub reason: Option<String>,
    /// Administrator-chosen location saved in the app settings, if any.
    pub configured: Option<String>,
    /// Candidates that exist (or were explicitly named) but were rejected, in search order.
    pub rejected: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    File,
    Symlink,
    Other,
}

/// Filesystem and process access used to vet a Typst executable; tests inject a fake.
pub trait TypstProbe {
    fn kind(&self, path: &Path) -> io::Result<FileKind>;
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf>;
    /// Standard output of `<path> --version`; an error if it cannot run or exits unsuccessfully.
    fn version(&self, path: &Path) -> io::Result<String>;
}

pub struct SystemTypstProbe;

impl TypstProbe for SystemTypstProbe {
    fn kind(&self, path: &Path) -> io::Result<FileKind> {
        let meta = fs::symlink_metadata(path)?;
        Ok(if meta.file_type().is_symlink() {
            FileKind::Symlink
        } else if meta.is_file() {
            FileKind::File
        } else {
            FileKind::Other
        })
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        fs::canonicalize(path)
    }

    fn version(&self, path: &Path) -> io::Result<String> {
        use std::process::{Command, Stdio};
        use std::time::{Duration, Instant};
        let mut command = Command::new(path);
        command
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command.spawn()?;
        let deadline = Instant::now() + Duration::from_secs(10);
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "it did not answer within 10 seconds",
                ));
            }
            std::thread::sleep(Duration::from_millis(25));
        };
        let mut out = String::new();
        if let Some(stdout) = child.stdout.take() {
            stdout
                .take(MAX_TYPST_VERSION_BYTES)
                .read_to_string(&mut out)?;
        }
        if !status.success() {
            return Err(io::Error::other("it exited with an error"));
        }
        Ok(out)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypstRejection {
    /// Nothing exists at the path.
    pub missing: bool,
    pub message: String,
}

fn rejected(missing: bool, message: String) -> TypstRejection {
    TypstRejection { missing, message }
}

/// Vet one Typst executable: absolute path named `typst.exe`, a regular file that is not a
/// symbolic link, optionally inside `within`, never inside `forbidden` (the workspace folders),
/// and reporting exactly the pinned version. Only a file passing the name and file checks is run.
pub fn check_typst(
    probe: &dyn TypstProbe,
    path: &Path,
    within: Option<&Path>,
    forbidden: &[PathBuf],
) -> Result<(PathBuf, String), TypstRejection> {
    let shown = display_path(path);
    let text = path.to_string_lossy();
    if text.trim().is_empty()
        || text.len() > MAX_SHELL_PATH_LEN
        || text.chars().any(char::is_control)
    {
        return Err(rejected(
            false,
            "The Typst location is not a valid path.".into(),
        ));
    }
    if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(rejected(false, format!("{shown} is not a full path.")));
    }
    if !path
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(TYPST_EXE))
    {
        return Err(rejected(
            false,
            format!("{shown} is not Typst; choose the file named {TYPST_EXE}."),
        ));
    }
    match probe.kind(path) {
        Ok(FileKind::File) => {}
        Ok(FileKind::Symlink) => {
            return Err(rejected(
                false,
                format!("{shown} is a shortcut (symbolic link); choose the real file."),
            ))
        }
        Ok(FileKind::Other) => return Err(rejected(false, format!("{shown} is not a file."))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(rejected(true, format!("No file at {shown}.")))
        }
        Err(e) => return Err(rejected(false, format!("{shown} cannot be read: {e}."))),
    }
    let canonical = probe
        .canonicalize(path)
        .map_err(|e| rejected(false, format!("{shown} cannot be resolved: {e}.")))?;
    if !matches!(probe.kind(&canonical), Ok(FileKind::File)) {
        return Err(rejected(
            false,
            format!("{shown} does not resolve to a regular file."),
        ));
    }
    if let Some(root) = within {
        let root = probe.canonicalize(root).map_err(|e| {
            rejected(
                false,
                format!("The app's renderer folder cannot be resolved: {e}."),
            )
        })?;
        if !canonical.starts_with(&root) {
            return Err(rejected(
                false,
                format!("{shown} points outside the app's renderer folder."),
            ));
        }
    }
    for root in forbidden {
        let root = probe.canonicalize(root).unwrap_or_else(|_| root.clone());
        if canonical.starts_with(&root) {
            return Err(rejected(
                false,
                format!("{shown} is inside the workspace folders. Typst must be installed outside the private and staff folders."),
            ));
        }
    }
    let output = probe
        .version(&canonical)
        .map_err(|e| rejected(false, format!("{shown} could not report its version: {e}.")))?;
    let version: String = output.trim().chars().take(200).collect();
    if !version
        .split_whitespace()
        .any(|token| token == PINNED_TYPST_VERSION)
    {
        let found = if version.is_empty() {
            "an unknown version".to_owned()
        } else {
            format!("\u{201c}{version}\u{201d}")
        };
        return Err(rejected(
            false,
            format!("{shown} reports {found}; PolicyLoop needs Typst {PINNED_TYPST_VERSION}."),
        ));
    }
    Ok((canonical, version))
}

/// Where to look for Typst, in priority order.
#[derive(Debug, Default)]
pub struct TypstSearch {
    /// The app's resource directory; Typst is expected at `renderer/typst.exe` inside it.
    pub resource_dir: Option<PathBuf>,
    pub configured: Option<PathBuf>,
    /// `POLICYLOOP_TYPST`, when set.
    pub environment: Option<PathBuf>,
    pub program_files: Option<PathBuf>,
    /// Open workspace folders; Typst inside them is never trusted.
    pub forbidden: Vec<PathBuf>,
}

pub fn resolve_typst(probe: &dyn TypstProbe, search: &TypstSearch) -> TypstStatus {
    let candidates = [
        (
            TypstSource::Bundled,
            search
                .resource_dir
                .as_ref()
                .map(|r| r.join("renderer").join(TYPST_EXE)),
            search.resource_dir.as_deref(),
            "Bundled copy",
        ),
        (
            TypstSource::Configured,
            search.configured.clone(),
            None,
            "Chosen location",
        ),
        (
            TypstSource::Environment,
            search.environment.clone(),
            None,
            "POLICYLOOP_TYPST",
        ),
        (
            TypstSource::ProgramFiles,
            search.program_files.clone(),
            None,
            "Program Files copy",
        ),
    ];
    let configured = search.configured.as_deref().map(display_path);
    let mut rejections = Vec::new();
    for (source, path, within, label) in candidates {
        let Some(path) = path else { continue };
        match check_typst(probe, &path, within, &search.forbidden) {
            Ok((canonical, version)) => {
                return TypstStatus {
                    path: Some(display_path(&canonical)),
                    version: Some(version),
                    source,
                    reason: None,
                    configured,
                    rejected: rejections,
                }
            }
            // Bundled and installed copies are optional; a missing one is not a problem worth reporting.
            Err(r)
                if r.missing
                    && matches!(source, TypstSource::Bundled | TypstSource::ProgramFiles) => {}
            Err(r) => rejections.push(format!("{label}: {}", r.message)),
        }
    }
    let reason = if rejections.is_empty() {
        format!(
            "Typst {PINNED_TYPST_VERSION} was not found. PolicyLoop looked in its own renderer folder, the POLICYLOOP_TYPST environment variable and {PROGRAM_FILES_TYPST}. Choose the Typst location to publish PDFs."
        )
    } else {
        format!(
            "Typst {PINNED_TYPST_VERSION} was not found. {}",
            rejections.join(" ")
        )
    };
    TypstStatus {
        path: None,
        version: None,
        source: TypstSource::None,
        reason: Some(reason),
        configured,
        rejected: rejections,
    }
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
struct TypstSettings {
    schema_version: u32,
    path: Option<String>,
}

/// The administrator-chosen Typst location from the app settings (never the workspace).
/// Unreadable or invalid settings are ignored.
pub fn read_typst_setting(storage: &dyn RecentStorage) -> Option<PathBuf> {
    let bytes = storage.read_bytes(MAX_TYPST_SETTINGS_BYTES).ok()??;
    let settings: TypstSettings = serde_json::from_slice(&bytes).ok()?;
    let path = settings
        .path
        .filter(|p| settings.schema_version == 1 && valid_recent(p))?;
    Some(PathBuf::from(path))
}

/// Save (after vetting) or clear the chosen Typst location.
pub fn write_typst_setting(
    storage: &dyn RecentStorage,
    probe: &dyn TypstProbe,
    path: Option<&str>,
    forbidden: &[PathBuf],
) -> Result<(), String> {
    let path = match path.map(str::trim).filter(|p| !p.is_empty()) {
        None => None,
        Some(raw) => {
            let (canonical, _) =
                check_typst(probe, Path::new(raw), None, forbidden).map_err(|r| r.message)?;
            Some(display_path(&canonical))
        }
    };
    let bytes = serde_json::to_vec(&TypstSettings {
        schema_version: 1,
        path,
    })
    .map_err(|e| e.to_string())?;
    storage.write_bytes(&bytes).map_err(|e| e.to_string())
}

/// Canonical folders of the open workspace, if any.
pub fn workspace_roots(state: &Session) -> Result<Vec<PathBuf>, String> {
    let session = state
        .0
        .lock()
        .map_err(|_| "Session unavailable".to_string())?;
    Ok(session
        .as_ref()
        .map(|w| vec![w.source.clone(), w.output.clone()])
        .unwrap_or_default())
}

/// Vet a renderer supplied by the front end before core runs it, replacing it with the
/// canonical path. Arbitrary executables are rejected.
pub fn vet_publish_renderer(
    state: &Session,
    options: &mut PublishOptions,
    probe: &dyn TypstProbe,
) -> Result<(), String> {
    if let Some(renderer) = options.renderer.take() {
        let roots = workspace_roots(state)?;
        let (canonical, _) = check_typst(probe, &renderer, None, &roots).map_err(|r| r.message)?;
        options.renderer = Some(canonical);
    }
    Ok(())
}

pub fn cmd_pdf_publishing_status(state: &Session) -> Result<PdfPublishingStatus, String> {
    with_workspace(state, |w| w.guard.pdf_publishing_status())
}

/// Enable PDF publishing with a renderer that `resolve_typst` already vetted.
pub fn cmd_enable_pdf_publishing(
    state: &Session,
    status: &TypstStatus,
) -> Result<EnablePdfResult, String> {
    let renderer = status.path.as_deref().ok_or_else(|| {
        status
            .reason
            .clone()
            .unwrap_or_else(|| "Typst was not found".into())
    })?;
    with_workspace(state, |w| {
        w.guard.enable_pdf_publishing(Path::new(renderer), None)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use policyloop_core::{
        collections::Collection,
        publication::{InterruptedKind, StaffArtifactState},
        workflow::DocumentState,
    };
    use std::cell::RefCell;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let n = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "policyloop-tauri-test-{label}-{}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[derive(Default)]
    struct MemoryRecentStorage {
        bytes: RefCell<Option<Vec<u8>>>,
        fail_read: bool,
        fail_write: bool,
    }

    impl RecentStorage for MemoryRecentStorage {
        fn read_bytes(&self, limit: usize) -> io::Result<Option<Vec<u8>>> {
            if self.fail_read {
                return Err(io::Error::other("Simulated read error"));
            }
            let guard = self.bytes.borrow();
            match &*guard {
                None => Ok(None),
                Some(b) if b.len() > limit => Err(io::Error::other("Size limit exceeded")),
                Some(b) => Ok(Some(b.clone())),
            }
        }

        fn write_bytes(&self, bytes: &[u8]) -> io::Result<()> {
            if self.fail_write {
                return Err(io::Error::other("Simulated write error"));
            }
            *self.bytes.borrow_mut() = Some(bytes.to_vec());
            Ok(())
        }
    }

    struct FakeShell {
        calls: RefCell<Vec<(PathBuf, bool)>>,
        fail: bool,
    }

    impl FakeShell {
        fn ok() -> Self {
            Self {
                calls: RefCell::new(Vec::new()),
                fail: false,
            }
        }
    }

    impl ShellOpener for FakeShell {
        fn open(&self, target: &Path, reveal: bool) -> io::Result<()> {
            if self.fail {
                return Err(io::Error::other("Shell launch failed"));
            }
            self.calls.borrow_mut().push((target.to_path_buf(), reveal));
            Ok(())
        }
    }

    fn policy_source(id: &str, body: &str) -> String {
        format!(
            "---\nid: {id}\ntitle: Policy {id}\ncollection: policies\nreview_date: 2027-06-30\n---\n{body}\n"
        )
    }

    fn init_session_workspace(temp: &TempDir) -> (Session, PathBuf, PathBuf) {
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let session = Session::default();
        let name = cmd_initialise_workspace(
            &session,
            source.to_str().unwrap(),
            output.to_str().unwrap(),
            "Synthetic Clinic",
        )
        .unwrap();
        assert_eq!(name, "Synthetic Clinic");
        cmd_create_collection(
            &session,
            "policies",
            Collection {
                schema_version: 1,
                name: "Policies".into(),
                required_metadata: vec![],
                review_interval_months: 12,
            },
        )
        .unwrap();
        (
            session,
            fs::canonicalize(source).unwrap(),
            fs::canonicalize(output).unwrap(),
        )
    }

    // ---- 0. Typst discovery tests ------------------------------------------

    struct FakeEntry {
        kind: FileKind,
        canonical: PathBuf,
        version: Result<String, String>,
    }

    #[derive(Default)]
    struct FakeProbe {
        entries: BTreeMap<PathBuf, FakeEntry>,
        ran: RefCell<Vec<PathBuf>>,
    }

    impl FakeProbe {
        fn typst(mut self, path: &Path, version: &str) -> Self {
            self.entries.insert(
                path.to_path_buf(),
                FakeEntry {
                    kind: FileKind::File,
                    canonical: path.to_path_buf(),
                    version: Ok(version.into()),
                },
            );
            self
        }
        fn entry(
            mut self,
            path: &Path,
            kind: FileKind,
            canonical: &Path,
            version: Result<&str, &str>,
        ) -> Self {
            self.entries.insert(
                path.to_path_buf(),
                FakeEntry {
                    kind,
                    canonical: canonical.to_path_buf(),
                    version: version.map(str::to_owned).map_err(str::to_owned),
                },
            );
            self
        }
    }

    impl TypstProbe for FakeProbe {
        fn kind(&self, path: &Path) -> io::Result<FileKind> {
            if let Some(e) = self.entries.get(path) {
                return Ok(e.kind);
            }
            if self.entries.values().any(|e| e.canonical == path) {
                return Ok(FileKind::File);
            }
            Err(io::Error::new(io::ErrorKind::NotFound, "missing"))
        }
        fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
            Ok(self
                .entries
                .get(path)
                .map_or_else(|| path.to_path_buf(), |e| e.canonical.clone()))
        }
        fn version(&self, path: &Path) -> io::Result<String> {
            self.ran.borrow_mut().push(path.to_path_buf());
            let entry = self
                .entries
                .values()
                .find(|e| e.canonical == path)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "missing"))?;
            entry.version.clone().map_err(io::Error::other)
        }
    }

    fn abs(rest: &str) -> PathBuf {
        PathBuf::from(if cfg!(windows) {
            format!("C:\\{rest}")
        } else {
            format!("/{rest}")
        })
    }

    fn search() -> TypstSearch {
        TypstSearch {
            resource_dir: Some(abs("App")),
            configured: Some(abs("Tools").join(TYPST_EXE)),
            environment: Some(abs("Env").join(TYPST_EXE)),
            program_files: Some(abs("PF").join(TYPST_EXE)),
            forbidden: Vec::new(),
        }
    }

    const GOOD: &str = "typst 0.13.1 (8ace67d9)\n";

    #[test]
    fn typst_status_searches_bundled_configured_environment_then_program_files() {
        let s = search();
        let bundled = abs("App").join("renderer").join(TYPST_EXE);
        let configured = s.configured.clone().unwrap();
        let env = s.environment.clone().unwrap();
        let pf = s.program_files.clone().unwrap();
        let all = || {
            FakeProbe::default()
                .typst(&bundled, GOOD)
                .typst(&configured, GOOD)
                .typst(&env, GOOD)
                .typst(&pf, GOOD)
        };

        let status = resolve_typst(&all(), &s);
        assert_eq!(
            (status.source, status.path.clone()),
            (TypstSource::Bundled, Some(display_path(&bundled)))
        );
        assert_eq!(status.version.as_deref(), Some("typst 0.13.1 (8ace67d9)"));
        assert_eq!(
            (status.reason, status.configured),
            (None, Some(display_path(&configured)))
        );

        let probe = FakeProbe::default()
            .typst(&configured, GOOD)
            .typst(&env, GOOD)
            .typst(&pf, GOOD);
        let status = resolve_typst(&probe, &s);
        assert_eq!(
            status.source,
            TypstSource::Configured,
            "a missing bundled copy is not an error"
        );
        assert!(status.rejected.is_empty());

        let probe = FakeProbe::default()
            .typst(&configured, "typst 0.12.0 (abc)")
            .typst(&env, GOOD)
            .typst(&pf, GOOD);
        let status = resolve_typst(&probe, &s);
        assert_eq!(status.source, TypstSource::Environment);
        assert_eq!(status.rejected.len(), 1);
        assert!(
            status.rejected[0].contains("0.12.0")
                && status.rejected[0].contains("needs Typst 0.13.1"),
            "{:?}",
            status.rejected
        );

        let probe = FakeProbe::default()
            .entry(&env, FileKind::Symlink, &pf, Ok(GOOD))
            .typst(&pf, GOOD);
        let status = resolve_typst(
            &probe,
            &TypstSearch {
                configured: None,
                ..search()
            },
        );
        assert_eq!(status.source, TypstSource::ProgramFiles);
        assert!(
            status.rejected[0].contains("symbolic link"),
            "{:?}",
            status.rejected
        );
        assert_eq!(
            *probe.ran.borrow(),
            vec![pf.clone()],
            "a symbolic link is never run"
        );

        let status = resolve_typst(
            &FakeProbe::default(),
            &TypstSearch {
                configured: None,
                environment: None,
                ..search()
            },
        );
        assert_eq!(
            (status.source, status.path, status.version),
            (TypstSource::None, None, None)
        );
        let reason = status.reason.unwrap();
        assert!(
            reason.contains("was not found") && reason.contains(PROGRAM_FILES_TYPST),
            "{reason}"
        );
        assert!(status.rejected.is_empty());
    }

    #[test]
    fn typst_status_rejects_unsafe_or_wrong_candidates_with_reasons() {
        let s = search();
        let bundled = abs("App").join("renderer").join(TYPST_EXE);
        let configured = s.configured.clone().unwrap();
        let env = s.environment.clone().unwrap();

        // Bundled file that resolves outside the resource directory.
        let probe = FakeProbe::default().entry(
            &bundled,
            FileKind::File,
            &abs("Elsewhere").join(TYPST_EXE),
            Ok(GOOD),
        );
        let status = resolve_typst(
            &probe,
            &TypstSearch {
                configured: None,
                environment: None,
                program_files: None,
                ..search()
            },
        );
        assert_eq!(status.source, TypstSource::None);
        assert!(status
            .reason
            .unwrap()
            .contains("outside the app's renderer folder"));
        assert!(probe.ran.borrow().is_empty());

        // Wrong file name, relative path and directories are refused before anything runs.
        let evil = abs("Tools").join("evil.exe");
        let probe = FakeProbe::default().typst(&evil, GOOD);
        let err = check_typst(&probe, &evil, None, &[]).unwrap_err();
        assert!(
            !err.missing && err.message.contains("choose the file named"),
            "{err:?}"
        );
        assert!(check_typst(&probe, Path::new(TYPST_EXE), None, &[])
            .unwrap_err()
            .message
            .contains("not a full path"));
        let folder = abs("Folder").join(TYPST_EXE);
        let probe = probe.entry(&folder, FileKind::Other, &folder, Ok(GOOD));
        assert!(check_typst(&probe, &folder, None, &[])
            .unwrap_err()
            .message
            .contains("not a file"));
        assert!(probe.ran.borrow().is_empty());

        // Missing explicit locations are reported; failing and silent executables too.
        let status = resolve_typst(
            &FakeProbe::default(),
            &TypstSearch {
                resource_dir: None,
                program_files: None,
                ..search()
            },
        );
        assert_eq!(status.rejected.len(), 2);
        assert!(
            status.rejected.iter().all(|r| r.contains("No file at")),
            "{:?}",
            status.rejected
        );
        let probe = FakeProbe::default()
            .entry(
                &configured,
                FileKind::File,
                &configured,
                Err("it exited with an error"),
            )
            .typst(&env, "");
        let status = resolve_typst(
            &probe,
            &TypstSearch {
                resource_dir: None,
                program_files: None,
                ..search()
            },
        );
        assert_eq!(status.source, TypstSource::None);
        assert!(
            status.rejected[0].contains("could not report its version"),
            "{:?}",
            status.rejected
        );
        assert!(
            status.rejected[1].contains("unknown version"),
            "{:?}",
            status.rejected
        );

        // Typst inside the workspace folders is never trusted.
        let inside = abs("Workspace").join("private").join(TYPST_EXE);
        let probe = FakeProbe::default().typst(&inside, GOOD);
        let err =
            check_typst(&probe, &inside, None, &[abs("Workspace").join("private")]).unwrap_err();
        assert!(
            err.message.contains("inside the workspace folders"),
            "{err:?}"
        );
        assert!(probe.ran.borrow().is_empty());
    }

    #[test]
    fn typst_setting_is_vetted_before_saving_and_can_be_cleared() {
        let store = MemoryRecentStorage::default();
        let good = abs("Tools").join(TYPST_EXE);
        let old = abs("Old").join(TYPST_EXE);
        let probe = FakeProbe::default()
            .typst(&good, GOOD)
            .typst(&old, "typst 0.11.0");
        assert_eq!(read_typst_setting(&store), None);

        let err =
            write_typst_setting(&store, &probe, Some(old.to_str().unwrap()), &[]).unwrap_err();
        assert!(err.contains("needs Typst 0.13.1"), "{err}");
        assert!(
            store.bytes.borrow().is_none(),
            "a rejected location is not saved"
        );

        write_typst_setting(&store, &probe, Some(good.to_str().unwrap()), &[]).unwrap();
        assert_eq!(
            read_typst_setting(&store),
            Some(PathBuf::from(display_path(&good)))
        );
        write_typst_setting(&store, &probe, None, &[]).unwrap();
        assert_eq!(read_typst_setting(&store), None);

        *store.bytes.borrow_mut() = Some(b"{not json".to_vec());
        assert_eq!(read_typst_setting(&store), None);
        *store.bytes.borrow_mut() =
            Some(br#"{"schema_version":2,"path":"C:\\x\\typst.exe"}"#.to_vec());
        assert_eq!(
            read_typst_setting(&store),
            None,
            "unknown schema versions are ignored"
        );

        // Renderers supplied by the front end are vetted and canonicalised before core runs them.
        let session = Session::default();
        let mut options = PublishOptions {
            renderer: Some(old.clone()),
            ..Default::default()
        };
        assert!(vet_publish_renderer(&session, &mut options, &probe).is_err());
        let canonical = abs("Real").join(TYPST_EXE);
        let link_free = FakeProbe::default().entry(&good, FileKind::File, &canonical, Ok(GOOD));
        let mut options = PublishOptions {
            renderer: Some(good.clone()),
            ..Default::default()
        };
        vet_publish_renderer(&session, &mut options, &link_free).unwrap();
        assert_eq!(options.renderer, Some(canonical));
        let mut options = PublishOptions::default();
        vet_publish_renderer(&session, &mut options, &link_free).unwrap();
        assert_eq!(options.renderer, None);
    }

    /// Runs the real PDF path through the same helpers the Tauri commands use, against the
    /// Typst installed on this machine. Skips when no pinned Typst is installed.
    #[test]
    fn real_typst_publishes_pdf_through_command_layer() {
        let status = resolve_typst(
            &SystemTypstProbe,
            &TypstSearch {
                environment: std::env::var_os("POLICYLOOP_TYPST")
                    .filter(|v| !v.is_empty())
                    .map(PathBuf::from),
                program_files: cfg!(windows).then(|| PathBuf::from(PROGRAM_FILES_TYPST)),
                ..Default::default()
            },
        );
        let Some(typst) = status.path.clone() else {
            eprintln!(
                "skipping: pinned Typst 0.13.1 not available ({:?})",
                status.reason
            );
            return;
        };
        eprintln!("Typst: {typst} ({:?}, {:?})", status.version, status.source);

        let approve = |session: &Session, path: &str, id: &str, body: &str| -> [u8; 32] {
            let saved = match cmd_read_document(session, path) {
                Ok(current) => {
                    cmd_save_document(session, path, current.hash, &policy_source(id, body))
                        .unwrap()
                }
                Err(_) => with_workspace(session, |w| {
                    w.guard
                        .create_managed_document(Path::new(path), &policy_source(id, body))
                })
                .unwrap()
                .into(),
            };
            cmd_send_for_approval(session, path, saved.hash, "Reviewer").unwrap();
            cmd_approve_document(session, path, saved.hash, "Approver").unwrap();
            saved.hash
        };
        let report = |output: &Path, files: &[String]| {
            for f in files.iter().filter(|f| f.ends_with(".pdf")) {
                let bytes = fs::read(output.join(f)).unwrap();
                assert!(bytes.starts_with(b"%PDF-"));
                eprintln!("PDF in staff folder: {f} ({} bytes)", bytes.len());
            }
        };

        // New workspace with Typst found: the first publish creates HTML and PDF.
        let temp = TempDir::new("real-typst-new");
        let (session, _source, output) = init_session_workspace(&temp);
        let hash = approve(
            &session,
            "hand-hygiene.md",
            "POL-001",
            "## Purpose\n\nWash hands.",
        );
        let mut options = PublishOptions {
            renderer: Some(PathBuf::from(&typst)),
            ..Default::default()
        };
        vet_publish_renderer(&session, &mut options, &SystemTypstProbe).unwrap();
        let plan = cmd_publish_plan(&session, "hand-hygiene.md", hash, &options).unwrap();
        assert_eq!(plan.formats, ["html", "pdf"]);
        assert!(plan.pdf_unavailable_reason.is_none() && plan.can_publish);
        let published = cmd_publish_document(&session, "hand-hygiene.md", hash, &options).unwrap();
        assert_eq!(published.files.len(), 2);
        report(&output, &published.files);

        // Workspace first published without Typst: enabling PDF migrates it, then republishing includes PDF.
        let temp = TempDir::new("real-typst-enable");
        let (session, _source, output) = init_session_workspace(&temp);
        let hash = approve(
            &session,
            "a.md",
            "A",
            "## Purpose\n\nFirst published as a web page.",
        );
        let first =
            cmd_publish_document(&session, "a.md", hash, &PublishOptions::default()).unwrap();
        let html_bytes = fs::read(output.join(&first.files[0])).unwrap();
        let hash = approve(&session, "a.md", "A", "## Purpose\n\nRevised with PDF.");
        let plan = cmd_publish_plan(&session, "a.md", hash, &options).unwrap();
        assert_eq!(plan.formats, ["html"]);
        assert_eq!(
            plan.pdf_unavailable_reason.unwrap().kind,
            policyloop_core::workflow::PdfUnavailableKind::WorkspaceHtmlOnly
        );
        assert_eq!(
            cmd_pdf_publishing_status(&session).unwrap().next_step,
            policyloop_core::workflow::EnablePdfChange::Migrated
        );
        let enabled = cmd_enable_pdf_publishing(&session, &status).unwrap();
        assert_eq!(
            enabled.change,
            policyloop_core::workflow::EnablePdfChange::Migrated
        );
        assert_eq!(
            fs::read(output.join(&first.files[0])).unwrap(),
            html_bytes,
            "published web page keeps its bytes"
        );
        report(&output, &enabled.files);
        let second = cmd_publish_document(&session, "a.md", hash, &options).unwrap();
        assert_eq!((second.version, second.files.len()), (2, 2));
        report(&output, &second.files);
        assert!(cmd_interrupted_publications(&session).unwrap().is_empty());
    }

    // ---- 1. Recent-workspaces store tests ----------------------------------

    #[test]
    fn recent_workspaces_in_memory_di_dedup_cap_validation_and_forget() {
        let store = MemoryRecentStorage::default();
        assert!(read_recent_from(&store).is_empty());

        // Validation rejects blank, control characters, and > 1024 bytes.
        assert!(remember_workspace_in(&store, " ".into(), "C:\\s".into(), "C:\\o".into()).is_err());
        assert!(
            remember_workspace_in(&store, "Clinic\n".into(), "C:\\s".into(), "C:\\o".into())
                .is_err()
        );
        assert!(
            remember_workspace_in(&store, "Clinic".into(), "C:\\s\0".into(), "C:\\o".into())
                .is_err()
        );
        assert!(
            remember_workspace_in(&store, "Clinic".into(), "C:\\s".into(), "x".repeat(1025))
                .is_err()
        );
        assert!(read_recent_from(&store).is_empty());

        // Add 10 distinct workspaces -> capped at 8, newest first.
        for i in 0..10 {
            remember_workspace_in(
                &store,
                format!("Clinic {i}"),
                format!("C:\\Workspaces\\ws{i}\\private"),
                format!("C:\\Workspaces\\ws{i}\\staff"),
            )
            .unwrap();
        }
        let list = read_recent_from(&store);
        assert_eq!(list.len(), 8);
        assert_eq!(list[0].name, "Clinic 9");
        assert_eq!(list[7].name, "Clinic 2");

        // Remembering an existing source (even different ASCII case) moves it to front & updates name/output.
        remember_workspace_in(
            &store,
            "Clinic 4 Renamed".into(),
            "c:\\workspaces\\ws4\\private".into(),
            "C:\\Workspaces\\ws4\\staff-new".into(),
        )
        .unwrap();
        let list = read_recent_from(&store);
        assert_eq!(list.len(), 8);
        assert_eq!(list[0].name, "Clinic 4 Renamed");
        assert_eq!(list[0].output, "C:\\Workspaces\\ws4\\staff-new");
        assert_eq!(
            list.iter()
                .filter(|r| r
                    .source
                    .eq_ignore_ascii_case("C:\\Workspaces\\ws4\\private"))
                .count(),
            1
        );

        // Forget by case-insensitive source path.
        forget_workspace_in(&store, "C:\\WORKSPACES\\WS9\\PRIVATE").unwrap();
        let list = read_recent_from(&store);
        assert_eq!(list.len(), 7);
        assert!(!list.iter().any(|r| r.name == "Clinic 9"));

        // Corrupt JSON or read failure safely yields empty list.
        *store.bytes.borrow_mut() = Some(b"{not valid json".to_vec());
        assert!(read_recent_from(&store).is_empty());

        // Write failure returns Err.
        let failing_write = MemoryRecentStorage {
            fail_write: true,
            ..Default::default()
        };
        assert!(
            remember_workspace_in(&failing_write, "A".into(), "C:\\a".into(), "C:\\b".into())
                .is_err()
        );

        let failing_read = MemoryRecentStorage {
            fail_read: true,
            ..Default::default()
        };
        assert!(read_recent_from(&failing_read).is_empty());
    }

    #[test]
    fn recent_workspaces_file_storage_persists_and_handles_corrupt_or_oversized_files() {
        let temp = TempDir::new("recent");
        let file = temp.path().join("config").join("recent-workspaces.json");
        let store = FileRecentStorage::new(file.clone());

        assert!(read_recent_from(&store).is_empty());
        remember_workspace_in(
            &store,
            "Alpha".into(),
            "C:\\Alpha\\private".into(),
            "C:\\Alpha\\staff".into(),
        )
        .unwrap();
        remember_workspace_in(
            &store,
            "Beta".into(),
            "C:\\Beta\\private".into(),
            "C:\\Beta\\staff".into(),
        )
        .unwrap();

        let reloaded = read_recent_from(&store);
        assert_eq!(reloaded.len(), 2);
        assert_eq!(reloaded[0].name, "Beta");
        assert_eq!(reloaded[1].name, "Alpha");

        forget_workspace_in(&store, "c:\\alpha\\private").unwrap();
        let after_forget = read_recent_from(&store);
        assert_eq!(after_forget.len(), 1);
        assert_eq!(after_forget[0].name, "Beta");

        // Oversized (> 64 KiB) file is ignored cleanly without panicking.
        fs::write(&file, vec![b' '; MAX_RECENT_BYTES + 10]).unwrap();
        assert!(read_recent_from(&store).is_empty());
    }

    // ---- 2. open_in_shell path validation tests ----------------------------

    #[test]
    fn open_in_shell_allows_roots_and_rejects_traversal_and_escapes() {
        let temp = TempDir::new("shell");
        let (session, source, output) = init_session_workspace(&temp);
        let outside = temp.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let outside_file = outside.join("secret.txt");
        fs::write(&outside_file, b"secret").unwrap();

        let staff_sub = output.join("sub");
        fs::create_dir(&staff_sub).unwrap();
        let staff_file = staff_sub.join("policy.html");
        fs::write(&staff_file, b"<html>ok</html>").unwrap();

        let source_file = source.join("draft.md");
        fs::write(&source_file, b"draft").unwrap();

        let shell = FakeShell::ok();

        // Allowed: reveal source folder/file, reveal staff folder/file, open published staff file.
        cmd_open_in_shell(&session, &display_path(&source), true, &shell).unwrap();
        cmd_open_in_shell(&session, &display_path(&output), true, &shell).unwrap();
        cmd_open_in_shell(&session, &display_path(&source_file), true, &shell).unwrap();
        cmd_open_in_shell(&session, staff_file.to_str().unwrap(), true, &shell).unwrap();
        cmd_open_in_shell(&session, &display_path(&staff_file), false, &shell).unwrap();
        assert_eq!(shell.calls.borrow().len(), 5);

        // Rejected: opening (reveal=false) a directory or a private source file.
        assert!(cmd_open_in_shell(&session, &display_path(&output), false, &shell).is_err());
        assert!(cmd_open_in_shell(&session, &display_path(&source_file), false, &shell).is_err());

        // Rejected: outside workspace, relative path, empty, control char, lexical traversal `..`.
        assert!(cmd_open_in_shell(&session, outside_file.to_str().unwrap(), true, &shell).is_err());
        assert!(cmd_open_in_shell(&session, "policy.html", true, &shell).is_err());
        assert!(cmd_open_in_shell(&session, "..\\outside\\secret.txt", true, &shell).is_err());
        assert!(cmd_open_in_shell(&session, "", true, &shell).is_err());
        assert!(cmd_open_in_shell(
            &session,
            &format!("{}\0", staff_file.display()),
            true,
            &shell
        )
        .is_err());
        let traversal = format!("{}\\..\\outside\\secret.txt", display_path(&output));
        assert!(cmd_open_in_shell(&session, &traversal, true, &shell).is_err());
        let traversal_back_in = format!("{}\\sub\\..\\sub\\policy.html", display_path(&output));
        assert!(cmd_open_in_shell(&session, &traversal_back_in, true, &shell).is_err());

        // No rejected call ever reached the shell opener.
        assert_eq!(shell.calls.borrow().len(), 5);

        // Escape via directory junction (Windows) or symlink (Unix / dev-mode Windows).
        #[cfg(windows)]
        {
            let junction_out = output.join("escape_out");
            let status = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(&junction_out)
                .arg(&outside)
                .output()
                .unwrap();
            assert!(status.status.success(), "mklink /J failed: {status:?}");
            let escaped_target = junction_out.join("secret.txt");
            assert!(
                cmd_open_in_shell(&session, escaped_target.to_str().unwrap(), true, &shell)
                    .is_err()
            );

            let junction_src = output.join("escape_src");
            let status2 = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(&junction_src)
                .arg(&source)
                .output()
                .unwrap();
            assert!(status2.status.success(), "mklink /J failed: {status2:?}");
            let cross_root = junction_src.join("draft.md");
            assert!(
                cmd_open_in_shell(&session, cross_root.to_str().unwrap(), false, &shell).is_err()
            );
            assert!(
                cmd_open_in_shell(&session, cross_root.to_str().unwrap(), true, &shell).is_err()
            );

            // Junction inside staff redirecting to another folder inside staff with different name.
            let junction_inner = output.join("alias_sub");
            let status3 = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(&junction_inner)
                .arg(&staff_sub)
                .output()
                .unwrap();
            assert!(status3.status.success(), "mklink /J failed: {status3:?}");
            let aliased = junction_inner.join("policy.html");
            assert!(cmd_open_in_shell(&session, aliased.to_str().unwrap(), false, &shell).is_err());
        }
        #[cfg(unix)]
        {
            let link_out = output.join("escape_out.txt");
            std::os::unix::fs::symlink(&outside_file, &link_out).unwrap();
            assert!(
                cmd_open_in_shell(&session, link_out.to_str().unwrap(), false, &shell).is_err()
            );
            assert!(cmd_open_in_shell(&session, link_out.to_str().unwrap(), true, &shell).is_err());

            let dir_link = output.join("escape_dir");
            std::os::unix::fs::symlink(&outside, &dir_link).unwrap();
            assert!(cmd_open_in_shell(
                &session,
                dir_link.join("secret.txt").to_str().unwrap(),
                true,
                &shell
            )
            .is_err());
        }

        // Opener failure propagates cleanly.
        let failing_shell = FakeShell {
            calls: RefCell::new(Vec::new()),
            fail: true,
        };
        assert!(cmd_open_in_shell(
            &session,
            staff_file.to_str().unwrap(),
            false,
            &failing_shell
        )
        .is_err());
    }

    // ---- 3. Full command-layer workflow + failure integration test ----------

    #[test]
    fn command_layer_full_workflow_and_failure_cases() {
        let temp = TempDir::new("workflow-cmd");
        let (session, _source, output) = init_session_workspace(&temp);
        let doc_path = "hand-hygiene.md";

        // 1. Draft creation via create_policy command helper.
        let mut fields = BTreeMap::new();
        fields.insert("owner".into(), "Clinical Lead".into());
        fields.insert("review_date".into(), "2027-06-30".into());
        let created = cmd_create_policy(
            &session,
            doc_path,
            "POL-001",
            "Hand hygiene",
            "policies",
            &fields,
        )
        .unwrap();

        let summaries = cmd_document_summaries(&session, "2026-12-03").unwrap();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0].state, DocumentState::Draft);
        assert_eq!(summaries[0].live_version, None);
        assert_eq!(summaries[0].next_version, 1);

        // Save updated v1 draft.
        let v1_saved = cmd_save_document(
            &session,
            doc_path,
            created.hash,
            &policy_source("POL-001", "Version one body."),
        )
        .unwrap();

        // Failure case A: stale expected hash rejected without touching disk or staff folder.
        let stale_hash = [0u8; 32];
        assert!(cmd_save_document(
            &session,
            doc_path,
            stale_hash,
            &policy_source("POL-001", "Overwrite")
        )
        .is_err());
        assert!(cmd_send_for_approval(&session, doc_path, stale_hash, "Reviewer").is_err());
        assert_eq!(
            cmd_read_document(&session, doc_path).unwrap().hash,
            v1_saved.hash
        );
        assert_eq!(fs::read_dir(&output).unwrap().count(), 0);

        // Failure case B: unapproved publish rejected (in Draft).
        assert!(cmd_publish_plan(
            &session,
            doc_path,
            v1_saved.hash,
            &PublishOptions::default()
        )
        .is_err());
        assert!(cmd_publish_document(
            &session,
            doc_path,
            v1_saved.hash,
            &PublishOptions::default()
        )
        .is_err());
        assert_eq!(fs::read_dir(&output).unwrap().count(), 0);

        // 2. Send for approval -> return to draft -> re-send for approval.
        cmd_send_for_approval(&session, doc_path, v1_saved.hash, "Reviewer").unwrap();
        assert_eq!(
            cmd_document_summaries(&session, "2026-12-03").unwrap()[0].state,
            DocumentState::AwaitingApproval
        );
        cmd_return_document_to_draft(
            &session,
            doc_path,
            v1_saved.hash,
            "Needs minor wording check",
        )
        .unwrap();
        assert_eq!(
            cmd_document_summaries(&session, "2026-12-03").unwrap()[0].state,
            DocumentState::Draft
        );
        cmd_send_for_approval(&session, doc_path, v1_saved.hash, "Reviewer").unwrap();
        assert_eq!(
            cmd_document_summaries(&session, "2026-12-03").unwrap()[0].state,
            DocumentState::AwaitingApproval
        );
        assert!(cmd_approve_document(&session, doc_path, stale_hash, "Approver").is_err());
        assert!(cmd_publish_document(
            &session,
            doc_path,
            v1_saved.hash,
            &PublishOptions::default()
        )
        .is_err());
        assert_eq!(fs::read_dir(&output).unwrap().count(), 0);

        // 3. Approve -> Approved.
        cmd_approve_document(&session, doc_path, v1_saved.hash, "Approver").unwrap();
        assert_eq!(
            cmd_document_summaries(&session, "2026-12-03").unwrap()[0].state,
            DocumentState::Approved
        );
        assert!(
            cmd_publish_document(&session, doc_path, stale_hash, &PublishOptions::default())
                .is_err()
        );

        // 4. Plan & Publish v1 -> Published.
        let plan_v1 = cmd_publish_plan(
            &session,
            doc_path,
            v1_saved.hash,
            &PublishOptions::default(),
        )
        .unwrap();
        assert_eq!(plan_v1.version, 1);
        assert!(plan_v1.html.contains("Version one body."));
        assert_eq!(fs::read_dir(&output).unwrap().count(), 0);

        let pub_v1 = cmd_publish_document(
            &session,
            doc_path,
            v1_saved.hash,
            &PublishOptions::default(),
        )
        .unwrap();
        assert_eq!(pub_v1.version, 1);
        assert_eq!(pub_v1.files, plan_v1.files);
        let staff_file = output.join(&pub_v1.files[0]);
        let v1_bytes = fs::read(&staff_file).unwrap();
        assert!(String::from_utf8_lossy(&v1_bytes).contains("Version one body."));

        let summaries = cmd_document_summaries(&session, "2026-12-03").unwrap();
        assert_eq!(summaries[0].state, DocumentState::Published);
        assert_eq!(summaries[0].live_version, Some(1));
        assert_eq!(summaries[0].next_version, 2);

        // 5. New draft -> Send -> Approve (v1 remains live in staff folder throughout).
        let v2_saved = cmd_save_document(
            &session,
            doc_path,
            v1_saved.hash,
            &policy_source("POL-001", "Version two body."),
        )
        .unwrap();
        assert_eq!(
            cmd_document_summaries(&session, "2026-12-03").unwrap()[0].state,
            DocumentState::Draft
        );
        assert_eq!(fs::read(&staff_file).unwrap(), v1_bytes);

        cmd_send_for_approval(&session, doc_path, v2_saved.hash, "Reviewer").unwrap();
        cmd_approve_document(&session, doc_path, v2_saved.hash, "Approver").unwrap();
        assert_eq!(
            cmd_document_summaries(&session, "2026-12-03").unwrap()[0].state,
            DocumentState::Approved
        );
        assert_eq!(fs::read(&staff_file).unwrap(), v1_bytes);

        // Failure case C: prior published bytes preserved on render failure.
        let failing_theme = PublishOptions {
            theme: Some("missing-theme".into()),
            ..Default::default()
        };
        assert!(cmd_publish_document(&session, doc_path, v2_saved.hash, &failing_theme).is_err());
        assert_eq!(fs::read(&staff_file).unwrap(), v1_bytes);
        assert!(cmd_interrupted_publications(&session).unwrap().is_empty());

        // Also simulate an actual compilation failure during staging via a PDF profile + failing executable.
        cmd_create_profile_for_test(&session, "pdf_fail");
        let current_exe = std::env::current_exe().unwrap();
        let failing_pdf = PublishOptions {
            profile: Some("pdf_fail".into()),
            renderer: Some(current_exe),
            ..Default::default()
        };
        assert!(cmd_publish_document(&session, doc_path, v2_saved.hash, &failing_pdf).is_err());
        assert_eq!(
            fs::read(&staff_file).unwrap(),
            v1_bytes,
            "prior v1 bytes must survive render failure"
        );
        assert!(
            cmd_interrupted_publications(&session).unwrap().is_empty(),
            "failed staging must abort cleanly"
        );

        // Failure case D: replacement blocked when staff file was tampered externally.
        fs::write(&staff_file, b"External tamper").unwrap();
        let published = cmd_published_documents(&session, "2026-12-03").unwrap();
        assert_eq!(published[0].files[0].state, StaffArtifactState::Conflicting);
        assert!(cmd_publish_document(
            &session,
            doc_path,
            v2_saved.hash,
            &PublishOptions::default()
        )
        .is_err());
        assert_eq!(
            fs::read(&staff_file).unwrap(),
            b"External tamper",
            "tampered file must not be overwritten"
        );

        // Restore verified v1 bytes -> republish succeeds as v2.
        fs::write(&staff_file, &v1_bytes).unwrap();
        let pub_v2 = cmd_publish_document(
            &session,
            doc_path,
            v2_saved.hash,
            &PublishOptions::default(),
        )
        .unwrap();
        assert_eq!((pub_v2.version, pub_v2.previous_version), (2, Some(1)));
        assert_eq!(pub_v2.files, pub_v1.files);
        let v2_bytes = fs::read(&staff_file).unwrap();
        assert!(String::from_utf8_lossy(&v2_bytes).contains("Version two body."));
        assert_ne!(v2_bytes, v1_bytes);

        let summaries = cmd_document_summaries(&session, "2026-12-03").unwrap();
        assert_eq!(summaries[0].state, DocumentState::Published);
        assert_eq!(summaries[0].live_version, Some(2));
        assert_eq!(summaries[0].next_version, 3);
        assert!(cmd_interrupted_publications(&session).unwrap().is_empty());

        // Shell reveal & close/reopen through command layer work cleanly.
        let shell = FakeShell::ok();
        cmd_open_in_shell(&session, staff_file.to_str().unwrap(), false, &shell).unwrap();
        assert_eq!(shell.calls.borrow().len(), 1);
        cmd_close_workspace(&session).unwrap();
        assert!(cmd_workspace_status(&session).unwrap().is_none());
    }

    fn cmd_create_profile_for_test(state: &Session, name: &str) {
        with_workspace(state, |w| {
            w.guard
                .create_output_profile(&policyloop_core::publication::OutputProfile {
                    schema_version: 1,
                    name: name.into(),
                    pdf: true,
                    html: false,
                })
        })
        .unwrap();
    }

    // ---- 4. Command-layer interrupted-publishing tests ----------------------

    #[test]
    fn command_layer_interrupted_publishing_status_resume_and_rollback() {
        let temp = TempDir::new("interrupted-cmd");
        let (session, _source, output) = init_session_workspace(&temp);
        let doc_path = "a.md";
        let saved = with_workspace(&session, |w| {
            w.guard.create_managed_document(
                Path::new(doc_path),
                &policy_source("A", "Approved content"),
            )
        })
        .unwrap();
        cmd_send_for_approval(&session, doc_path, saved.hash, "Reviewer").unwrap();
        cmd_approve_document(&session, doc_path, saved.hash, "Approver").unwrap();
        let pub1 = cmd_publish_document(&session, doc_path, saved.hash, &PublishOptions::default())
            .unwrap();
        let v1_bytes = fs::read(output.join(&pub1.files[0])).unwrap();

        // Prepare a Prepared transaction and abort via cmd_publication_abort.
        cmd_create_theme(
            &session,
            "alt",
            "schema_version: 1\ntokens:\n  brand: Updated Brand\n  accent: '#123456'\n  body_size: 11\n  heading_size: 18\n",
        )
        .unwrap();
        let sel = vec![PublicationSelection {
            id: "A".into(),
            revision: 1,
        }];
        cmd_publication_prepare(&session, "prep1", "staff", "alt", &sel, None).unwrap();
        let listed = cmd_interrupted_publications(&session).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(
            (
                listed[0].kind,
                listed[0].can_resume,
                listed[0].can_roll_back
            ),
            (InterruptedKind::Prepared, false, true)
        );
        cmd_publication_abort(&session, "prep1").unwrap();
        assert!(cmd_interrupted_publications(&session).unwrap().is_empty());

        // Prepare, stage, seal, archive and reserve a Lifecycle transaction -> rollback & resume via cmd_lifecycle_apply.
        for tx in ["lc_rb", "lc_fw"] {
            cmd_publication_prepare(&session, tx, "staff", "alt", &sel, None).unwrap();
            cmd_publication_stage_html(&session, tx, &pub1.files[0], "alt").unwrap();
            cmd_publication_seal(&session, tx).unwrap();
            cmd_publication_archive(&session, tx).unwrap();
        }
        cmd_lifecycle_reserve(&session, &pub1.transaction_id, "lc_rb", false, None).unwrap();
        let listed = cmd_interrupted_publications(&session).unwrap();
        let lc_item = listed.iter().find(|i| i.transaction_id == "lc_rb").unwrap();
        assert_eq!(
            (lc_item.kind, lc_item.can_resume, lc_item.can_roll_back),
            (InterruptedKind::Lifecycle, true, true)
        );
        cmd_lifecycle_apply(&session, "lc_rb", true, false, None).unwrap();
        assert_eq!(fs::read(output.join(&pub1.files[0])).unwrap(), v1_bytes);

        cmd_lifecycle_reserve(&session, &pub1.transaction_id, "lc_fw", false, None).unwrap();
        cmd_lifecycle_apply(&session, "lc_fw", false, false, None).unwrap();
        assert!(cmd_interrupted_publications(&session).unwrap().is_empty());
        assert!(fs::read_to_string(output.join(&pub1.files[0]))
            .unwrap()
            .contains("Updated Brand"));

        // Prepare and reserve a Replacement transaction -> rollback & execute via cmd_publication_replacement_*.
        let v2_ready_bytes = fs::read(output.join(&pub1.files[0])).unwrap();
        for tx in ["rep_rb", "rep_fw"] {
            cmd_publication_prepare(&session, tx, "staff", "default", &sel, None).unwrap();
            cmd_publication_stage_html(&session, tx, &pub1.files[0], "default").unwrap();
            cmd_publication_seal(&session, tx).unwrap();
            cmd_publication_archive(&session, tx).unwrap();
        }
        cmd_publication_replacement_reserve(&session, "lc_fw", "rep_rb", None).unwrap();
        let listed = cmd_interrupted_publications(&session).unwrap();
        let rep_item = listed
            .iter()
            .find(|i| i.transaction_id == "rep_rb")
            .unwrap();
        assert_eq!(
            (rep_item.kind, rep_item.can_resume, rep_item.can_roll_back),
            (InterruptedKind::Replacement, true, true)
        );
        cmd_publication_replacement_rollback(&session, "rep_rb", None).unwrap();
        assert_eq!(
            fs::read(output.join(&pub1.files[0])).unwrap(),
            v2_ready_bytes
        );

        cmd_publication_replacement_reserve(&session, "lc_fw", "rep_fw", None).unwrap();
        cmd_publication_replacement_execute(&session, "rep_fw", None).unwrap();
        assert!(cmd_interrupted_publications(&session).unwrap().is_empty());
        assert_eq!(fs::read(output.join(&pub1.files[0])).unwrap(), v1_bytes);

        // Separate fresh workspace for CommitStarted + cmd_publication_resume and cmd_publication_commit.
        let temp2 = TempDir::new("interrupted-commit-cmd");
        let (session2, source2, output2) = init_session_workspace(&temp2);
        let saved2 = with_workspace(&session2, |w| {
            w.guard.create_managed_document(
                Path::new(doc_path),
                &policy_source("A", "Commit resume body"),
            )
        })
        .unwrap();
        cmd_send_for_approval(&session2, doc_path, saved2.hash, "Reviewer").unwrap();
        cmd_approve_document(&session2, doc_path, saved2.hash, "Approver").unwrap();
        cmd_create_theme(
            &session2,
            "default",
            "schema_version: 1\ntokens:\n  brand: Synthetic Clinic\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n",
        )
        .unwrap();
        with_workspace(&session2, |w| {
            w.guard
                .create_output_profile(&policyloop_core::publication::OutputProfile {
                    schema_version: 1,
                    name: "staff".into(),
                    pdf: false,
                    html: true,
                })
        })
        .unwrap();
        let journal =
            cmd_publication_prepare(&session2, "init_tx", "staff", "default", &sel, None).unwrap();
        let out_name = &journal.manifest.entries[0].output_name;
        cmd_publication_stage_html(&session2, "init_tx", out_name, "default").unwrap();
        cmd_publication_seal(&session2, "init_tx").unwrap();
        cmd_publication_archive(&session2, "init_tx").unwrap();
        cmd_publication_ready(&session2, "init_tx", None).unwrap();
        // Simulate interruption immediately after writing committing reservation marker.
        fs::copy(
            source2.join("publications/init_tx.ready.json"),
            source2.join("publications/init_tx.committing.json"),
        )
        .unwrap();
        let listed = cmd_interrupted_publications(&session2).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(
            (
                listed[0].kind,
                listed[0].can_resume,
                listed[0].can_roll_back
            ),
            (InterruptedKind::CommitStarted, true, false)
        );
        assert!(cmd_publication_abort(&session2, "init_tx").is_err());
        cmd_publication_resume(&session2, "init_tx", None).unwrap();
        assert!(cmd_interrupted_publications(&session2).unwrap().is_empty());
        assert!(fs::read_to_string(output2.join(out_name))
            .unwrap()
            .contains("Commit resume body"));

        // Also exercise clean cmd_publication_commit path on a fresh workspace.
        let temp3 = TempDir::new("clean-commit-cmd");
        let (session3, _source3, output3) = init_session_workspace(&temp3);
        let saved3 = with_workspace(&session3, |w| {
            w.guard.create_managed_document(
                Path::new(doc_path),
                &policy_source("A", "Clean commit body"),
            )
        })
        .unwrap();
        cmd_send_for_approval(&session3, doc_path, saved3.hash, "Reviewer").unwrap();
        cmd_approve_document(&session3, doc_path, saved3.hash, "Approver").unwrap();
        cmd_create_theme(
            &session3,
            "default",
            "schema_version: 1\ntokens:\n  brand: Synthetic Clinic\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n",
        )
        .unwrap();
        with_workspace(&session3, |w| {
            w.guard
                .create_output_profile(&policyloop_core::publication::OutputProfile {
                    schema_version: 1,
                    name: "staff".into(),
                    pdf: false,
                    html: true,
                })
        })
        .unwrap();
        let j3 = cmd_publication_prepare(&session3, "c3", "staff", "default", &sel, None).unwrap();
        let out3 = &j3.manifest.entries[0].output_name;
        cmd_publication_stage_html(&session3, "c3", out3, "default").unwrap();
        cmd_publication_seal(&session3, "c3").unwrap();
        cmd_publication_archive(&session3, "c3").unwrap();
        cmd_publication_ready(&session3, "c3", None).unwrap();
        cmd_publication_commit(&session3, "c3", None).unwrap();
        assert!(fs::read_to_string(output3.join(out3))
            .unwrap()
            .contains("Clean commit body"));
    }

    #[test]
    fn save_draft_pdf_writes_outside_workspace_and_reveals_safely() {
        let temp = TempDir::new("draft-pdf-preview");
        let (session, source, output) = init_session_workspace(&temp);
        let preview_root = temp.path().join("app-cache").join("policyloop-draft-previews");
        let shell = FakeShell::ok();

        // Happy path writes to preview_root (never source or output) and allows reveal=true only.
        let pdf = b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n%%EOF\n";
        let preview_path = cmd_save_draft_pdf(
            &session,
            &preview_root,
            "clinical/hand-hygiene.md",
            pdf,
        )
        .unwrap();
        let saved_path = PathBuf::from(&preview_path);
        assert!(saved_path.is_file());
        assert_eq!(fs::read(&saved_path).unwrap(), pdf);
        assert_eq!(fs::read_dir(&output).unwrap().count(), 0);
        assert!(!saved_path.starts_with(&output));
        assert!(!saved_path.starts_with(&source));

        cmd_open_in_shell_with_preview(&session, Some(&preview_root), &preview_path, true, &shell)
            .unwrap();
        assert_eq!(shell.calls.borrow().len(), 1);
        assert!(
            cmd_open_in_shell_with_preview(&session, Some(&preview_root), &preview_path, false, &shell)
                .is_err()
        );
        assert!(cmd_open_in_shell(&session, &preview_path, true, &shell).is_err());

        // Reject non-PDF data, traversal, and overlapping workspace roots.
        assert!(cmd_save_draft_pdf(&session, &preview_root, "doc.md", b"not-a-pdf").is_err());
        assert!(
            cmd_save_draft_pdf(&session, &preview_root, "../escape.md", pdf).is_err()
        );
        assert!(
            cmd_save_draft_pdf(&session, &output.join("nested"), "doc.md", pdf).is_err()
        );
        assert!(
            cmd_save_draft_pdf(&session, &source.join("nested"), "doc.md", pdf).is_err()
        );

        let non_pdf = preview_root.join("note.txt");
        fs::write(&non_pdf, b"text").unwrap();
        assert!(cmd_open_in_shell_with_preview(
            &session,
            Some(&preview_root),
            &display_path(&non_pdf),
            true,
            &shell
        )
        .is_err());
    }
}
