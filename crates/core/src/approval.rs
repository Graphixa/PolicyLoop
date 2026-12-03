//! Private approval candidate snapshots. Not publication authorisation.
use crate::{locking::WriterGuard,dependencies::PinnedDependency,revisions::directory};
use sha2::{Digest,Sha256};
use std::{fs,io::{self,Read,Write},path::Path};
#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct ApprovalCandidate{
 pub schema_version:u32,pub id:String,pub number:u64,pub source_path:String,
 pub source:String,pub hash:[u8;32],pub approver:String,pub captured_at_unix:u64,
 pub dependencies:Vec<PinnedDependency>,
}
impl WriterGuard{
 pub fn capture_approval_candidate(&self,path:&Path,number:u64,expected:[u8;32],approver:&str)->io::Result<ApprovalCandidate>{
  if approver.trim().is_empty()||approver.len()>240||approver.chars().any(char::is_control){return Err(io::Error::other("Invalid approver"));}
  let current=self.read_document(path)?;
  if current.hash!=expected{return Err(io::Error::other("Document changed externally"));}
  self.validate_managed_document(path,&current.text,true)?;
  ensure_approvable_source(&current.text)?;
  let id=crate::library::metadata_field(&current.text,"id").ok_or_else(||io::Error::other("Missing ID"))?;
  let request=self.review_request(&id,number)?.ok_or_else(||io::Error::other("No review request"))?;
  if request.hash!=expected||self.returned(&id,number)?{return Err(io::Error::other("Review is stale or returned"));}
  let source_path=format!("content/{}",path.to_str().ok_or_else(||io::Error::other("Invalid source path"))?.replace('\\',"/"));
  let dependencies=self.discover_dependency_snapshot(&source_path,&current.text)?;
  let candidate=ApprovalCandidate{schema_version:1,id:id.clone(),number,source_path,source:current.text,hash:expected,approver:approver.into(),captured_at_unix:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(io::Error::other)?.as_secs(),dependencies};
  let bytes=serde_json::to_vec(&candidate).map_err(io::Error::other)?;
  if bytes.len()>80*1024*1024{return Err(io::Error::other("Candidate size limit"));}
  let dir=directory(self,&id,false)?;
  let mut staged=tempfile::NamedTempFile::new_in(&dir)?;
  staged.write_all(&bytes)?;staged.as_file().sync_all()?;
  staged.persist_noclobber(dir.join(format!("{number:020}.candidate"))).map_err(|e|e.error)?;
  Ok(candidate)
 }
 pub fn approval_candidate(&self,id:&str,number:u64)->io::Result<ApprovalCandidate>{
  let path=directory(self,id,false)?.join(format!("{number:020}.candidate"));
  let meta=fs::symlink_metadata(&path)?;
  if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid candidate file"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(80*1024*1024+1).read_to_end(&mut bytes)?;
  if bytes.len()>80*1024*1024{return Err(io::Error::other("Candidate size limit"));}
  let candidate:ApprovalCandidate=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  let hash:[u8;32]=Sha256::digest(candidate.source.as_bytes()).into();
  let request=self.review_request(id,number)?.ok_or_else(||io::Error::other("Missing review"))?;
  if candidate.schema_version!=1||candidate.id!=id||candidate.number!=number||candidate.hash!=hash||request.hash!=hash{return Err(io::Error::other("Candidate integrity failure"));}
  for pin in &candidate.dependencies{
   let hash:[u8;32]=Sha256::digest(&pin.bytes).into();
   if hash!=pin.hash{return Err(io::Error::other("Dependency integrity failure"));}
  }
  Ok(candidate)
 }
}

/// Reject candidates that cannot be rendered to HTML and Typst. Approval must
/// not finalise source that only fails later at publish time.
pub(crate) fn ensure_approvable_source(source:&str)->io::Result<()>{
 let title=crate::library::metadata_field(source,"title").ok_or_else(||io::Error::other("Missing title"))?;
 let mut lines=source.split_inclusive('\n');
 if lines.next().map(str::trim_end)!=Some("---"){return Err(io::Error::other("Missing frontmatter"));}
 let mut closed=false;
 for line in lines.by_ref(){if line.trim_end()=="---"{closed=true;break;}}
 if !closed{return Err(io::Error::other("Unclosed frontmatter"));}
 let body:String=lines.collect();
 let doc=policyloop_format::rich::parse(&title,&body).map_err(|e|io::Error::other(format!("Unrenderable source: {e}")))?;
 policyloop_format::html::render(&doc).map_err(|e|io::Error::other(format!("Unrenderable HTML: {e}")))?;
 policyloop_format::typst::render(&doc).map_err(|e|io::Error::other(format!("Unrenderable PDF source: {e}")))?;
 Ok(())
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn captures_reviewed_bytes_without_publication(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  let path=Path::new("a.md");let source="---\nid: A\ntitle: A\ncollection: policies\n---\nOriginal";
  let saved=g.create_managed_document(path,source).unwrap();
  g.checkpoint(path,saved.hash,"Initial").unwrap();
  assert!(g.capture_approval_candidate(path,1,saved.hash,"Approver").is_err());
  g.request_review("A",1,"Reviewer").unwrap();
  assert!(g.capture_approval_candidate(path,1,[0;32],"Approver").is_err());
  assert!(g.capture_approval_candidate(path,1,saved.hash,"").is_err());
  g.capture_approval_candidate(path,1,saved.hash,"Approver").unwrap();
  assert!(g.capture_approval_candidate(path,1,saved.hash,"Approver").is_err());
  let digest=g.approval_candidate_digest("A",1).unwrap();
  assert!(g.approved_snapshot("A",1).is_err());
  assert!(g.finalise_approval("A",1,[0;32],"Approver").is_err());
  assert!(g.finalise_approval("A",1,digest,"Other").is_err());
  g.finalise_approval("A",1,digest,"Approver").unwrap();
  assert!(g.finalise_approval("A",1,digest,"Approver").is_err());
  g.replace_managed_document(path,saved.hash,&source.replace("Original","Changed")).unwrap();
  assert_eq!(g.approved_snapshot("A",1).unwrap().0.source,source);
  assert_eq!(g.approval_candidate("A",1).unwrap().source,source);
  assert!(g.candidate_withdrawal("A",1).unwrap().is_none());
  assert!(g.withdraw_candidate("A",1,"Approver","").is_err());
  g.withdraw_candidate("A",1,"Approver","Reconsider").unwrap();
  assert_eq!(g.candidate_withdrawal("A",1).unwrap().unwrap().reason,"Reconsider");
  assert!(g.approved_snapshot("A",1).is_err());
  assert!(g.withdraw_candidate("A",1,"Approver","Again").is_err());
  assert_eq!(g.approval_candidate("A",1).unwrap().source,source);
  assert_eq!(fs::read_dir(o).unwrap().count(),0);
 }
 #[test]
 fn rejects_unrenderable_relative_pdf_links_before_capture(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  g.create_collection("policies",crate::collections::Collection{schema_version:1,name:"Policies".into(),required_metadata:vec![],review_interval_months:12}).unwrap();
  let path=Path::new("a.md");
  let source="---\nid: A\ntitle: A\ncollection: policies\n---\nSee [local](./other.md).";
  let saved=g.create_managed_document(path,source).unwrap();
  g.checkpoint(path,saved.hash,"Initial").unwrap();
  g.request_review("A",1,"Reviewer").unwrap();
  let err=g.capture_approval_candidate(path,1,saved.hash,"Approver").unwrap_err();
  assert!(err.to_string().contains("Unrenderable"),"{err}");
  assert!(g.approval_candidate("A",1).is_err());
  assert_eq!(fs::read_dir(o).unwrap().count(),0);
 }
}

#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct CandidateWithdrawal{
 pub schema_version:u32,pub id:String,pub number:u64,pub hash:[u8;32],
 pub actor:String,pub reason:String,pub withdrawn_at_unix:u64,
}
impl WriterGuard{
 /// Withdraw a candidate without deleting or modifying captured bytes.
 pub fn withdraw_candidate(&self,id:&str,number:u64,actor:&str,reason:&str)->io::Result<CandidateWithdrawal>{
  if actor.trim().is_empty()||actor.len()>240||actor.chars().any(char::is_control)||reason.trim().is_empty()||reason.len()>2000{return Err(io::Error::other("Actor and withdrawal reason required"));}
  let candidate=self.approval_candidate(id,number)?;
  let record=CandidateWithdrawal{schema_version:1,id:id.into(),number,hash:candidate.hash,actor:actor.into(),reason:reason.into(),withdrawn_at_unix:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(io::Error::other)?.as_secs()};
  let dir=directory(self,id,false)?;
  let mut staged=tempfile::NamedTempFile::new_in(&dir)?;
  staged.write_all(&serde_json::to_vec(&record).map_err(io::Error::other)?)?;
  staged.as_file().sync_all()?;
  staged.persist_noclobber(dir.join(format!("{number:020}.candidate-withdrawn"))).map_err(|e|e.error)?;
  Ok(record)
 }
 pub fn candidate_withdrawal(&self,id:&str,number:u64)->io::Result<Option<CandidateWithdrawal>>{
  let candidate=self.approval_candidate(id,number)?;
  let path=directory(self,id,false)?.join(format!("{number:020}.candidate-withdrawn"));
  let meta=match fs::symlink_metadata(&path){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e)};
  if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid withdrawal record"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
  if bytes.len()>65536{return Err(io::Error::other("Withdrawal size limit"));}
  let record:CandidateWithdrawal=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  if record.schema_version!=1||record.id!=id||record.number!=number||record.hash!=candidate.hash{return Err(io::Error::other("Withdrawal integrity failure"));}
  Ok(Some(record))
 }
}

#[derive(Debug,serde::Serialize,serde::Deserialize)]
pub struct CandidateSupersession{
 pub schema_version:u32,pub id:String,pub number:u64,pub hash:[u8;32],
 pub successor:u64,pub successor_hash:[u8;32],pub actor:String,pub recorded_at_unix:u64,
}
impl WriterGuard{
 pub fn supersede_candidate(&self,id:&str,number:u64,successor:u64,actor:&str)->io::Result<CandidateSupersession>{
  if successor<=number||actor.trim().is_empty()||actor.len()>240||actor.chars().any(char::is_control){return Err(io::Error::other("Invalid successor or actor"));}
  let old=self.approval_candidate(id,number)?;
  let new=self.approval_candidate(id,successor)?;
  if self.candidate_withdrawal(id,number)?.is_some()||self.candidate_withdrawal(id,successor)?.is_some()||self.returned(id,successor)?{return Err(io::Error::other("Inactive candidate"));}
  let dir=directory(self,id,false)?;
  let record=CandidateSupersession{schema_version:1,id:id.into(),number,hash:old.hash,successor,successor_hash:new.hash,actor:actor.into(),recorded_at_unix:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(io::Error::other)?.as_secs()};
  let mut staged=tempfile::NamedTempFile::new_in(&dir)?;
  staged.write_all(&serde_json::to_vec(&record).map_err(io::Error::other)?)?;
  staged.as_file().sync_all()?;
  staged.persist_noclobber(dir.join(format!("{number:020}.candidate-superseded"))).map_err(|e|e.error)?;
  Ok(record)
 }
 pub fn candidate_supersession(&self,id:&str,number:u64)->io::Result<Option<CandidateSupersession>>{
  let old=self.approval_candidate(id,number)?;
  let path=directory(self,id,false)?.join(format!("{number:020}.candidate-superseded"));
  let meta=match fs::symlink_metadata(&path){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(e)};
  if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid supersession record"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
  if bytes.len()>65536{return Err(io::Error::other("Supersession size limit"));}
  let record:CandidateSupersession=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  if record.schema_version!=1||record.id!=id||record.number!=number||record.hash!=old.hash||record.successor<=number{return Err(io::Error::other("Supersession integrity failure"));}
  if self.approval_candidate(id,record.successor)?.hash!=record.successor_hash{return Err(io::Error::other("Successor integrity failure"));}
  Ok(Some(record))
 }
}

#[derive(Debug,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinalApproval{
 pub schema_version:u32,pub id:String,pub number:u64,pub source_hash:[u8;32],
 pub candidate_hash:[u8;32],pub actor:String,pub approved_at_unix:u64,
}
fn candidate_digest(candidate:&ApprovalCandidate)->io::Result<[u8;32]>{
 Ok(Sha256::digest(serde_json::to_vec(candidate).map_err(io::Error::other)?).into())
}
impl WriterGuard{
 /// Explicit approval of a captured candidate, not permission to publish.
 pub fn finalise_approval(&self,id:&str,number:u64,expected_candidate:[u8;32],actor:&str)->io::Result<FinalApproval>{
  let candidate=self.approval_candidate(id,number)?;
  if actor.trim().is_empty()||actor.len()>240||actor.chars().any(char::is_control)||actor!=candidate.approver{return Err(io::Error::other("Approver identity mismatch"));}
  if self.returned(id,number)?||self.candidate_withdrawal(id,number)?.is_some()||self.candidate_supersession(id,number)?.is_some(){return Err(io::Error::other("Inactive candidate"));}
  let digest=candidate_digest(&candidate)?;
  if digest!=expected_candidate{return Err(io::Error::other("Candidate changed since review"));}
  // Require the currently discoverable dependency snapshot to match the reviewed bytes.
  let current=self.discover_dependency_snapshot(&candidate.source_path,&candidate.source)?;
  if !crate::dependencies::dependency_changes(&candidate.dependencies,&current)?.is_empty(){return Err(io::Error::other("Dependencies changed since capture"));}
  let record=FinalApproval{schema_version:1,id:id.into(),number,source_hash:candidate.hash,candidate_hash:digest,actor:actor.into(),approved_at_unix:std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(io::Error::other)?.as_secs()};
  let dir=directory(self,id,false)?;let mut file=tempfile::NamedTempFile::new_in(&dir)?;
  file.write_all(&serde_json::to_vec(&record).map_err(io::Error::other)?)?;file.as_file().sync_all()?;
  file.persist_noclobber(dir.join(format!("{number:020}.approved"))).map_err(|e|e.error)?;Ok(record)
 }
 pub fn approval_candidate_digest(&self,id:&str,number:u64)->io::Result<[u8;32]>{candidate_digest(&self.approval_candidate(id,number)?)}
 pub fn approved_snapshot(&self,id:&str,number:u64)->io::Result<(ApprovalCandidate,FinalApproval)>{
  let candidate=self.approval_candidate(id,number)?;
  if self.returned(id,number)?||self.candidate_withdrawal(id,number)?.is_some()||self.candidate_supersession(id,number)?.is_some(){return Err(io::Error::other("Inactive approval"));}
  let path=directory(self,id,false)?.join(format!("{number:020}.approved"));let m=fs::symlink_metadata(&path)?;
  if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid approval record"));}
  let mut bytes=Vec::new();fs::File::open(path)?.take(65537).read_to_end(&mut bytes)?;
  if bytes.len()>65536{return Err(io::Error::other("Approval record size limit"));}
  let record:FinalApproval=serde_json::from_slice(&bytes).map_err(io::Error::other)?;
  if record.schema_version!=1||record.id!=id||record.number!=number||record.source_hash!=candidate.hash||record.candidate_hash!=candidate_digest(&candidate)?||record.actor!=candidate.approver{return Err(io::Error::other("Approval integrity failure"));}
  Ok((candidate,record))
 }
}
