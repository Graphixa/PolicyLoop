//! Bounded, content-addressed import of raster assets. No remote fetching.
use crate::locking::WriterGuard;
use sha2::{Digest,Sha256};
use std::{fs,io::{self,Write,Read},path::PathBuf};
const LIMIT:usize=16*1024*1024;
fn extension(bytes:&[u8])->io::Result<&'static str>{
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n"){Ok("png")}
    else if bytes.starts_with(&[0xff,0xd8,0xff]){Ok("jpg")}
    else if bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a"){Ok("gif")}
    else{Err(io::Error::other("Unsupported raster asset signature"))}
}
impl WriterGuard{
    pub fn import_asset(&self,bytes:&[u8])->io::Result<PathBuf>{
        if bytes.len()>LIMIT{return Err(io::Error::other("Asset exceeds size limit"));}
        policyloop_format::raster::dimensions(bytes).map_err(io::Error::other)?;
        let ext=extension(bytes)?;
        let directory=self.source.join("assets");
        let meta=fs::symlink_metadata(&directory)?;
        if !meta.is_dir()||meta.file_type().is_symlink()||!fs::canonicalize(&directory)?.starts_with(&self.source){return Err(io::Error::other("Invalid asset directory"));}
        let name=format!("{:x}.{ext}",Sha256::digest(bytes));
        let path=directory.join(&name);
        let mut staged=tempfile::NamedTempFile::new_in(&directory)?;
        staged.write_all(bytes)?;
        staged.as_file().sync_all()?;
        match staged.persist_noclobber(&path){
            Ok(_)=>{},
            Err(e) if e.error.kind()==io::ErrorKind::AlreadyExists=>{
                let meta=fs::symlink_metadata(&path)?;
                if !meta.is_file()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid existing asset"));}
                let mut existing=Vec::new();
                fs::File::open(&path)?.take((LIMIT+1) as u64).read_to_end(&mut existing)?;
                if existing!=bytes{return Err(io::Error::other("Asset hash collision or external modification"));}
            },
            Err(e)=>return Err(e.error),
        }
        Ok(PathBuf::from("assets").join(name))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn deduplicates_and_rejects_unknown_signatures(){
        let temp=tempfile::tempdir().unwrap();
        let source=temp.path().join("private");
        let output=temp.path().join("staff");
        fs::create_dir(&source).unwrap();fs::create_dir(&output).unwrap();
        let workspace=crate::workspace::Workspace::initialise(&source,&output,"Test").unwrap();
        let guard=WriterGuard::acquire(&workspace).unwrap();
        let bytes=b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x01\x00\x00\x00\x01";
        let path=guard.import_asset(bytes).unwrap();
        assert_eq!(guard.import_asset(bytes).unwrap(),path);
        assert_eq!(fs::read(source.join(path)).unwrap(),bytes);
        assert!(guard.import_asset(b"<svg/>").is_err());
    }
}

impl WriterGuard {
    /// Import for an existing document and return a portable Markdown destination.
    pub fn import_document_asset(&self, document:&std::path::Path, bytes:&[u8])->io::Result<String>{
        self.read_document(document)?;
        let depth=document.components().count();
        let asset=self.import_asset(bytes)?;
        let name=asset.file_name().and_then(|s|s.to_str()).ok_or_else(||io::Error::other("Invalid asset filename"))?;
        Ok(format!("{}assets/{name}","../".repeat(depth)))
    }
}
