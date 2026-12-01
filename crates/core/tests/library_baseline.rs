use policyloop_core::{workspace::Workspace,locking::WriterGuard};
use std::{fs,path::Path,time::Instant};
#[test]
fn synthetic_library_baseline(){
 let t=tempfile::tempdir().unwrap();let source=t.path().join("private");let staff=t.path().join("staff");
 fs::create_dir(&source).unwrap();fs::create_dir(&staff).unwrap();
 let workspace=Workspace::initialise(&source,&staff,"Synthetic benchmark").unwrap();
 let guard=WriterGuard::acquire(&workspace).unwrap();
 for i in 0..250{
  let name=format!("policy-{i:03}.md");
  let body=format!("---\nid: SYN-{i:03}\ntitle: Synthetic policy {i}\n---\n## Purpose\n\n{}\n","Synthetic content. ".repeat(100));
  guard.create_document(Path::new(&name),&body).unwrap();
 }
 let start=Instant::now();let entries=guard.list_documents().unwrap();let scan=start.elapsed();
 assert_eq!(entries.len(),250);assert!(entries.iter().all(|e|!e.duplicate_id));
 let start=Instant::now();let reference=guard.resolve_document_reference("SYN-249").unwrap();let lookup=start.elapsed();
 assert_eq!(reference.path,Path::new("policy-249.md"));
 assert_eq!(fs::read_dir(staff).unwrap().count(),0);
 eprintln!("250 synthetic documents: scan={scan:?}, stable ID lookup={lookup:?}");
}
