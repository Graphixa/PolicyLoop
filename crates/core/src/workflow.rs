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
const PDF_SUCCESSOR_SUFFIX: &str = "-pdf";
/// Typst release PolicyLoop is tested and packaged with; other versions are rejected.
pub const PINNED_TYPST_VERSION: &str = "0.13.1";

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
        let source_path = format!("content/{}", path.to_str().ok_or_else(|| other("Invalid source path"))?.replace('\\', "/"));
        self.approvable_dependencies(&source_path, &snapshot.text)?;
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

    /// Any prepared journal (committed, aborted or open) names this profile. Profiles with
    /// history are immutable. An unreadable journal counts as history, which is the safe answer.
    fn profile_has_history(&self, name: &str) -> io::Result<bool> {
        let root = self.source.join("publications");
        for (i, item) in fs::read_dir(&root)?.enumerate() {
            if i >= 20000 {
                return Err(other("Publication enumeration limit"));
            }
            let item = item?;
            if let Some(id) = item.file_name().to_str().and_then(|n| n.strip_suffix(".prepared.json")) {
                match self.prepared_publication(id) {
                    Ok(journal) if !journal.manifest.profile.eq_ignore_ascii_case(name) => {}
                    _ => return Ok(true),
                }
            }
        }
        Ok(false)
    }

    /// Profile used when nothing is current yet: `staff`, or its HTML+PDF successor once
    /// PDF publishing was enabled for a `staff` profile that can no longer change (ADR-017).
    fn default_profile(&self) -> String {
        let successor = format!("{DEFAULT_PROFILE}{PDF_SUCCESSOR_SUFFIX}");
        let base_html_only = self.output_profile(DEFAULT_PROFILE).is_ok_and(|p| !p.pdf);
        if base_html_only && self.output_profile(&successor).is_ok_and(|p| p.pdf && p.html) {
            successor
        } else {
            DEFAULT_PROFILE.to_owned()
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
            None => current.first().map_or_else(|| self.default_profile(), |(_, m)| m.profile.clone()),
        };
        let previous = current.into_iter().find(|(_, m)| m.profile.eq_ignore_ascii_case(&profile));
        Ok((profile, previous))
    }

    /// The profile the next publish uses. A missing default profile becomes HTML+PDF when a
    /// renderer is supplied; an unused HTML-only default profile is upgraded the same way
    /// (`true` in the result). Profiles with history are never changed here.
    fn planned_profile(&self, name: &str, explicit: bool, renderer: bool) -> io::Result<(OutputProfile, bool)> {
        let html_pdf = |pdf: bool| OutputProfile { schema_version: 1, name: name.into(), pdf, html: true };
        match self.output_profile(name) {
            Ok(p) if !p.pdf && p.html && renderer && !explicit && !self.profile_has_history(name)? => Ok((html_pdf(true), true)),
            Ok(p) => Ok((p, false)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok((html_pdf(renderer), false)),
            Err(e) => Err(e),
        }
    }

    fn pdf_unavailable(profile: &OutputProfile, explicit: bool, renderer: bool) -> Option<PdfUnavailable> {
        let (kind, message) = if profile.pdf {
            if renderer {
                return None;
            }
            (
                PdfUnavailableKind::RendererMissing,
                format!("This workspace publishes PDFs, but Typst {PINNED_TYPST_VERSION} was not found on this computer. Choose the Typst location in Settings > Publishing, then publish again."),
            )
        } else if !renderer {
            (
                PdfUnavailableKind::RendererMissing,
                format!("PDF output needs Typst {PINNED_TYPST_VERSION}, which was not found on this computer, so only the web page will be published. Choose the Typst location in Settings > Publishing to add PDFs."),
            )
        } else if explicit {
            (PdfUnavailableKind::Other, format!("The selected output profile \u{201c}{}\u{201d} publishes web pages only.", profile.name))
        } else {
            (
                PdfUnavailableKind::WorkspaceHtmlOnly,
                "This workspace was first published as web pages only, so PDFs are not created yet. Use Enable PDF publishing to add a PDF for every published document; the current web pages stay published.".to_owned(),
            )
        };
        Some(PdfUnavailable { kind, message })
    }

    /// What `enable_pdf_publishing` would do now. Read-only.
    pub fn pdf_publishing_status(&self) -> io::Result<PdfPublishingStatus> {
        let (name, previous) = self.publication_target(&PublishOptions::default())?;
        let profile = match self.output_profile(&name) {
            Ok(p) => Some(p),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(e),
        };
        let next_step = match &profile {
            None => EnablePdfChange::Created,
            Some(p) if p.pdf => EnablePdfChange::AlreadyEnabled,
            Some(_) if previous.is_some() => EnablePdfChange::Migrated,
            Some(_) if self.profile_has_history(&name)? => EnablePdfChange::Forked,
            Some(_) => EnablePdfChange::Upgraded,
        };
        let formats = profile.as_ref().map_or_else(Vec::new, |p| {
            [(p.html, "html"), (p.pdf, "pdf")].into_iter().filter(|(on, _)| *on).map(|(_, f)| f.to_owned()).collect()
        });
        let published_documents = previous
            .as_ref()
            .map_or(0, |(_, m)| m.entries.iter().map(|e| e.id.as_str()).collect::<BTreeSet<_>>().len() as u32);
        Ok(PdfPublishingStatus { profile: name, formats, published_documents, next_step })
    }

    /// Make the workspace publish HTML and PDF from now on (ADR-017). Profiles stay immutable:
    /// a missing or unused profile is created or replaced; a profile with history gets an
    /// HTML+PDF successor, and documents already published are migrated to it through the
    /// journalled changed-set lifecycle with their existing approved revisions. Staff output
    /// changes only in the final lifecycle step; any earlier failure aborts and keeps it as it was.
    pub fn enable_pdf_publishing(&self, renderer: &Path, theme: Option<&str>) -> io::Result<EnablePdfResult> {
        let theme = theme.unwrap_or(DEFAULT_THEME);
        let (name, previous) = self.publication_target(&PublishOptions::default())?;
        let html_pdf = |name: &str| OutputProfile { schema_version: 1, name: name.into(), pdf: true, html: true };
        let done = |profile: &str, change, transaction_id, files| EnablePdfResult { profile: profile.into(), change, transaction_id, files };
        let existing = match self.output_profile(&name) {
            Ok(p) => p,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                self.create_output_profile(&html_pdf(&name))?;
                return Ok(done(&name, EnablePdfChange::Created, None, Vec::new()));
            }
            Err(e) => return Err(e),
        };
        if existing.pdf {
            return Ok(done(&name, EnablePdfChange::AlreadyEnabled, None, Vec::new()));
        }
        if previous.is_none() && !self.profile_has_history(&name)? {
            self.replace_unused_output_profile(&existing, &html_pdf(&name))?;
            return Ok(done(&name, EnablePdfChange::Upgraded, None, Vec::new()));
        }
        let successor = format!("{name}{PDF_SUCCESSOR_SUFFIX}");
        match self.output_profile(&successor) {
            Ok(p) if p.pdf && p.html => {}
            Ok(_) => {
                return Err(other(format!(
                    "A profile named \u{201c}{successor}\u{201d} already exists with different formats. Manage custom profiles with the PolicyLoop CLI before enabling PDF publishing."
                )))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => self.fork_output_profile(&existing, &html_pdf(&successor))?,
            Err(e) => return Err(e),
        }
        let Some((previous, _)) = previous else {
            return Ok(done(&successor, EnablePdfChange::Forked, None, Vec::new()));
        };

        let transaction = self.next_transaction_id()?;
        let staged = (|| -> io::Result<Vec<String>> {
            let journal = self.prepare_profile_migration(&previous, &transaction, &successor, theme, Some(renderer))?;
            for entry in &journal.manifest.entries {
                if entry.output_name.ends_with(".html") {
                    self.stage_approved_html(&transaction, &entry.output_name, theme)?;
                } else {
                    self.stage_approved_pdf(&transaction, &entry.output_name, theme, renderer)?;
                }
            }
            self.seal_publication_stage(&transaction)?;
            self.archive_sealed_stage(&transaction)?;
            self.mark_publication_ready_with_renderer(&transaction, Some(renderer))?;
            self.reserve_lifecycle(&previous, &transaction, false, Some(renderer))?;
            Ok(journal.manifest.entries.iter().map(|e| e.output_name.clone()).collect())
        })();
        let files = match staged {
            Ok(files) => files,
            Err(e) => {
                let _ = self.abort_publication(&transaction);
                return Err(e);
            }
        };
        self.apply_lifecycle(&transaction, false, false, Some(renderer))
            .map_err(|e| other(format!("{e} (publication {transaction} needs recovery if it was interrupted)")))?;
        Ok(done(&successor, EnablePdfChange::Migrated, Some(transaction), files))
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
        let explicit = options.profile.is_some();
        let renderer = options.renderer.is_some();
        let (profile, _) = self.planned_profile(&profile_name, explicit, renderer)?;
        let mut formats = Vec::new();
        let mut files = Vec::new();
        for (enabled, extension) in [(profile.html, "html"), (profile.pdf, "pdf")] {
            if enabled {
                formats.push(extension.to_owned());
                files.push(profile.filename(&id, extension)?);
            }
        }
        let pdf_unavailable_reason = Self::pdf_unavailable(&profile, explicit, renderer);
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
            can_publish: renderer || !profile.pdf,
            pdf_unavailable_reason,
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
        let (planned, upgrade) = self.planned_profile(&profile, options.profile.is_some(), renderer.is_some())?;
        if planned.pdf && renderer.is_none() {
            return Err(other(format!("PDF publishing needs Typst {PINNED_TYPST_VERSION}, which was not found. Choose the Typst location in Settings > Publishing.")));
        }
        if upgrade {
            self.replace_unused_output_profile(&self.output_profile(&profile)?, &planned)?;
        } else if let Err(e) = self.output_profile(&profile) {
            if e.kind() != io::ErrorKind::NotFound {
                return Err(e);
            }
            self.create_output_profile(&planned)?;
        }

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
    /// False when the profile needs PDF but no renderer was supplied.
    pub can_publish: bool,
    /// Why PDF will not be produced (or blocks publishing), if it will not.
    pub pdf_unavailable_reason: Option<PdfUnavailable>,
    /// Rendered approved page, for the preview step.
    pub html: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfUnavailableKind {
    /// No trusted Typst renderer was supplied.
    RendererMissing,
    /// The workspace's default profile is HTML-only and has history; `enable_pdf_publishing` fixes it.
    WorkspaceHtmlOnly,
    /// An explicitly selected profile is HTML-only.
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PdfUnavailable {
    pub kind: PdfUnavailableKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EnablePdfChange {
    /// The profile already produces PDF.
    AlreadyEnabled,
    /// No profile existed; an HTML+PDF profile was created.
    Created,
    /// An unused HTML-only profile was replaced with HTML+PDF.
    Upgraded,
    /// An HTML+PDF successor profile was created; nothing was current to migrate.
    Forked,
    /// Published documents were migrated to an HTML+PDF successor profile.
    Migrated,
}

#[derive(Debug, serde::Serialize)]
pub struct EnablePdfResult {
    /// Profile future publishes use.
    pub profile: String,
    pub change: EnablePdfChange,
    pub transaction_id: Option<String>,
    /// Staff files of the migrated publication.
    pub files: Vec<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct PdfPublishingStatus {
    /// Profile the next publish uses.
    pub profile: String,
    /// Formats that profile produces; empty when it does not exist yet.
    pub formats: Vec<String>,
    pub published_documents: u32,
    /// What `enable_pdf_publishing` would do now.
    pub next_step: EnablePdfChange,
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

    /// Create or edit `name`, then send it for approval and approve it.
    fn approved(guard: &WriterGuard, name: &str, id: &str, body: &str) -> (PathBuf, [u8; 32]) {
        let path = PathBuf::from(name);
        let saved = match guard.read_document(&path) {
            Ok(current) => guard.replace_managed_document(&path, current.hash, &source(id, body)).unwrap(),
            Err(_) => guard.create_managed_document(&path, &source(id, body)).unwrap(),
        };
        guard.send_for_approval(&path, saved.hash, "Admin").unwrap();
        guard.approve_document(&path, saved.hash, "Admin").unwrap();
        (path, saved.hash)
    }

    fn staff_files(temp: &tempfile::TempDir) -> BTreeMap<String, Vec<u8>> {
        fs::read_dir(temp.path().join("staff"))
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (e.file_name().to_string_lossy().into_owned(), fs::read(e.path()).unwrap())
            })
            .collect()
    }

    fn html_only(name: &str) -> OutputProfile {
        OutputProfile { schema_version: 1, name: name.into(), pdf: false, html: true }
    }

    #[test]
    fn representative_policy_dependency_journey() {
        let (temp, guard) = workspace();
        let source_root = temp.path().join("private");
        let image = include_bytes!("../../../tests/fixtures/policy-journey/diagram.png");
        fs::write(source_root.join("assets/diagram.png"), image).unwrap();
        fs::write(source_root.join("components/clause.md"), include_str!("../../../tests/fixtures/policy-journey/clause.md")).unwrap();
        let path = Path::new("journey.md");
        let source = include_str!("../../../tests/fixtures/policy-journey/policy.md");
        let saved = guard.create_managed_document(path, source).unwrap();
        assert_eq!(guard.read_document(path).unwrap().text, source);
        let preview = guard.preview_document(path, "default").unwrap();
        assert!(preview.html.contains("data:image/png;base64,"));
        assert!(preview.html.contains("Shared approved clause."));
        assert!(preview.html.contains("</p><p>Check understanding"));
        assert!(staff_files(&temp).is_empty());
        let number = guard.send_for_approval(path, saved.hash, "Admin").unwrap();
        guard.approve_document(path, saved.hash, "Admin").unwrap();
        let candidate = guard.approval_candidate("SYN-POL-001", number).unwrap();
        assert_eq!(candidate.dependencies.len(), 2);
        let approved = guard.preview_approved("SYN-POL-001", number, "default").unwrap();
        assert_eq!(preview.html, approved.html);
        let first=guard.publish_document(path, saved.hash, &PublishOptions::default()).unwrap();
        let backup=temp.path().join("backup");
        let inventory=guard.export_backup(&backup,&temp.path().join("staff")).unwrap();
        inventory.verify_complete(&backup).unwrap();
        let restored=crate::backup::restore_backup(&backup,&temp.path().join("restored"),&temp.path().join("staff")).unwrap();
        let restored_guard=WriterGuard::acquire(&restored).unwrap();
        assert_eq!(restored_guard.preview_approved("SYN-POL-001",number,"default").unwrap().html,approved.html);
        drop(restored_guard);
        guard.create_theme("rebrand",Theme::parse("schema_version: 1\ntokens:\n  brand: Synthetic rebrand\n  accent: '#123456'\n  body_size: 12\n  heading_size: 20").unwrap()).unwrap();
        guard.prepare_publication_rebuild(&first.transaction_id,"rebrand","rebrand",None).unwrap();
        for entry in guard.committed_publication(&first.transaction_id).unwrap().manifest.entries{
            guard.stage_approved_html("rebrand",&entry.output_name,"rebrand").unwrap();
        }
        guard.seal_publication_stage("rebrand").unwrap();
        guard.archive_sealed_stage("rebrand").unwrap();
        guard.reserve_publication_replacement(&first.transaction_id,"rebrand",None).unwrap();
        guard.execute_publication_replacement("rebrand",None).unwrap();
        assert_eq!(guard.published_documents("2026-12-08").unwrap()[0].version,1);
        let before=staff_files(&temp);
        assert!(before.values().any(|b|String::from_utf8_lossy(b).contains("Synthetic rebrand")));
        guard.replace_managed_document(path, saved.hash, &source.replace("Support 100%", "PRIVATE DRAFT 100%")).unwrap();
        fs::write(source_root.join("components/clause.md"), "PRIVATE CLAUSE").unwrap();
        fs::remove_file(source_root.join("assets/diagram.png")).unwrap();
        assert!(guard.preview_document(path, "default").is_err());
        let frozen = guard.preview_approved("SYN-POL-001", number, "default").unwrap();
        assert_eq!(frozen.html, approved.html);
        assert!(!frozen.html.contains("PRIVATE"));
        assert_eq!(staff_files(&temp), before);
        assert!(guard.prepare_publication_rebuild("rebrand","blocked","default",None).is_err());
        let name=before.keys().next().unwrap();
        fs::remove_file(temp.path().join("staff").join(name)).unwrap();
        guard.restore_missing_committed_artifact("rebrand",name,None).unwrap();
        assert_eq!(staff_files(&temp),before);
    }

    #[test]
    fn missing_dependencies_and_changed_candidates_fail_without_staff_writes() {
        let (temp, guard) = workspace();
        let root = temp.path().join("private");
        let path = Path::new("a.md");
        let saved = guard.create_managed_document(path, &source("A", "{{include:components/clause.md}}")).unwrap();
        assert!(guard.send_for_approval(path, saved.hash, "Admin").is_err());
        fs::write(root.join("components/clause.md"), "Captured clause.").unwrap();
        let number = guard.send_for_approval(path, saved.hash, "Admin").unwrap();
        guard.capture_approval_candidate(path, number, saved.hash, "Admin").unwrap();
        let digest = guard.approval_candidate_digest("A", number).unwrap();
        fs::write(root.join("components/clause.md"), "Changed clause.").unwrap();
        assert!(guard.finalise_approval("A", number, digest, "Admin").is_err());
        assert!(guard.approved_snapshot("A", number).is_err());
        assert!(staff_files(&temp).is_empty());
    }

    #[test]
    fn representative_policy_compiles_with_real_typst_when_available() {
        let Some(typst) = crate::render::pinned_typst_executable() else {
            assert!(std::env::var_os("POLICYLOOP_REQUIRE_TYPST").is_none(), "Pinned Typst is required for this acceptance run");
            eprintln!("skipping representative PDF journey: pinned Typst unavailable");
            return;
        };
        let (temp, guard) = workspace();
        fs::write(temp.path().join("private/assets/diagram.png"), include_bytes!("../../../tests/fixtures/policy-journey/diagram.png")).unwrap();
        fs::write(temp.path().join("private/components/clause.md"), include_str!("../../../tests/fixtures/policy-journey/clause.md")).unwrap();
        let path=Path::new("journey.md");
        let saved=guard.create_managed_document(path, include_str!("../../../tests/fixtures/policy-journey/policy.md")).unwrap();
        assert!(guard.compile_draft_pdf(path,"default",&typst).unwrap().starts_with(b"%PDF-"));
        guard.send_for_approval(path,saved.hash,"Admin").unwrap();
        guard.approve_document(path,saved.hash,"Admin").unwrap();
        let result=guard.publish_document(path,saved.hash,&PublishOptions{renderer:Some(typst),..Default::default()}).unwrap();
        assert_eq!(result.files.len(),2);
        assert!(result.files.iter().any(|f|f.ends_with(".pdf")));
        assert!(guard.interrupted_publications().unwrap().is_empty());
    }

    #[test]
    fn plan_reports_why_pdf_is_unavailable() {
        let (temp, guard) = workspace();
        // Planning and HTML-only publishing never run the renderer, so a placeholder path is enough.
        let fake = temp.path().join("typst.exe");
        let none = PublishOptions::default();
        let with = PublishOptions { renderer: Some(fake.clone()), ..Default::default() };
        let (a, a_hash) = approved(&guard, "a.md", "A", "Body A.");

        let plan = guard.publish_plan(&a, a_hash, &none).unwrap();
        assert_eq!((plan.formats.clone(), plan.can_publish), (vec!["html".to_owned()], true));
        assert_eq!(plan.pdf_unavailable_reason.unwrap().kind, PdfUnavailableKind::RendererMissing);

        let plan = guard.publish_plan(&a, a_hash, &with).unwrap();
        assert_eq!(plan.formats, ["html", "pdf"], "a new workspace with Typst publishes HTML and PDF");
        assert!(plan.pdf_unavailable_reason.is_none() && plan.can_publish);

        // A first publish without Typst records an HTML-only profile, which is reported, not hidden.
        guard.publish_document(&a, a_hash, &none).unwrap();
        let (b, b_hash) = approved(&guard, "b.md", "B", "Body B.");
        let plan = guard.publish_plan(&b, b_hash, &with).unwrap();
        assert_eq!(plan.formats, ["html"]);
        let reason = plan.pdf_unavailable_reason.unwrap();
        assert_eq!(reason.kind, PdfUnavailableKind::WorkspaceHtmlOnly);
        assert!(reason.message.contains("Enable PDF publishing"), "{}", reason.message);
        let status = guard.pdf_publishing_status().unwrap();
        assert_eq!((status.profile.as_str(), status.formats.clone(), status.published_documents), ("staff", vec!["html".to_owned()], 1));
        assert_eq!(status.next_step, EnablePdfChange::Migrated);

        guard.create_output_profile(&html_only("web")).unwrap();
        let explicit = PublishOptions { renderer: Some(fake), profile: Some("web".into()), ..Default::default() };
        assert_eq!(guard.publish_plan(&b, b_hash, &explicit).unwrap().pdf_unavailable_reason.unwrap().kind, PdfUnavailableKind::Other);

        guard.create_output_profile(&OutputProfile { schema_version: 1, name: "print".into(), pdf: true, html: true }).unwrap();
        let print = PublishOptions { profile: Some("print".into()), ..Default::default() };
        let plan = guard.publish_plan(&b, b_hash, &print).unwrap();
        assert_eq!((plan.formats.clone(), plan.can_publish), (vec!["html".to_owned(), "pdf".to_owned()], false));
        assert_eq!(plan.pdf_unavailable_reason.unwrap().kind, PdfUnavailableKind::RendererMissing);
        let before = staff_files(&temp);
        assert!(guard.publish_document(&b, b_hash, &print).is_err());
        assert_eq!(staff_files(&temp), before);
    }

    #[test]
    fn enable_pdf_publishing_creates_upgrades_or_forks_profiles_without_staff_writes() {
        let (temp, guard) = workspace();
        let fake = temp.path().join("typst.exe");
        assert_eq!(guard.pdf_publishing_status().unwrap().next_step, EnablePdfChange::Created);
        let created = guard.enable_pdf_publishing(&fake, None).unwrap();
        assert_eq!((created.profile.as_str(), created.change), ("staff", EnablePdfChange::Created));
        assert!(guard.output_profile("staff").unwrap().pdf);
        assert_eq!(guard.enable_pdf_publishing(&fake, None).unwrap().change, EnablePdfChange::AlreadyEnabled);

        // An unused HTML-only default profile: publishing with Typst would upgrade it, and so does enabling.
        let (temp, guard) = workspace();
        let fake = temp.path().join("typst.exe");
        guard.create_output_profile(&html_only("staff")).unwrap();
        let (a, hash) = approved(&guard, "a.md", "A", "Body A.");
        let with = PublishOptions { renderer: Some(fake.clone()), ..Default::default() };
        assert_eq!(guard.publish_plan(&a, hash, &with).unwrap().formats, ["html", "pdf"]);
        assert!(!guard.output_profile("staff").unwrap().pdf, "planning is read-only");
        assert_eq!(guard.pdf_publishing_status().unwrap().next_step, EnablePdfChange::Upgraded);
        assert_eq!(guard.enable_pdf_publishing(&fake, None).unwrap().change, EnablePdfChange::Upgraded);
        assert!(guard.output_profile("staff").unwrap().pdf);

        // An HTML-only profile whose only history is an abandoned attempt cannot change, so it gets a successor.
        let (temp, guard) = workspace();
        let fake = temp.path().join("typst.exe");
        let (a, hash) = approved(&guard, "a.md", "A", "Body A.");
        guard.publish_plan(&a, hash, &PublishOptions::default()).unwrap();
        guard.create_output_profile(&html_only("staff")).unwrap();
        let revision = summary(&guard, "A").checkpoint.unwrap();
        guard
            .prepare_selected_publication("abandoned", "staff", DEFAULT_THEME, &[PublicationSelection { id: "A".into(), revision }], None)
            .unwrap();
        guard.abort_publication("abandoned").unwrap();
        assert_eq!(guard.pdf_publishing_status().unwrap().next_step, EnablePdfChange::Forked);
        let forked = guard.enable_pdf_publishing(&fake, None).unwrap();
        assert_eq!((forked.profile.as_str(), forked.change), ("staff-pdf", EnablePdfChange::Forked));
        assert!(!guard.output_profile("staff").unwrap().pdf, "profiles with history are immutable");
        let plan = guard.publish_plan(&a, hash, &PublishOptions { renderer: Some(fake), ..Default::default() }).unwrap();
        assert_eq!((plan.profile.as_str(), plan.formats.clone()), ("staff-pdf", vec!["html".to_owned(), "pdf".to_owned()]));
        assert_eq!(guard.pdf_publishing_status().unwrap().next_step, EnablePdfChange::AlreadyEnabled);
        assert!(staff_files(&temp).is_empty());
    }

    #[test]
    fn failed_pdf_migration_keeps_staff_output_and_can_be_retried() {
        let (temp, guard) = workspace();
        let (a, hash) = approved(&guard, "a.md", "A", "Body A.");
        guard.publish_document(&a, hash, &PublishOptions::default()).unwrap();
        let before = staff_files(&temp);
        let missing = temp.path().join("missing").join("typst.exe");
        assert!(guard.enable_pdf_publishing(&missing, None).is_err());
        assert_eq!(staff_files(&temp), before, "a renderer failure must not touch staff output");
        assert!(guard.interrupted_publications().unwrap().is_empty(), "failed migration is aborted cleanly");
        assert_eq!(guard.pdf_publishing_status().unwrap().next_step, EnablePdfChange::Migrated);
        assert_eq!(guard.published_documents("2026-12-03").unwrap()[0].files.len(), 1);
    }

    #[test]
    fn html_only_workspace_enables_pdf_and_republishes_with_pdf_when_typst_available() {
        let Some(typst) = crate::render::pinned_typst_executable() else {
            eprintln!("skipping: pinned Typst 0.13.1 not available");
            return;
        };
        let (temp, guard) = workspace();
        let none = PublishOptions::default();
        let (a, a_hash) = approved(&guard, "a.md", "A", "Body A.");
        guard.publish_document(&a, a_hash, &none).unwrap();
        let (b, b_hash) = approved(&guard, "b.md", "B", "Body B.");
        guard.publish_document(&b, b_hash, &none).unwrap();
        let before = staff_files(&temp);
        assert_eq!(before.len(), 2);

        let enabled = guard.enable_pdf_publishing(&typst, None).unwrap();
        assert_eq!((enabled.profile.as_str(), enabled.change), ("staff-pdf", EnablePdfChange::Migrated));
        assert_eq!(enabled.files.len(), 4);
        let after = staff_files(&temp);
        assert_eq!(after.len(), 4);
        for (name, bytes) in &before {
            assert_eq!(after.get(name), Some(bytes), "published web page {name} keeps its bytes");
        }
        let pdfs: Vec<_> = after.iter().filter(|(n, _)| n.ends_with(".pdf")).collect();
        assert_eq!(pdfs.len(), 2);
        assert!(pdfs.iter().all(|(_, b)| b.starts_with(b"%PDF-")));
        let published = guard.published_documents("2026-12-03").unwrap();
        assert!(published.iter().all(|d| d.version == 1 && d.files.len() == 2 && d.files.iter().all(|f| f.state == StaffArtifactState::Matching)));
        assert!(guard.interrupted_publications().unwrap().is_empty());
        assert_eq!(guard.enable_pdf_publishing(&typst, None).unwrap().change, EnablePdfChange::AlreadyEnabled);

        let with = PublishOptions { renderer: Some(typst.clone()), ..Default::default() };
        let (a, a2) = approved(&guard, "a.md", "A", "Body A, revised.");
        let plan = guard.publish_plan(&a, a2, &with).unwrap();
        assert_eq!((plan.profile.as_str(), plan.formats.clone()), ("staff-pdf", vec!["html".to_owned(), "pdf".to_owned()]));
        assert!(plan.pdf_unavailable_reason.is_none());
        let second = guard.publish_document(&a, a2, &with).unwrap();
        assert_eq!((second.version, second.previous_version, second.files.len()), (2, Some(1), 2));
        let last = staff_files(&temp);
        let html = second.files.iter().find(|f| f.ends_with(".html")).unwrap();
        let pdf = second.files.iter().find(|f| f.ends_with(".pdf")).unwrap();
        assert!(String::from_utf8_lossy(&last[html]).contains("Body A, revised."));
        assert!(last[pdf].starts_with(b"%PDF-") && last[pdf] != after[pdf]);
        for (name, bytes) in after.iter().filter(|(n, _)| !second.files.contains(n)) {
            assert_eq!(last.get(name), Some(bytes), "other document {name} is unchanged");
        }
        eprintln!("enable_pdf_publishing migrated {:?}; v2 files {:?}", enabled.files, second.files);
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
