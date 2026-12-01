//! Explicit dependency snapshots. Discovery and completeness validation are separate.
use crate::locking::WriterGuard;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read},
    path::{Component, Path},
};
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct PinnedDependency {
    pub path: String,
    pub hash: [u8; 32],
    pub bytes: Vec<u8>,
}
impl WriterGuard {
    pub fn pin_dependencies(&self, paths: &[String]) -> io::Result<Vec<PinnedDependency>> {
        if paths.len() > 128 {
            return Err(io::Error::other("Too many dependencies"));
        }
        let mut result = Vec::new();
        let mut total = 0usize;
        let mut seen = std::collections::HashSet::new();
        for relative in paths {
            let mut parts = Path::new(relative).components();
            if !matches!(parts.next(),Some(Component::Normal(n)) if n=="assets"||n=="components") {
                return Err(io::Error::other(
                    "Dependency must be in assets or components",
                ));
            }
            let mut path = self.source.clone();
            for part in Path::new(relative).components() {
                let Component::Normal(name) = part else {
                    return Err(io::Error::other("Unsafe dependency path"));
                };
                let name = name
                    .to_str()
                    .ok_or_else(|| io::Error::other("Invalid path encoding"))?;
                crate::paths::validate_component(name)?;
                path.push(name);
                if fs::symlink_metadata(&path)?.file_type().is_symlink() {
                    return Err(io::Error::other("Symlink dependency"));
                }
            }
            let canonical = fs::canonicalize(&path)?;
            if !canonical.starts_with(&self.source)
                || !fs::metadata(&canonical)?.is_file()
                || !seen.insert(canonical.clone())
            {
                return Err(io::Error::other("Invalid or duplicate dependency"));
            }
            let mut bytes = Vec::new();
            fs::File::open(canonical)?
                .take(4 * 1024 * 1024 + 1)
                .read_to_end(&mut bytes)?;
            total += bytes.len();
            if bytes.len() > 4 * 1024 * 1024 || total > 16 * 1024 * 1024 {
                return Err(io::Error::other("Dependency size limit"));
            }
            result.push(PinnedDependency {
                path: relative.clone(),
                hash: Sha256::digest(&bytes).into(),
                bytes,
            });
        }
        Ok(result)
    }
}

// Experimental explicit component directive: a standalone line
// {{include:components/name.md}}. Resolve from pinned bytes, not live rereads.
impl WriterGuard {
    pub fn discover_components(&self, body: &str) -> io::Result<Vec<PinnedDependency>> {
        fn visit(
            g: &WriterGuard,
            body: &str,
            stack: &mut Vec<String>,
            pins: &mut Vec<PinnedDependency>,
            total: &mut usize,
        ) -> io::Result<()> {
            if stack.len() > 16 {
                return Err(io::Error::other("Component nesting limit"));
            }
            let code_ranges: Vec<_> = pulldown_cmark::Parser::new(body)
                .into_offset_iter()
                .filter_map(|(event, range)| match event {
                    pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_)) => Some(range),
                    _ => None,
                })
                .collect();
            let mut offset = 0;
            for raw in body.split_inclusive('\n') {
                let start = offset;
                offset += raw.len();
                if code_ranges.iter().any(|r| r.contains(&start)) {
                    continue;
                }
                let line = raw;
                let line = line.trim();
                if !line.contains("{{include:") {
                    continue;
                }
                let path = line
                    .strip_prefix("{{include:")
                    .and_then(|s| s.strip_suffix("}}"))
                    .ok_or_else(|| io::Error::other("Malformed component directive"))?;
                if !path.starts_with("components/")
                    || !path.ends_with(".md")
                    || !path
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"/_-.".contains(&b))
                    || path
                        .split('/')
                        .any(|p| p.is_empty() || p == "." || p == "..")
                {
                    return Err(io::Error::other("Invalid component reference"));
                }
                let key = path.to_ascii_lowercase();
                if stack.contains(&key) {
                    return Err(io::Error::other("Component cycle"));
                }
                if pins.iter().any(|p| p.path == path) {
                    continue;
                }
                if pins.iter().any(|p| p.path.eq_ignore_ascii_case(path)) {
                    return Err(io::Error::other("Ambiguous component case"));
                }
                if pins.len() >= 128 {
                    return Err(io::Error::other("Component count limit"));
                }
                let pin = g
                    .pin_dependencies(&[path.to_string()])?
                    .pop()
                    .ok_or_else(|| io::Error::other("Missing component"))?;
                *total += pin.bytes.len();
                if *total > 16 * 1024 * 1024 {
                    return Err(io::Error::other("Component byte limit"));
                }
                let text = String::from_utf8(pin.bytes.clone()).map_err(io::Error::other)?;
                pins.push(pin);
                stack.push(key);
                visit(g, &text, stack, pins, total)?;
                stack.pop();
            }
            Ok(())
        }
        let mut pins = Vec::new();
        visit(self, body, &mut Vec::new(), &mut pins, &mut 0)?;
        Ok(pins)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pins_bytes_and_rejects_escape() {
        let t = tempfile::tempdir().unwrap();
        let s = t.path().join("private");
        let o = t.path().join("staff");
        fs::create_dir(&s).unwrap();
        fs::create_dir(&o).unwrap();
        let w = crate::workspace::Workspace::initialise(&s, &o, "Test").unwrap();
        let g = WriterGuard::acquire(&w).unwrap();
        fs::write(s.join("assets/a.txt"), "original").unwrap();
        let pins = g.pin_dependencies(&["assets/a.txt".into()]).unwrap();
        fs::write(s.join("assets/a.txt"), "changed").unwrap();
        assert_eq!(pins[0].bytes, b"original");
        assert!(g
            .pin_dependencies(&["assets/../workspace.yaml".into()])
            .is_err());
        fs::write(s.join("components/a.md"), "{{include:components/b.md}}").unwrap();
        fs::write(s.join("components/b.md"), "Text").unwrap();
        assert_eq!(
            g.discover_components("{{include:components/a.md}}")
                .unwrap()
                .len(),
            2
        );
        assert!(g
            .discover_components("```\n{{include:components/missing.md}}\n```")
            .unwrap()
            .is_empty());
        fs::write(s.join("components/b.md"), "{{include:components/a.md}}").unwrap();
        assert!(g
            .discover_components("{{include:components/a.md}}")
            .is_err());
    }
}

impl WriterGuard {
 /// Discover local Markdown image dependencies relative to a workspace source file.
 /// Remote, encoded and ambiguous destinations are rejected rather than fetched.
 pub fn discover_assets(&self, source_path:&str, body:&str)->io::Result<Vec<PinnedDependency>>{
  use pulldown_cmark::{Parser,Event,Tag,Options};
  if body.len()>4*1024*1024{return Err(io::Error::other("Document size limit"));}
  let mut base=Vec::new();
  for part in Path::new(source_path).components(){
   let Component::Normal(name)=part else{return Err(io::Error::other("Invalid source path"));};
   base.push(name.to_str().ok_or_else(||io::Error::other("Invalid source path"))?.to_string());
  }
  if base.len()<2||!matches!(base[0].as_str(),"content"|"components"){return Err(io::Error::other("Invalid source root"));}
  base.pop();
  let mut paths:Vec<String>=Vec::new();
  for event in Parser::new_ext(body,Options::ENABLE_TABLES|Options::ENABLE_FOOTNOTES){
   if let Event::Start(Tag::Image{dest_url,..})=event{
    let url=dest_url.as_ref();
    if url.is_empty()||!url.bytes().all(|b|b.is_ascii_alphanumeric()||b"/_.-".contains(&b)){return Err(io::Error::other("Unsupported image destination"));}
    let mut parts=base.clone();
    for part in url.split('/'){
     match part{
      ""|"."=>return Err(io::Error::other("Ambiguous image destination")),
      ".."=>{parts.pop().ok_or_else(||io::Error::other("Image escapes workspace"))?;},
      name=>parts.push(name.to_string()),
     }
    }
    if parts.len()<2||parts[0]!="assets"{return Err(io::Error::other("Image must resolve within assets"));}
    let path=parts.join("/");
    if paths.iter().any(|p|p.eq_ignore_ascii_case(&path)&&p!=&path){return Err(io::Error::other("Ambiguous asset case"));}
    if !paths.contains(&path){paths.push(path);}
    if paths.len()>128{return Err(io::Error::other("Too many assets"));}
   }
  }
  self.pin_dependencies(&paths)
 }
}
#[cfg(test)]
mod asset_discovery_tests{
 use super::*;
 #[test]
 fn resolves_relative_images_and_rejects_remote_or_escape(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  fs::write(s.join("assets/a.png"),b"synthetic").unwrap();
  let pins=g.discover_assets("content/policies/a.md","![a](../../assets/a.png) ![b](../../assets/a.png)").unwrap();
  assert_eq!(pins.len(),1);assert_eq!(pins[0].path,"assets/a.png");
  assert!(g.discover_assets("content/a.md","![a](https://example.com/a.png)").is_err());
  assert!(g.discover_assets("content/a.md","![a](../../assets/a.png)").is_err());
  assert!(g.discover_assets("content/a.md","`![a](missing.png)`").unwrap().is_empty());
 }
}

impl WriterGuard {
 /// Collect experimental component and image closure from the same pinned component bytes.
 /// This is not an approval validator: other unsupported syntax still requires validation.
 pub fn discover_dependency_snapshot(&self,source_path:&str,body:&str)->io::Result<Vec<PinnedDependency>>{
  let mut pins=self.discover_components(body)?;
  let mut images=self.discover_assets(source_path,body)?;
  for component in &pins{
   let text=std::str::from_utf8(&component.bytes).map_err(io::Error::other)?;
   for asset in self.discover_assets(&component.path,text)?{
    if let Some(existing)=images.iter().find(|p|p.path.eq_ignore_ascii_case(&asset.path)){
     if existing.path!=asset.path||existing.hash!=asset.hash{return Err(io::Error::other("Asset changed or ambiguous case"));}
    }else{images.push(asset);}
    if images.len()+pins.len()>128{return Err(io::Error::other("Dependency count limit"));}
   }
  }
  pins.extend(images);
  if pins.len()>128||pins.iter().map(|p|p.bytes.len()).sum::<usize>()>16*1024*1024{return Err(io::Error::other("Dependency snapshot limit"));}
  pins.sort_by(|a,b|a.path.cmp(&b.path));
  Ok(pins)
 }
}
#[cfg(test)]
mod closure_tests{
 use super::*;
 #[test]
 fn includes_images_from_nested_components(){
  let t=tempfile::tempdir().unwrap();let s=t.path().join("private");let o=t.path().join("staff");
  fs::create_dir(&s).unwrap();fs::create_dir(&o).unwrap();
  let w=crate::workspace::Workspace::initialise(&s,&o,"Test").unwrap();let g=WriterGuard::acquire(&w).unwrap();
  fs::write(s.join("assets/a.png"),b"synthetic").unwrap();
  fs::write(s.join("components/a.md"),"{{include:components/b.md}}").unwrap();
  fs::write(s.join("components/b.md"),"![a](../assets/a.png)").unwrap();
  let pins=g.discover_dependency_snapshot("content/a.md","{{include:components/a.md}}").unwrap();
  assert_eq!(pins.iter().map(|p|p.path.as_str()).collect::<Vec<_>>(),vec!["assets/a.png","components/a.md","components/b.md"]);
  fs::write(s.join("assets/a.png"),b"changed").unwrap();
  assert_eq!(pins[0].bytes,b"synthetic");
 }
}

#[derive(Debug,PartialEq,Eq,serde::Serialize)]
#[serde(rename_all="snake_case")]
pub enum DependencyChangeKind{Added,Removed,Modified}
#[derive(Debug,PartialEq,Eq,serde::Serialize)]
pub struct DependencyChange{pub path:String,pub kind:DependencyChangeKind}
/// Compare two captured dependency sets without reading mutable workspace files.
pub fn dependency_changes(before:&[PinnedDependency],after:&[PinnedDependency])->io::Result<Vec<DependencyChange>>{
 use std::collections::{BTreeMap,BTreeSet};
 fn index(pins:&[PinnedDependency])->io::Result<BTreeMap<&str,[u8;32]>>{
  let mut result=BTreeMap::new();let mut names=BTreeSet::new();
  if pins.len()>128{return Err(io::Error::other("Dependency count limit"));}
  for pin in pins{
   let hash:[u8;32]=Sha256::digest(&pin.bytes).into();
   if hash!=pin.hash||!names.insert(pin.path.to_ascii_lowercase()){return Err(io::Error::other("Invalid dependency snapshot"));}
   result.insert(pin.path.as_str(),pin.hash);
  }
  Ok(result)
 }
 let a=index(before)?;let b=index(after)?;
 let paths:BTreeSet<_>=a.keys().chain(b.keys()).copied().collect();
 Ok(paths.into_iter().filter_map(|path|{
  let kind=match(a.get(path),b.get(path)){
   (None,Some(_))=>DependencyChangeKind::Added,
   (Some(_),None)=>DependencyChangeKind::Removed,
   (Some(x),Some(y)) if x!=y=>DependencyChangeKind::Modified,
   _=>return None,
  };
  Some(DependencyChange{path:path.into(),kind})
 }).collect())
}
#[cfg(test)]
mod impact_tests{
 use super::*;
 fn pin(path:&str,bytes:&[u8])->PinnedDependency{PinnedDependency{path:path.into(),hash:Sha256::digest(bytes).into(),bytes:bytes.to_vec()}}
 #[test]fn classifies_changes_in_stable_order(){
  let a=vec![pin("assets/a.png",b"a"),pin("assets/b.png",b"b")];
  let b=vec![pin("assets/b.png",b"changed"),pin("assets/c.png",b"c")];
  let changes=dependency_changes(&a,&b).unwrap();
  assert_eq!(changes.iter().map(|c|&c.kind).collect::<Vec<_>>(),vec![&DependencyChangeKind::Removed,&DependencyChangeKind::Modified,&DependencyChangeKind::Added]);
  assert!(dependency_changes(&a,&a).unwrap().is_empty());
 }
}

 /// Expand only captured component bytes. No workspace reads or asset rebasing.
 /// Images remain unsupported by the current approved renderers.
 pub fn expand_pinned_components(body:&str,pins:&[PinnedDependency])->io::Result<String>{
  dependency_changes(pins,pins)?;
  if pins.iter().any(|p|!p.path.starts_with("components/")||p.bytes.len()>4*1024*1024)||pins.iter().map(|p|p.bytes.len()).sum::<usize>()>16*1024*1024{return Err(io::Error::other("Unsupported pinned dependency"));}
  fn expand(body:&str,pins:&[PinnedDependency],stack:&mut Vec<String>,used:&mut std::collections::HashSet<String>,out:&mut String)->io::Result<()>{
   if stack.len()>16||body.len()>4*1024*1024{return Err(io::Error::other("Component expansion limit"));}
   let ranges:Vec<_>=pulldown_cmark::Parser::new(body).into_offset_iter().filter_map(|(e,r)|if matches!(e,pulldown_cmark::Event::Start(pulldown_cmark::Tag::CodeBlock(_))){Some(r)}else{None}).collect();
   let mut offset=0;
   for raw in body.split_inclusive('\n'){
    let start=offset;offset+=raw.len();let line=raw.trim();
    if !ranges.iter().any(|r|r.contains(&start))&&line.contains("{{include:"){
     let path=line.strip_prefix("{{include:").and_then(|s|s.strip_suffix("}}")).ok_or_else(||io::Error::other("Malformed component directive"))?;
     if !path.starts_with("components/")||!path.ends_with(".md")||!path.bytes().all(|b|b.is_ascii_alphanumeric()||b"/_-.".contains(&b))||path.split('/').any(|p|p.is_empty()||p=="."||p==".."){return Err(io::Error::other("Invalid component path"));}
     if stack.iter().any(|p|p.eq_ignore_ascii_case(path)){return Err(io::Error::other("Component cycle"));}
     let pin=pins.iter().find(|p|p.path==path).ok_or_else(||io::Error::other("Missing pinned component"))?;
     used.insert(path.into());stack.push(path.into());out.push_str("\n\n");
     expand(std::str::from_utf8(&pin.bytes).map_err(io::Error::other)?,pins,stack,used,out)?;
     stack.pop();out.push_str("\n\n");
    }else{out.push_str(raw);}
    if out.len()>4*1024*1024{return Err(io::Error::other("Expanded source size limit"));}
   }
   Ok(())
  }
  let mut out=String::new();let mut used=std::collections::HashSet::new();
  expand(body,pins,&mut Vec::new(),&mut used,&mut out)?;
  if used.len()!=pins.len(){return Err(io::Error::other("Unused pinned dependency"));}
  Ok(out)
 }
 #[cfg(test)]
 mod expansion_tests{
  use super::*;
  fn pin(path:&str,text:&str)->PinnedDependency{PinnedDependency{path:path.into(),hash:Sha256::digest(text.as_bytes()).into(),bytes:text.as_bytes().to_vec()}}
  #[test]fn expands_nested_captured_components_and_rejects_missing_or_unused(){
   let pins=vec![pin("components/a.md","{{include:components/b.md}}"),pin("components/b.md","Captured text")];
   assert!(expand_pinned_components("{{include:components/a.md}}",&pins).unwrap().contains("Captured text"));
   assert!(expand_pinned_components("{{include:components/a.md}}",&pins[..1]).is_err());
   assert!(expand_pinned_components("Plain",&pins).is_err());
  }
 }

#[derive(Debug,serde::Serialize)]
pub struct DependencyImpact{pub path:std::path::PathBuf,pub dependencies:Vec<String>,pub error:Option<String>}
impl WriterGuard{
 /// Scan working documents for references to a changed component or asset.
 /// Discovery errors are returned explicitly rather than treated as unaffected.
 pub fn dependency_impact(&self,changed:&str)->io::Result<Vec<DependencyImpact>>{
  if !(changed.starts_with("components/")||changed.starts_with("assets/"))||changed.split('/').any(|p|p.is_empty()||p=="."||p=="..")||!changed.bytes().all(|b|b.is_ascii_alphanumeric()||b"/_-.".contains(&b)){return Err(io::Error::other("Invalid changed dependency path"));}
  let mut result=Vec::new();
  for entry in self.list_documents()?{
   let discovery=(||->io::Result<Vec<PinnedDependency>>{
    let snapshot=self.read_document(&entry.path)?;
    let path=entry.path.to_str().ok_or_else(||io::Error::other("Invalid document path"))?.replace('\\',"/");
    self.discover_dependency_snapshot(&format!("content/{path}"),&snapshot.text)
   })();
   match discovery{
    Ok(pins) if pins.iter().any(|p|p.path.eq_ignore_ascii_case(changed))=>result.push(DependencyImpact{path:entry.path,dependencies:pins.into_iter().map(|p|p.path).collect(),error:None}),
    Ok(_)=>{},
    Err(e)=>result.push(DependencyImpact{path:entry.path,dependencies:Vec::new(),error:Some(e.to_string())})
   }
  }
  result.sort_by(|a,b|a.path.cmp(&b.path));Ok(result)
 }
}

 /// Resolve simple inline image references against captured workspace-relative
 /// assets, replacing destinations with opaque keys for the format renderers.
 pub fn resolve_pinned_images(source_path:&str,body:&str,pins:&[PinnedDependency])->io::Result<(String,std::collections::BTreeMap<String,Vec<u8>>)>{
  use pulldown_cmark::{Parser,Event,Tag};
  dependency_changes(pins,pins)?;
  let mut base:Vec<&str>=source_path.split('/').collect();
  if base.len()<2||!matches!(base[0],"content"|"components")||base.iter().any(|p|p.is_empty()||*p=="."||*p==".."||p.contains('\\')){return Err(io::Error::other("Invalid source path"));}
  base.pop();
  let mut assets=std::collections::BTreeMap::new();let mut edits=Vec::new();
  for (event,range) in Parser::new(body).into_offset_iter(){
   if let Event::Start(Tag::Image{dest_url,..})=event{
    let url=dest_url.as_ref();
    if !url.bytes().all(|b|b.is_ascii_alphanumeric()||b"/_.-".contains(&b)){return Err(io::Error::other("Invalid image destination"));}
    let mut parts=base.clone();
    for part in url.split('/'){match part{""|"."=>return Err(io::Error::other("Ambiguous image path")),".."=>{parts.pop().ok_or_else(||io::Error::other("Image escapes workspace"))?;},p=>parts.push(p)}}
    if parts.len()<2||parts[0]!="assets"{return Err(io::Error::other("Image outside assets"));}
    let path=parts.join("/");
    let pin=pins.iter().find(|p|p.path==path).ok_or_else(||io::Error::other("Missing pinned image"))?;
    policyloop_format::raster::mime(&pin.bytes).map_err(io::Error::other)?;
    let key=format!("asset-{:x}",Sha256::digest(&pin.bytes));
    let raw=&body[range.clone()];
    // Replace only the literal destination, never the adjacent attribute suffix.
    if !raw.starts_with("!["){return Err(io::Error::other("Unsupported image syntax"));}
    let mut matches=Vec::new();
    for (marker,skip,angled) in [(format!("]({url}"),2,false),(format!("](<{url}>"),3,true)]{
     for (offset,_) in raw.match_indices(&marker){
      let tail=&raw[offset+marker.len()..];
      if tail==")"||tail.starts_with(" ")||tail.starts_with("\t"){
       let start=offset+skip;
       let mut candidate=raw.to_owned();candidate.replace_range(start..start+url.len(),&key);
       let images:Vec<_>=Parser::new(&candidate).into_offset_iter().filter_map(|(e,r)|match e{Event::Start(Tag::Image{dest_url,..})=>Some((dest_url.into_string(),r)),_=>None}).collect();
       if images.len()==1&&images[0].0==key&&images[0].1==(0..candidate.len()){matches.push(start);}
      }
      let _=angled;
     }
    }
    if matches.len()!=1{return Err(io::Error::other("Ambiguous image destination"));}
    let start=range.start+matches[0];edits.push((start,start+url.len(),key.clone()));
    assets.entry(key).or_insert_with(||pin.bytes.clone());
   }
  }
  let mut rewritten=body.to_owned();
  for (start,end,key) in edits.into_iter().rev(){rewritten.replace_range(start..end,&key);}
  Ok((rewritten,assets))
 }
 #[cfg(test)]
 mod pinned_image_tests{
  use super::*;
  #[test]fn resolves_only_captured_bytes(){
   let bytes=b"\x89PNG\r\n\x1a\nsynthetic".to_vec();
   let pins=vec![PinnedDependency{path:"assets/a.png".into(),hash:Sha256::digest(&bytes).into(),bytes}];
   let (body,assets)=resolve_pinned_images("content/policies/a.md","![diagram](../../assets/a.png)",&pins).unwrap();
   assert!(body.contains("asset-"));assert_eq!(assets.len(),1);
   assert!(resolve_pinned_images("content/a.md","![a](../assets/missing.png)",&pins).is_err());
  }
 }

/// Resolve each component's images relative to its own captured source path
/// before expanding includes. Original captured bytes remain untouched.
pub fn expand_pinned_render_source(source_path:&str,body:&str,pins:&[PinnedDependency])->io::Result<(String,std::collections::BTreeMap<String,Vec<u8>>)>{
 dependency_changes(pins,pins)?;
 let (body,mut assets)=resolve_pinned_images(source_path,body,pins)?;
 let mut components=Vec::new();
 for pin in pins{
  if pin.path.starts_with("components/"){
   let text=std::str::from_utf8(&pin.bytes).map_err(io::Error::other)?;
   let (rewritten,images)=resolve_pinned_images(&pin.path,text,pins)?;
   assets.extend(images);
   let bytes=rewritten.into_bytes();
   components.push(PinnedDependency{path:pin.path.clone(),hash:Sha256::digest(&bytes).into(),bytes});
  }else if !pin.path.starts_with("assets/"){return Err(io::Error::other("Unsupported dependency"));}
 }
 let expanded=expand_pinned_components(&body,&components)?;
 Ok((expanded,assets))
}
#[cfg(test)]
mod combined_render_tests{
 use super::*;
 #[test]fn nested_component_images_use_component_directory(){
  fn pin(path:&str,bytes:&[u8])->PinnedDependency{PinnedDependency{path:path.into(),hash:Sha256::digest(bytes).into(),bytes:bytes.to_vec()}}
  let pins=vec![pin("components/nested/a.md",b"![diagram](../../assets/a.png)"),pin("assets/a.png",b"\x89PNG\r\n\x1a\nsynthetic")];
  let (body,assets)=expand_pinned_render_source("content/a.md","{{include:components/nested/a.md}}",&pins).unwrap();
  assert!(body.contains("![diagram](asset-"));assert_eq!(assets.len(),1);
 }
}

#[cfg(test)]mod pinned_attribute_tests{
 use super::*;
 #[test]fn preserves_suffix_in_document_and_component(){
  fn pin(path:&str,bytes:&[u8])->PinnedDependency{PinnedDependency{path:path.into(),hash:Sha256::digest(bytes).into(),bytes:bytes.to_vec()}}
  let suffix="{width=50% align=centre caption=Stage%201}";
  let component=format!("![Alt](../assets/a.png){suffix}");
  let pins=vec![pin("components/a.md",component.as_bytes()),pin("assets/a.png",b"\x89PNG\r\n\x1a\nsynthetic")];
  let body=format!("![Alt](<../assets/a.png>){suffix}\n\n{{{{include:components/a.md}}}}");
  let (expanded,assets)=expand_pinned_render_source("content/a.md",&body,&pins).unwrap();
  assert_eq!(expanded.matches(suffix).count(),2);assert_eq!(assets.len(),1);
 }
}

#[cfg(test)]mod titled_pin_tests{
 use super::*;
 #[test]fn preserves_title_and_suffix(){
 let bytes=b"\x89PNG\r\n\x1a\nsynthetic".to_vec();
 let pins=vec![PinnedDependency{path:"assets/a.png".into(),hash:Sha256::digest(&bytes).into(),bytes}];
 let (body,_)=resolve_pinned_images("content/a.md","![Alt](<../assets/a.png> \"Title\"){width=50%}",&pins).unwrap();
 assert!(body.contains("> \"Title\"){width=50%}"));
 }
}

impl WriterGuard {
 /// Enumerate component candidates without following symbolic links.
 pub fn list_component_paths(&self)->io::Result<Vec<String>>{
  fn walk(root:&std::path::Path,dir:&std::path::Path,depth:usize,out:&mut Vec<String>)->io::Result<()>{
   if depth>16{return Err(io::Error::other("Component directory depth limit"));}
   for entry in fs::read_dir(dir)?{
    let entry=entry?;let kind=entry.file_type()?;let path=entry.path();
    if kind.is_symlink(){continue;}
    if kind.is_dir(){walk(root,&path,depth+1,out)?;}
    else if kind.is_file(){
     let relative=path.strip_prefix(root).map_err(io::Error::other)?.to_str().ok_or_else(||io::Error::other("Invalid component path"))?.replace('\\',"/");
     if relative.ends_with(".md")&&relative.bytes().all(|b|b.is_ascii_alphanumeric()||b"/_-.".contains(&b)){
      if out.len()>=10000{return Err(io::Error::other("Component count limit"));}
      out.push(relative);
     }
    }
   }Ok(())
  }
  let dir=self.source.join("components");
  let meta=match fs::symlink_metadata(&dir){Ok(m)=>m,Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(vec![]),Err(e)=>return Err(e)};
  if !meta.is_dir()||meta.file_type().is_symlink(){return Err(io::Error::other("Invalid component directory"));}
  let mut out=Vec::new();walk(&self.source,&dir,0,&mut out)?;out.sort();Ok(out)
 }
}
