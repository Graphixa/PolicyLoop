//! Desktop workflow orchestration (ADR-015).
//!
//! Derives each document's state from existing append-only records and drives
//! approval and publication through the existing guarded primitives. This
//! module stores no state of its own: the visible version number is the rank of
//! a revision among the distinct published revisions of the document.
use crate::{
    library::metadata_field,
    locking::WriterGuard,
    publication::{OutputProfile, PublicationManifest, PublicationSelection, StaffArtifactState},
    review_dates::{classify, date, Date, ReviewStatus},
    revisions::{directory, Revision},
    theme::{Theme, ThemeTokens},
};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_REVISION_BYTES: u64 = 32 * 1024 * 1024;
const DEFAULT_PROFILE: &str = "staff";
const DEFAULT_THEME: &str = "default";

fn other(message: impl Into<String>) -> io::Error {
    io::Error::other(message.into())
}

/// User-visible lifecycle state, derived and never stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentState {
    Draft,
    AwaitingApproval,
    Approved,
    Published,
}

#[derive(Debug, serde::Serialize)]
pub struct DocumentSummary {
    pub path: PathBuf,
    pub id: Option<String>,
    pub title: String,
    pub collection: Option<String>,
    pub owner: Option<String>,
    pub review_date: Option<String>,
    pub review_status: ReviewStatus,
    pub state: DocumentState,
    /// Latest restore point number, if any.
    pub checkpoint: Option<u64>,
    /// The working file differs from the latest restore point.
    pub edited_since_checkpoint: bool,
    pub last_edited_unix: u64,
    /// Version of the revision staff can see now, if any.
    pub live_version: Option<u32>,
    pub live_revision: Option<u64>,
    pub published_count: u32,
    /// The version this document will become if published next.
    pub next_version: u32,
    pub duplicate_id: bool,
    /// Present when the history for this document could not be read.
    pub problem: Option<String>,
}

struct PublishedIndex {
    /// Distinct published revisions per document, ascending.
    revisions: BTreeMap<String, BTreeSet<u64>>,
    /// Revision staff can see now, per document.
    live: BTreeMap<String, u64>,
}

fn unix(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn valid_actor(actor: &str) -> bool {
    !actor.trim().is_empty() && actor.len() <= 240 && !actor.chars().any(char::is_control)
}

impl WriterGuard {
    fn latest_revision(&self, id: &str) -> io::Result<Option<(u64, [u8; 32])>> {
        let dir = match directory(self, id, false) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut best: Option<(u64, PathBuf)> = None;
        for (i, entry) in fs::read_dir(&dir)?.enumerate() {
            if i >= 20000 {
                return Err(other("Revision enumeration limit"));
            }
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Some(stem) = name.strip_suffix(".yaml") else { continue };
            let Ok(number) = stem.parse::<u64>() else { continue };
            if best.as_ref().is_none_or(|(b, _)| number > *b) {
                best = Some((number, entry.path()));
            }
        }
        let Some((number, path)) = best else { return Ok(None) };
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > MAX_REVISION_BYTES {
            return Err(other("Invalid revision file"));
        }
        let mut yaml = String::new();
        fs::File::open(&path)?.take(MAX_REVISION_BYTES + 1).read_to_string(&mut yaml)?;
        let revision: Revision = serde_yaml::from_str(&yaml).map_err(io::Error::other)?;
        let hash: [u8; 32] = Sha256::digest(revision.source.as_bytes()).into();
        if revision.schema_version != 1 || revision.id != id || revision.number != number || revision.hash != hash {
            return Err(other("Revision integrity failure"));
        }
        Ok(Some((number, hash)))
    }

    fn published_index(&self) -> io::Result<PublishedIndex> {
        let root = self.source.join("publications");
        let mut transactions = Vec::new();
        for (i, item) in fs::read_dir(&root)?.enumerate() {
            if i >= 20000 {
                return Err(other("Publication enumeration limit"));
            }
            let item = item?;
            if let Some(id) = item.file_name().to_str().and_then(|n| n.strip_suffix(".committed.json")) {
                transactions.push(id.to_owned());
            }
        }
        let mut revisions: BTreeMap<String, BTreeSet<u64>> = BTreeMap::new();
        for transaction in &transactions {
            for entry in self.committed_publication(transaction)?.manifest.entries {
                revisions.entry(entry.id).or_default().insert(entry.revision);
            }
        }
        let mut live = BTreeMap::new();
        for transaction in self.current_publications()? {
            for entry in self.committed_publication(&transaction)?.manifest.entries {
                live.insert(entry.id, entry.revision);
            }
        }
        Ok(PublishedIndex { revisions, live })
    }

    fn derive_state(&self, id: Option<&str>, hash: [u8; 32], live: Option<u64>) -> io::Result<(DocumentState, Option<u64>, bool)> {
        let Some(id) = id else { return Ok((DocumentState::Draft, None, true)) };
        let Some((number, checkpoint_hash)) = self.latest_revision(id)? else {
            return Ok((DocumentState::Draft, None, true));
        };
        if checkpoint_hash != hash {
            return Ok((DocumentState::Draft, Some(number), true));
        }
        let state = if live == Some(number) {
            DocumentState::Published
        } else if self.approved_snapshot(id, number).is_ok() {
            DocumentState::Approved
        } else if self.review_request(id, number)?.is_some() && !self.returned(id, number)? {
            DocumentState::AwaitingApproval
        } else {
            DocumentState::Draft
        };
        Ok((state, Some(number), false))
    }

    fn summarise(&self, path: &Path, duplicate_id: bool, index: &PublishedIndex, today: Date) -> io::Result<(DocumentSummary, [u8; 32])> {
        let snapshot = self.read_document(path)?;
        let id = metadata_field(&snapshot.text, "id");
        let title = metadata_field(&snapshot.text, "title")
            .unwrap_or_else(|| path.file_stem().unwrap_or_default().to_string_lossy().into_owned());
        let review_date = metadata_field(&snapshot.text, "review_date");
        let review_status = classify(review_date.as_deref(), today);
        let last_edited_unix = fs::metadata(self.source.join("content").join(path))
            .and_then(|m| m.modified())
            .map_or(0, unix);
        let published: Vec<u64> = id
            .as_ref()
            .and_then(|i| index.revisions.get(i))
            .map(|set| set.iter().copied().collect())
            .unwrap_or_default();
        let live_revision = id.as_ref().and_then(|i| index.live.get(i)).copied();
        let live_version = live_revision
            .and_then(|r| published.iter().position(|p| *p == r))
            .map(|p| p as u32 + 1);
        let (state, checkpoint, edited_since_checkpoint, problem) = match self.derive_state(id.as_deref(), snapshot.hash, live_revision) {
            Ok((state, checkpoint, edited)) => (state, checkpoint, edited, None),
            Err(e) => (DocumentState::Draft, None, true, Some(e.to_string())),
        };
        let published_count = published.len() as u32;
        Ok((
            DocumentSummary {
                path: path.to_path_buf(),
                id,
                title,
                collection: metadata_field(&snapshot.text, "collection"),
                owner: metadata_field(&snapshot.text, "owner"),
                review_date,
                review_status,
                state,
                checkpoint,
                edited_since_checkpoint,
                last_edited_unix,
                live_version,
                live_revision,
                published_count,
                next_version: published_count + 1,
                duplicate_id,
                problem,
            },
            snapshot.hash,
        ))
    }

    /// Create a new draft from the collection's template default (custom first),
    /// falling back to the built-in policy skeleton when no default has been chosen.
    pub fn create_policy(
        &self,
        path: &Path,
        id: &str,
        title: &str,
        collection: &str,
        fields: &std::collections::BTreeMap<String, String>,
    ) -> io::Result<crate::documents::DocumentSnapshot> {
        if let Some(custom) = self.custom_template_default(collection)? {
            return self.create_custom_draft(path, &custom, id, title, collection, fields);
        }
        let template = self.template_default(collection)?.unwrap_or(crate::templates::Template::Policy);
        self.create_template_draft(path, template, id, title, collection, fields)
    }

    /// Summaries for the whole library. `today` is the caller's local date (`YYYY-MM-DD`).
    pub fn document_summaries(&self, today: &str) -> io::Result<Vec<DocumentSummary>> {
        let today = date(today).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid reporting date"))?;
        let index = self.published_index()?;
        let mut out = Vec::new();
        for entry in self.list_documents()? {
            out.push(self.summarise(&entry.path, entry.duplicate_id, &index, today)?.0);
        }
        out.sort_by(|a, b| b.last_edited_unix.cmp(&a.last_edited_unix).then_with(|| a.path.cmp(&b.path)));
        Ok(out)
    }

    fn one(&self, path: &Path, expected: [u8; 32]) -> io::Result<(DocumentSummary, String)> {
        let index = self.published_index()?;
        let today = date("2000-01-01").ok_or_else(|| other("Invalid date"))?;
        let (summary, hash) = self.summarise(path, false, &index, today)?;
        if hash != expected {
            return Err(other("Document changed externally"));
        }
        if let Some(problem) = &summary.problem {
            return Err(other(format!("History for this document cannot be read: {problem}")));
        }
        let id = summary.id.clone().ok_or_else(|| other("Missing ID"))?;
        Ok((summary, id))
    }

    /// Draft -> Awaiting approval. Records a restore point and an approval request.
    pub fn send_for_approval(&self, path: &Path, expected: [u8; 32], reviewer: &str) -> io::Result<u64> {
        if !valid_actor(reviewer) {
            return Err(other("Invalid administrator name"));
        }
        let (summary, id) = self.one(path, expected)?;
        if summary.state != DocumentState::Draft {
            return Err(other("Only a draft can be sent for approval"));
        }
        let snapshot = self.read_document(path)?;
        self.validate_managed_document(path, &snapshot.text, true)?;
        crate::approval::ensure_approvable_source(&snapshot.text)?;
        let reuse = match self.latest_revision(&id)? {
            Some((number, hash)) if hash == snapshot.hash && self.review_request(&id, number)?.is_none() => Some(number),
            _ => None,
        };
        let number = match reuse {
            Some(number) => number,
            None => self.checkpoint(path, expected, "Sent for approval")?.number,
        };
        self.request_review(&id, number, reviewer)?;
        Ok(number)
    }

    /// Awaiting approval -> Approved. Freezes the exact restore point that was sent.
    pub fn approve_document(&self, path: &Path, expected: [u8; 32], actor: &str) -> io::Result<u64> {
        if !valid_actor(actor) {
            return Err(other("Invalid administrator name"));
        }
        let (summary, id) = self.one(path, expected)?;
        if summary.state != DocumentState::AwaitingApproval {
            return Err(other("Only a document awaiting approval can be approved"));
        }
        let number = summary.checkpoint.ok_or_else(|| other("Missing restore point"))?;
        if self.approval_candidate(&id, number).is_err() {
            self.capture_approval_candidate(path, number, expected, actor)?;
        }
        let digest = self.approval_candidate_digest(&id, number)?;
        self.finalise_approval(&id, number, digest, actor)?;
        Ok(number)
    }

    /// Awaiting approval or Approved -> Draft. History is kept; published revisions cannot be returned.
    pub fn return_document_to_draft(&self, path: &Path, expected: [u8; 32], reason: &str) -> io::Result<()> {
        let (summary, id) = self.one(path, expected)?;
        if !matches!(summary.state, DocumentState::AwaitingApproval | DocumentState::Approved) {
            return Err(other("Only a document awaiting approval or approved can be returned to draft"));
        }
        let number = summary.checkpoint.ok_or_else(|| other("Missing restore point"))?;
        self.return_to_draft(&id, number, reason)?;
        Ok(())
    }

    fn ensure_default_theme(&self, name: &str, brand: Option<&str>) -> io::Result<()> {
        if self.load_themes()?.contains_key(name) {
            return Ok(());
        }
        if name != DEFAULT_THEME {
            return Err(other("Missing theme"));
        }
        let brand = brand
            .map(str::trim)
            .filter(|b| !b.is_empty() && b.len() <= 240 && !b.chars().any(char::is_control))
            .unwrap_or("PolicyLoop");
        self.create_theme(
            DEFAULT_THEME,
            Theme {
                schema_version: 1,
                extends: None,
                tokens: ThemeTokens {
                    brand: Some(brand.into()),
                    accent: Some("#245b59".into()),
                    body_size: Some(11),
                    heading_size: Some(18),
                    ..Default::default()
                },
            },
        )
    }

    fn ensure_default_profile(&self, name: &str, pdf: bool) -> io::Result<()> {
        match self.output_profile(name) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.create_output_profile(&OutputProfile { schema_version: 1, name: name.into(), pdf, html: true })
            }
            Err(e) => Err(e),
        }
    }

    /// Current publication for the profile this workspace publishes with, if any.
    fn publication_target(&self, options: &PublishOptions) -> io::Result<(String, Option<(String, PublicationManifest)>)> {
        let mut current: Vec<(String, PublicationManifest)> = Vec::new();
        for transaction in self.current_publications()? {
            let manifest = self.committed_publication(&transaction)?.manifest;
            current.push((transaction, manifest));
        }
        let profile = match &options.profile {
            Some(profile) => profile.clone(),
            None => current.first().map_or_else(|| DEFAULT_PROFILE.to_owned(), |(_, m)| m.profile.clone()),
        };
        let previous = current.into_iter().find(|(_, m)| m.profile.eq_ignore_ascii_case(&profile));
        Ok((profile, previous))
    }

    /// Read-only description of what publishing would do, including the rendered page.
    /// Creates only the private default theme when none exists yet.
    pub fn publish_plan(&self, path: &Path, expected: [u8; 32], options: &PublishOptions) -> io::Result<PublishPlan> {
        let (summary, id) = self.one(path, expected)?;
        if summary.state != DocumentState::Approved {
            return Err(other("Only an approved document can be published"));
        }
        let revision = summary.checkpoint.ok_or_else(|| other("Missing approved revision"))?;
        let theme = options.theme.as_deref().unwrap_or(DEFAULT_THEME);
        self.ensure_default_theme(theme, options.brand.as_deref())?;
        let (profile_name, previous) = self.publication_target(options)?;
        let profile = match self.output_profile(&profile_name) {
            Ok(profile) => profile,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                OutputProfile { schema_version: 1, name: profile_name.clone(), pdf: options.renderer.is_some(), html: true }
            }
            Err(e) => return Err(e),
        };
        let mut formats = Vec::new();
        let mut files = Vec::new();
        for (enabled, extension) in [(profile.html, "html"), (profile.pdf, "pdf")] {
            if enabled {
                formats.push(extension.to_owned());
                files.push(profile.filename(&id, extension)?);
            }
        }
        if profile.pdf && options.renderer.is_none() {
            return Err(other("PDF publishing needs the bundled renderer, which was not found"));
        }
        let preview = self.preview_approved(&id, revision, theme)?;
        Ok(PublishPlan {
            id,
            revision,
            version: summary.next_version,
            previous_version: summary.live_version,
            profile: profile_name,
            formats,
            files,
            output_folder: self.output.clone(),
            replaces_existing: previous.is_some() && summary.live_version.is_some(),
            html: preview.html,
        })
    }

    fn next_transaction_id(&self) -> io::Result<String> {
        let millis = SystemTime::now().duration_since(UNIX_EPOCH).map_err(io::Error::other)?.as_millis();
        let dir = self.source.join("publications");
        let base = format!("pub-{millis}");
        if fs::symlink_metadata(dir.join(format!("{base}.prepared.json"))).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
            return Ok(base);
        }
        for n in 1..1000u32 {
            let candidate = format!("{base}-{n}");
            if fs::symlink_metadata(dir.join(format!("{candidate}.prepared.json"))).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
                return Ok(candidate);
            }
        }
        Err(other("Unable to allocate unique publication transaction ID"))
    }

    /// Approved -> Published. Prepares a successor of the current publication that
    /// contains this document's approved revision, stages and verifies it, then
    /// commits it (first publication) or applies the changed-set lifecycle.
    /// Staff output is untouched until the final step; a failed build is aborted.
    pub fn publish_document(&self, path: &Path, expected: [u8; 32], options: &PublishOptions) -> io::Result<PublishResult> {
        let (summary, id) = self.one(path, expected)?;
        if summary.state != DocumentState::Approved {
            return Err(other("Only an approved document can be published"));
        }
        let revision = summary.checkpoint.ok_or_else(|| other("Missing approved revision"))?;
        let renderer = options.renderer.as_deref();
        let theme = options.theme.as_deref().unwrap_or(DEFAULT_THEME);
        self.ensure_default_theme(theme, options.brand.as_deref())?;

        let (profile, previous) = self.publication_target(options)?;
        self.ensure_default_profile(&profile, renderer.is_some())?;

        let mut selected: BTreeMap<String, u64> = BTreeMap::new();
        if let Some((_, manifest)) = &previous {
            for entry in &manifest.entries {
                selected.insert(entry.id.clone(), entry.revision);
            }
        }
        selected.insert(id.clone(), revision);
        let selection: Vec<PublicationSelection> =
            selected.into_iter().map(|(id, revision)| PublicationSelection { id, revision }).collect();

        let transaction = self.next_transaction_id()?;
        let staged = (|| -> io::Result<Vec<String>> {
            let journal = self.prepare_selected_publication(&transaction, &profile, theme, &selection, renderer)?;
            for entry in &journal.manifest.entries {
                if entry.output_name.ends_with(".html") {
                    self.stage_approved_html(&transaction, &entry.output_name, theme)?;
                } else {
                    let renderer = renderer.ok_or_else(|| other("PDF publishing needs the bundled renderer"))?;
                    self.stage_approved_pdf(&transaction, &entry.output_name, theme, renderer)?;
                }
            }
            self.seal_publication_stage(&transaction)?;
            self.archive_sealed_stage(&transaction)?;
            self.mark_publication_ready_with_renderer(&transaction, renderer)?;
            Ok(journal.manifest.entries.iter().filter(|e| e.id == id).map(|e| e.output_name.clone()).collect())
        })();
        let files = match staged {
            Ok(files) => files,
            Err(e) => {
                let _ = self.abort_publication(&transaction);
                return Err(e);
            }
        };
        let committed = match &previous {
            None => self.commit_new_publication(&transaction, renderer),
            Some((previous, _)) => {
                let reserved = self.reserve_lifecycle(previous, &transaction, false, renderer);
                match reserved {
                    Ok(()) => self.apply_lifecycle(&transaction, false, false, renderer),
                    Err(e) => {
                        let _ = self.abort_publication(&transaction);
                        Err(e)
                    }
                }
            }
        };
        committed.map_err(|e| other(format!("{e} (publication {transaction} needs recovery if it was interrupted)")))?;

        let index = self.published_index()?;
        let published: Vec<u64> = index.revisions.get(&id).map(|s| s.iter().copied().collect()).unwrap_or_default();
        let version = published.iter().position(|r| *r == revision).map_or(0, |p| p as u32 + 1);
        Ok(PublishResult {
            transaction_id: transaction,
            id,
            revision,
            version,
            previous_version: summary.live_version,
            files,
            output_folder: self.output.clone(),
        })
    }

    /// Current staff-visible documents with the state of each staff file. Read-only.
    pub fn published_documents(&self, today: &str) -> io::Result<Vec<PublishedDocument>> {
        let today = date(today).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid reporting date"))?;
        let index = self.published_index()?;
        let mut out: BTreeMap<String, PublishedDocument> = BTreeMap::new();
        for transaction in self.current_publications()? {
            let journal = self.committed_publication(&transaction)?;
            let states: BTreeMap<String, StaffArtifactState> =
                self.inspect_staff_publication(&transaction)?.into_iter().map(|s| (s.output_name, s.state)).collect();
            let published_at = fs::metadata(self.source.join("publications").join(format!("{transaction}.committed.json")))
                .and_then(|m| m.modified())
                .map_or(0, unix);
            for entry in journal.manifest.entries {
                let versions: Vec<u64> = index.revisions.get(&entry.id).map(|s| s.iter().copied().collect()).unwrap_or_default();
                let file = PublishedFile {
                    path: self.output.join(&entry.output_name),
                    state: states.get(&entry.output_name).copied().unwrap_or(StaffArtifactState::Missing),
                    output_name: entry.output_name.clone(),
                };
                if let Some(existing) = out.get_mut(&entry.id) {
                    existing.files.push(file);
                    continue;
                }
                let source = self.approved_snapshot(&entry.id, entry.revision).ok().map(|(c, _)| c.source);
                let field = |name: &str| source.as_deref().and_then(|s| metadata_field(s, name));
                let review_date = field("review_date");
                out.insert(
                    entry.id.clone(),
                    PublishedDocument {
                        title: field("title").unwrap_or_else(|| entry.id.clone()),
                        collection: field("collection"),
                        owner: field("owner"),
                        review_status: classify(review_date.as_deref(), today),
                        review_date,
                        revision: entry.revision,
                        version: versions.iter().position(|r| *r == entry.revision).map_or(0, |p| p as u32 + 1),
                        transaction_id: transaction.clone(),
                        published_at_unix: published_at,
                        files: vec![file],
                        id: entry.id,
                    },
                );
            }
        }
        let mut list: Vec<PublishedDocument> = out.into_values().collect();
        list.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
        Ok(list)
    }
}

#[derive(Debug, Default, serde::Deserialize)]
pub struct PublishOptions {
    pub brand: Option<String>,
    pub renderer: Option<PathBuf>,
    pub profile: Option<String>,
    pub theme: Option<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct PublishPlan {
    pub id: String,
    pub revision: u64,
    /// The version this document becomes when published.
    pub version: u32,
    pub previous_version: Option<u32>,
    pub profile: String,
    pub formats: Vec<String>,
    pub files: Vec<String>,
    pub output_folder: PathBuf,
    pub replaces_existing: bool,
    /// Rendered approved page, for the preview step.
    pub html: String,
}

#[derive(Debug, serde::Serialize)]
pub struct PublishResult {
    pub transaction_id: String,
    pub id: String,
    pub revision: u64,
    pub version: u32,
    pub previous_version: Option<u32>,
    pub files: Vec<String>,
    pub output_folder: PathBuf,
}

#[derive(Debug, serde::Serialize)]
pub struct PublishedFile {
    pub output_name: String,
    pub path: PathBuf,
    pub state: StaffArtifactState,
}

#[derive(Debug, serde::Serialize)]
pub struct PublishedDocument {
    pub id: String,
    pub title: String,
    pub collection: Option<String>,
    pub owner: Option<String>,
    pub review_date: Option<String>,
    pub review_status: ReviewStatus,
    pub revision: u64,
    pub version: u32,
    pub transaction_id: String,
    pub published_at_unix: u64,
    pub files: Vec<PublishedFile>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{collections::Collection, workspace::Workspace};

    fn workspace() -> (tempfile::TempDir, WriterGuard) {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("private");
        let output = temp.path().join("staff");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&output).unwrap();
        let workspace = Workspace::initialise(&source, &output, "Synthetic Clinic").unwrap();
        let guard = WriterGuard::acquire(&workspace).unwrap();
        guard
            .create_collection("policies", Collection { schema_version: 1, name: "Policies".into(), required_metadata: vec![], review_interval_months: 12 })
            .unwrap();
        (temp, guard)
    }

    fn source(id: &str, body: &str) -> String {
        format!("---\nid: {id}\ntitle: Policy {id}\ncollection: policies\nreview_date: 2026-11-01\n---\n{body}\n")
    }

    fn summary(guard: &WriterGuard, id: &str) -> DocumentSummary {
        guard.document_summaries("2026-12-02").unwrap().into_iter().find(|s| s.id.as_deref() == Some(id)).unwrap()
    }

    #[test]
    fn version_changes_only_on_publish_and_state_follows_workflow() {
        let (temp, guard) = workspace();
        let path = Path::new("a.md");
        let saved = guard.create_managed_document(path, &source("A", "First body.")).unwrap();
        let s = summary(&guard, "A");
        assert_eq!((s.state, s.checkpoint, s.live_version, s.next_version), (DocumentState::Draft, None, None, 1));
        assert_eq!(s.review_status, ReviewStatus::Overdue);

        // Saving never changes the version.
        let saved = guard.replace_managed_document(path, saved.hash, &source("A", "Second body.")).unwrap();
        assert_eq!(summary(&guard, "A").next_version, 1);

        assert!(guard.send_for_approval(path, [0; 32], "Admin").is_err());
        let number = guard.send_for_approval(path, saved.hash, "Admin").unwrap();
        assert_eq!(number, 1);
        assert_eq!(summary(&guard, "A").state, DocumentState::AwaitingApproval);
        assert!(guard.send_for_approval(path, saved.hash, "Admin").is_err(), "cannot send twice");
        assert!(guard.publish_document(path, saved.hash, &PublishOptions::default()).is_err(), "cannot publish before approval");
        assert_eq!(fs::read_dir(temp.path().join("staff")).unwrap().count(), 0);

        // Return to draft keeps history and lets the administrator send again.
        guard.return_document_to_draft(path, saved.hash, "Needs a clearer scope").unwrap();
        assert_eq!(summary(&guard, "A").state, DocumentState::Draft);
        assert_eq!(guard.send_for_approval(path, saved.hash, "Admin").unwrap(), 2);

        assert_eq!(guard.approve_document(path, saved.hash, "Admin").unwrap(), 2);
        let s = summary(&guard, "A");
        assert_eq!((s.state, s.published_count, s.next_version), (DocumentState::Approved, 0, 1));

        // Editing an approved document starts a new draft; approval is kept in history.
        let edited = guard.replace_managed_document(path, saved.hash, &source("A", "Edited after approval.")).unwrap();
        assert_eq!(summary(&guard, "A").state, DocumentState::Draft);
        guard.replace_managed_document(path, edited.hash, &source("A", "Second body.")).unwrap();
        assert_eq!(summary(&guard, "A").state, DocumentState::Approved);

        let options = PublishOptions { brand: Some("Synthetic Clinic".into()), ..Default::default() };
        let plan = guard.publish_plan(path, saved.hash, &options).unwrap();
        assert_eq!((plan.version, plan.previous_version, plan.replaces_existing), (1, None, false));
        assert_eq!(plan.formats, vec!["html".to_owned()]);
        assert!(plan.html.contains("Second body."));
        assert_eq!(fs::read_dir(temp.path().join("staff")).unwrap().count(), 0, "planning never writes to the staff folder");
        let result = guard.publish_document(path, saved.hash, &options).unwrap();
        assert_eq!(plan.files, result.files);
        assert_eq!((result.version, result.previous_version), (1, None));
        assert_eq!(result.files.len(), 1);
        let html = fs::read_to_string(temp.path().join("staff").join(&result.files[0])).unwrap();
        assert!(html.contains("Second body."));
        let s = summary(&guard, "A");
        assert_eq!((s.state, s.live_version, s.published_count, s.next_version), (DocumentState::Published, Some(1), 1, 2));

        // A new draft keeps v1 live and does not change the version until it is published.
        let draft = guard.replace_managed_document(path, saved.hash, &source("A", "Third body.")).unwrap();
        let s = summary(&guard, "A");
        assert_eq!((s.state, s.live_version, s.next_version), (DocumentState::Draft, Some(1), 2));
        assert!(fs::read_to_string(temp.path().join("staff").join(&result.files[0])).unwrap().contains("Second body."));

        guard.send_for_approval(path, draft.hash, "Admin").unwrap();
        guard.approve_document(path, draft.hash, "Admin").unwrap();
        let second = guard.publish_document(path, draft.hash, &options).unwrap();
        assert_eq!((second.version, second.previous_version), (2, Some(1)));
        assert_eq!(second.files, result.files, "stable staff file name across versions");
        let html = fs::read_to_string(temp.path().join("staff").join(&second.files[0])).unwrap();
        assert!(html.contains("Third body.") && !html.contains("Second body."));
        let s = summary(&guard, "A");
        assert_eq!((s.state, s.live_version, s.published_count, s.next_version), (DocumentState::Published, Some(2), 2, 3));
    }

    #[test]
    fn publishing_a_second_document_keeps_the_first_unchanged() {
        let (temp, guard) = workspace();
        let mut files = Vec::new();
        for (name, id) in [("a.md", "A"), ("b.md", "B")] {
            let path = Path::new(name);
            let saved = guard.create_managed_document(path, &source(id, &format!("Body {id}."))).unwrap();
            guard.send_for_approval(path, saved.hash, "Admin").unwrap();
            guard.approve_document(path, saved.hash, "Admin").unwrap();
            let result = guard.publish_document(path, saved.hash, &PublishOptions::default()).unwrap();
            assert_eq!(result.version, 1);
            files.push(result.files[0].clone());
            if id == "A" {
                assert_eq!(files.len(), 1);
            }
        }
        let staff = temp.path().join("staff");
        assert_eq!(fs::read_dir(&staff).unwrap().count(), 2);
        assert!(fs::read_to_string(staff.join(&files[0])).unwrap().contains("Body A."));
        assert!(fs::read_to_string(staff.join(&files[1])).unwrap().contains("Body B."));

        let published = guard.published_documents("2026-12-02").unwrap();
        assert_eq!(published.len(), 2);
        assert!(published.iter().all(|d| d.version == 1 && d.files.iter().all(|f| f.state == StaffArtifactState::Matching)));
        assert_eq!(published[0].title, "Policy A");

        // A change outside the app is reported, not hidden.
        fs::write(staff.join(&files[0]), b"Tampered").unwrap();
        let published = guard.published_documents("2026-12-02").unwrap();
        assert_eq!(published[0].files[0].state, StaffArtifactState::Conflicting);
        let path = Path::new("a.md");
        let current = guard.read_document(path).unwrap();
        let edited = guard.replace_managed_document(path, current.hash, &source("A", "Body A, revised.")).unwrap();
        guard.send_for_approval(path, edited.hash, "Admin").unwrap();
        guard.approve_document(path, edited.hash, "Admin").unwrap();
        let blocked = guard.publish_document(path, edited.hash, &PublishOptions::default());
        assert!(blocked.is_err(), "a changed staff file blocks replacement");
        assert_eq!(fs::read(staff.join(&files[0])).unwrap(), b"Tampered");
        assert_eq!(summary(&guard, "A").state, DocumentState::Approved);
    }

    #[test]
    fn rejects_unrenderable_documents_before_approval() {
        let (_temp, guard) = workspace();
        let path = Path::new("c.md");
        let saved = guard.create_managed_document(path, &source("C", "See [local](./other.md).")).unwrap();
        let err = guard.send_for_approval(path, saved.hash, "Admin").unwrap_err();
        assert!(err.to_string().contains("Unrenderable"), "{err}");
        assert_eq!(summary(&guard, "C").checkpoint, None);
    }

    #[test]
    fn new_policy_works_without_a_template_default_and_starts_as_an_unpublished_draft() {
        let (_temp, guard) = workspace();
        let mut fields = std::collections::BTreeMap::new();
        fields.insert("owner".to_string(), "Practice manager".to_string());
        fields.insert("review_date".to_string(), "2027-06-30".to_string());
        guard.create_policy(Path::new("hand-hygiene.md"), "POL-001", "Hand hygiene", "policies", &fields).unwrap();
        let s = summary(&guard, "POL-001");
        assert_eq!((s.state, s.live_version, s.next_version), (DocumentState::Draft, None, 1));
        assert_eq!(s.title, "Hand hygiene");
        assert_eq!(s.owner.as_deref(), Some("Practice manager"));
        assert_eq!(s.review_date.as_deref(), Some("2027-06-30"));
        assert!(guard.create_policy(Path::new("again.md"), "POL-001", "Again", "unknown-collection", &fields).is_err());
    }

    #[test]
    fn publishes_single_document_with_pdf_when_typst_available() {
        let Some(executable) = crate::render::pinned_typst_executable() else {
            eprintln!("skipping: pinned Typst 0.13.1 not available");
            return;
        };
        let (temp, guard) = workspace();
        let path = Path::new("pdf-policy.md");
        let saved = guard.create_managed_document(path, &source("PDF-1", "## Purpose\n\nApproved **PDF** policy.")).unwrap();
        guard.send_for_approval(path, saved.hash, "Admin").unwrap();
        guard.approve_document(path, saved.hash, "Admin").unwrap();

        let options = PublishOptions {
            brand: Some("Synthetic Clinic".into()),
            renderer: Some(executable.clone()),
            ..Default::default()
        };
        let plan = guard.publish_plan(path, saved.hash, &options).unwrap();
        assert_eq!(plan.version, 1);
        assert_eq!(plan.formats, vec!["html".to_owned(), "pdf".to_owned()]);
        assert_eq!(plan.files.len(), 2);
        assert!(plan.files.iter().any(|f| f.ends_with(".html")));
        assert!(plan.files.iter().any(|f| f.ends_with(".pdf")));
        assert_eq!(fs::read_dir(temp.path().join("staff")).unwrap().count(), 0);

        let start = std::time::Instant::now();
        let result = guard.publish_document(path, saved.hash, &options).unwrap();
        let first_elapsed = start.elapsed();
        eprintln!("workflow single-document PDF publish (v1) elapsed={first_elapsed:?}");

        assert_eq!(result.version, 1);
        assert_eq!(result.files, plan.files);
        let staff = temp.path().join("staff");
        let pdf_name = result.files.iter().find(|f| f.ends_with(".pdf")).unwrap();
        let html_name = result.files.iter().find(|f| f.ends_with(".html")).unwrap();
        let pdf_bytes = fs::read(staff.join(pdf_name)).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
        assert!(pdf_bytes.len() > 64);
        assert!(String::from_utf8_lossy(&fs::read(staff.join(html_name)).unwrap()).contains("Approved"));

        let published = guard.published_documents("2026-12-03").unwrap();
        assert_eq!(published.len(), 1);
        assert_eq!(published[0].version, 1);
        assert_eq!(published[0].files.len(), 2);
        assert!(published[0].files.iter().all(|f| f.state == StaffArtifactState::Matching));

        // New draft -> approve -> republish v2 with PDF keeps stable names and updates staff output.
        let v2_draft = guard.replace_managed_document(path, saved.hash, &source("PDF-1", "## Purpose\n\nUpdated **v2 PDF** policy.")).unwrap();
        guard.send_for_approval(path, v2_draft.hash, "Admin").unwrap();
        guard.approve_document(path, v2_draft.hash, "Admin").unwrap();
        let start_v2 = std::time::Instant::now();
        let second = guard.publish_document(path, v2_draft.hash, &options).unwrap();
        let second_elapsed = start_v2.elapsed();
        eprintln!("workflow single-document PDF publish (v2 lifecycle) elapsed={second_elapsed:?}");

        assert_eq!((second.version, second.previous_version), (2, Some(1)));
        assert_eq!(second.files, result.files);
        let html_v2 = fs::read_to_string(staff.join(html_name)).unwrap();
        assert!(html_v2.contains("Updated"));
        let pdf_v2 = fs::read(staff.join(pdf_name)).unwrap();
        assert!(pdf_v2.starts_with(b"%PDF-") && pdf_v2 != pdf_bytes);
        let s = summary(&guard, "PDF-1");
        assert_eq!((s.state, s.live_version, s.next_version), (DocumentState::Published, Some(2), 3));
    }
}
