//! Explicitly configured trusted local executables; not an OS sandbox.
use std::{fs,io::{self,Read},path::Path,process::{Command,Stdio},time::{Duration,Instant}};
pub(crate) fn run(executable:&Path,dir:&Path,args:&[std::ffi::OsString],output:&Path,limit:u64)->io::Result<Vec<u8>>{
 if !executable.is_absolute(){return Err(io::Error::other("Absolute executable path required"));}
 let m=fs::symlink_metadata(executable)?;
 if !m.is_file()||m.file_type().is_symlink(){return Err(io::Error::other("Invalid executable"));}
 if output.parent()!=Some(dir)||output.symlink_metadata().is_ok(){return Err(io::Error::other("Invalid converter output"));}
 let mut child=Command::new(executable).args(args).current_dir(dir).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
 let start=Instant::now();
 loop{
  match child.try_wait(){
   Ok(Some(status))=>{if !status.success(){return Err(io::Error::other("Converter failed"));}break;},
   Ok(None)=>{},
   Err(e)=>{let _=child.kill();let _=child.wait();return Err(e);}
  }
  if start.elapsed()>=Duration::from_secs(60)||fs::symlink_metadata(output).is_ok_and(|m|m.len()>limit){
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
