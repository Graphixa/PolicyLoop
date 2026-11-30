//! Explicitly configured trusted local executables; not an OS sandbox.
use std::{fs,io::{self,Read},path::Path,process::{Command,Stdio},time::{Duration,Instant}};
pub(crate) fn run(executable:&Path,dir:&Path,args:&[std::ffi::OsString],output:&Path,limit:u64)->io::Result<Vec<u8>>{
 if !executable.is_absolute(){return Err(io::Error::other("Absolute executable path required"));}
 let m=fs::symlink_metadata(executable)?;
 if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid executable"));}
 let directory=fs::symlink_metadata(dir)?;
 if !directory.is_dir()||directory.file_type().is_symlink()||fs::canonicalize(dir)?!=dir{return Err(io::Error::other("Invalid converter directory"));}
 if output.parent()!=Some(dir){return Err(io::Error::other("Invalid converter output"));}
 match fs::symlink_metadata(output){Err(e) if e.kind()==io::ErrorKind::NotFound=>(),Err(e)=>return Err(e),Ok(_)=>return Err(io::Error::other("Converter output already exists"))}
 let diagnostic=tempfile::NamedTempFile::new_in(dir)?;
 let mut child=Command::new(executable).args(args).current_dir(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(diagnostic.reopen()?)).spawn()?;
 let start=Instant::now();
 loop{
  match child.try_wait(){
   Ok(Some(status))=>{if !status.success(){let mut message=Vec::new();diagnostic.reopen()?.take(8192).read_to_end(&mut message)?;return Err(io::Error::other(format!("Converter failed ({status}): {}",String::from_utf8_lossy(&message))));}break;},
   Ok(None)=>{},
   Err(e)=>{let _=child.kill();let _=child.wait();return Err(e);}
  }
  if start.elapsed()>=Duration::from_secs(60)||diagnostic.as_file().metadata().map_or(true,|m|m.len()>1024*1024)||fs::symlink_metadata(output).is_ok_and(|m|!m.is_file()||m.file_type().is_symlink()||m.len()>limit){
   let _=child.kill();let _=child.wait();return Err(io::Error::other("Converter time or output limit"));
  }
  std::thread::sleep(Duration::from_millis(50));
 }
 let m=fs::symlink_metadata(output)?;
 if !m.is_file()||m.file_type().is_symlink()||m.len()>limit{return Err(io::Error::other("Invalid converter output"));}
 let mut bytes=Vec::new();fs::File::open(output)?.take(limit+1).read_to_end(&mut bytes)?;
 if bytes.len() as u64>limit{return Err(io::Error::other("Converter output limit"));}
 Ok(bytes)
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn rejects_relative_executable_and_existing_output(){
  let temp=tempfile::tempdir().unwrap();let dir=fs::canonicalize(temp.path()).unwrap();
  let output=dir.join("output");let executable=std::env::current_exe().unwrap();
  assert!(run(Path::new("typst"),&dir,&[],&output,1024).is_err());
  fs::write(&output,b"preserve").unwrap();
  assert!(run(&executable,&dir,&[],&output,1024).is_err());
  assert_eq!(fs::read(&output).unwrap(),b"preserve");
 }
}
