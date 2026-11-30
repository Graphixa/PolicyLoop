//! Local CLI. Publication remains disabled until approval integration.
use policyloop_core::{workspace::Workspace,locking::WriterGuard,register};
use std::{io::{self,Write},path::PathBuf};
fn run(args:Vec<std::ffi::OsString>,out:&mut impl Write)->io::Result<()>{
 if args.len()<3||args.len()>4{return Err(io::Error::other("Usage: policyloop <validate|register|reminders> <private-root> <staff-root> [YYYY-MM-DD]"));}
 let command=args[0].to_str().ok_or_else(||io::Error::other("Invalid command"))?;
 if !matches!(command,"validate"|"register"|"reminders"){return Err(io::Error::other("Unsupported command"));}
 if args.len()!=if command=="reminders"{4}else{3}{return Err(io::Error::other("Incorrect argument count"));}
 let workspace=Workspace::open(&PathBuf::from(&args[1]),&PathBuf::from(&args[2]))?;
 let guard=WriterGuard::acquire(&workspace)?;
 let entries=guard.list_documents()?;
 match command{
  "validate"=>{
   guard.list_collections()?;
   for entry in &entries{
    let snapshot=guard.read_document(&entry.path)?;
    guard.validate_managed_document(&entry.path,&snapshot.text,true)?;
   }
   writeln!(out,"Validated {} documents",entries.len())?;
  },
  "register"=>out.write_all(register::csv(&entries).as_bytes())?,
  "reminders"=>{
   let today=args[3].to_str().ok_or_else(||io::Error::other("Invalid date"))?;
   serde_json::to_writer_pretty(&mut *out,&guard.review_reminders(today)?).map_err(io::Error::other)?;
   writeln!(out)?;
  },
  _=>unreachable!(),
 }
 Ok(())
}
fn main()->std::process::ExitCode{
 match run(std::env::args_os().skip(1).collect(),&mut io::stdout().lock()){
  Ok(())=>std::process::ExitCode::SUCCESS,
  Err(e)=>{eprintln!("PolicyLoop: {e}");std::process::ExitCode::FAILURE}
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn rejects_unknown_commands_and_missing_arguments(){
  assert!(run(vec![],&mut Vec::new()).is_err());
  assert!(run(vec!["publish".into(),"private".into(),"staff".into()],&mut Vec::new()).is_err());
 }
 #[test]fn validates_empty_workspace_and_exports_register(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  std::fs::create_dir(&s).unwrap();std::fs::create_dir(&o).unwrap();Workspace::initialise(&s,&o,"Test").unwrap();
  let args=|cmd:&str|vec![cmd.into(),s.clone().into_os_string(),o.clone().into_os_string()];
  let mut out=Vec::new();run(args("validate"),&mut out).unwrap();assert_eq!(out,b"Validated 0 documents\n");
  out.clear();run(args("register"),&mut out).unwrap();assert!(out.starts_with(b"ID,Title,Path"));
  assert_eq!(std::fs::read_dir(o).unwrap().count(),0);
 }
}
