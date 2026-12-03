//! Review-date reporting for working documents, not publication status.
use crate::{locking::WriterGuard, library::metadata_field};
use std::io;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub(crate) struct Date(u32, u32, u32);
pub(crate) fn date(s: &str) -> Option<Date> {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' ||
        !b.iter().enumerate().all(|(i,c)| i == 4 || i == 7 || c.is_ascii_digit()) { return None; }
    let y: u32 = s[..4].parse().ok()?;
    let m: u32 = s[5..7].parse().ok()?;
    let d: u32 = s[8..].parse().ok()?;
    let max = match m {
        1|3|5|7|8|10|12 => 31,
        4|6|9|11 => 30,
        2 if y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400)) => 29,
        2 => 28,
        _ => return None,
    };
    (y > 0 && d > 0 && d <= max).then_some(Date(y,m,d))
}
#[derive(Debug, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus { Missing, Invalid, Overdue, DueToday, Upcoming }
pub(crate) fn classify(value: Option<&str>, today: Date) -> ReviewStatus {
    match value {
        None => ReviewStatus::Missing,
        Some(s) => match date(s) {
            None => ReviewStatus::Invalid,
            Some(d) if d < today => ReviewStatus::Overdue,
            Some(d) if d == today => ReviewStatus::DueToday,
            Some(_) => ReviewStatus::Upcoming,
        }
    }
}
#[derive(Debug, serde::Serialize)]
pub struct ReviewEntry {
    pub path: std::path::PathBuf,
    pub id: Option<String>,
    pub title: String,
    pub review_date: Option<String>,
    pub status: ReviewStatus,
}
impl WriterGuard {
    pub fn review_dashboard(&self, today: &str) -> io::Result<Vec<ReviewEntry>> {
        let today = date(today).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid reporting date"))?;
        self.list_documents()?.into_iter().map(|entry| {
            let snapshot = self.read_document(&entry.path)?;
            let review_date = metadata_field(&snapshot.text, "review_date");
            let status = classify(review_date.as_deref(), today);
            Ok(ReviewEntry { path: entry.path, id: entry.id, title: entry.title, review_date, status })
        }).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_calendar_and_classifies() {
        assert!(date("2024-02-29").is_some());
        assert!(date("2100-02-29").is_none());
        assert!(date("2026-04-31").is_none());
        let today = date("2026-11-30").unwrap();
        assert_eq!(classify(Some("2026-11-29"), today), ReviewStatus::Overdue);
        assert_eq!(classify(Some("2026-11-30"), today), ReviewStatus::DueToday);
        assert_eq!(classify(Some("2026-12-01"), today), ReviewStatus::Upcoming);
        assert_eq!(classify(None, today), ReviewStatus::Missing);
        assert_eq!(classify(Some("bad"), today), ReviewStatus::Invalid);
    }
}

impl WriterGuard {
 /// Working-document reminders only; caller supplies the local reporting date.
 pub fn review_reminders(&self,today:&str)->io::Result<Vec<ReviewEntry>>{
  let mut entries=self.review_dashboard(today)?;
  entries.retain(|e|matches!(e.status,ReviewStatus::Overdue|ReviewStatus::DueToday));
  entries.sort_by(|a,b|a.review_date.cmp(&b.review_date).then_with(||a.path.cmp(&b.path)));
  Ok(entries)
 }
}

#[derive(Debug,serde::Serialize)]
pub struct PublishedReviewEntry{pub transaction_id:String,pub document_id:String,pub revision:u64,pub title:String,pub review_date:Option<String>,pub status:ReviewStatus}
impl WriterGuard{
 pub fn published_review_dashboard(&self,today:&str)->io::Result<Vec<PublishedReviewEntry>>{
  let today=date(today).ok_or_else(||io::Error::other("Invalid reporting date"))?;
  let mut seen=std::collections::BTreeSet::new();let mut entries=Vec::new();
  for transaction_id in self.current_publications()?{for item in self.committed_publication(&transaction_id)?.manifest.entries{
   if !seen.insert((item.id.clone(),item.revision)){continue;}
   let (candidate,_)=self.approved_snapshot(&item.id,item.revision)?;
   if candidate.hash!=item.source_hash{return Err(io::Error::other("Published source hash mismatch"));}
   let title=metadata_field(&candidate.source,"title").ok_or_else(||io::Error::other("Missing approved title"))?;
   let review_date=metadata_field(&candidate.source,"review_date");let status=classify(review_date.as_deref(),today);
   entries.push(PublishedReviewEntry{transaction_id:transaction_id.clone(),document_id:item.id,revision:item.revision,title,review_date,status});
  }}
  entries.sort_by(|a,b|a.document_id.cmp(&b.document_id).then(a.revision.cmp(&b.revision)));Ok(entries)
 }
 pub fn published_review_reminders(&self,today:&str)->io::Result<Vec<PublishedReviewEntry>>{
  let mut entries=self.published_review_dashboard(today)?;entries.retain(|e|matches!(e.status,ReviewStatus::Overdue|ReviewStatus::DueToday));entries.sort_by(|a,b|a.review_date.cmp(&b.review_date).then(a.document_id.cmp(&b.document_id)));Ok(entries)
 }
}
