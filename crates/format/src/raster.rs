//! Raster signature checks, not full decoding.
pub fn mime(bytes:&[u8])->Result<&'static str,String>{
 if bytes.len()>4*1024*1024{return Err("Image size limit".into());}
 if bytes.starts_with(b"\x89PNG\r\n\x1a\n"){Ok("image/png")}
 else if bytes.starts_with(b"\xff\xd8\xff"){Ok("image/jpeg")}
 else if bytes.starts_with(b"GIF87a")||bytes.starts_with(b"GIF89a"){Ok("image/gif")}
 else{Err("Unsupported image signature".into())}
}
pub fn base64(bytes:&[u8])->String{
 const ALPHABET:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
 let mut out=String::new();
 for chunk in bytes.chunks(3){
  let a=chunk[0] as usize;let b=*chunk.get(1).unwrap_or(&0) as usize;let c=*chunk.get(2).unwrap_or(&0) as usize;
  out.push(ALPHABET[a>>2] as char);out.push(ALPHABET[((a&3)<<4)|(b>>4)] as char);
  out.push(if chunk.len()>1{ALPHABET[((b&15)<<2)|(c>>6)] as char}else{'='});
  out.push(if chunk.len()>2{ALPHABET[c&63] as char}else{'='});
 }
 out
}
#[cfg(test)]mod tests{use super::*;#[test]fn encoding(){assert_eq!(base64(b"f"),"Zg==");assert_eq!(base64(b"fo"),"Zm8=");assert_eq!(base64(b"foo"),"Zm9v");}}

/// Preliminary header-level resource validation for PNG and GIF.
/// JPEG dimensions are read from a bounded start-of-frame segment.
pub fn dimensions(bytes:&[u8])->Result<(u32,u32),String>{
 let (w,h)=match mime(bytes)?{
  "image/png" if bytes.len()>=24&&&bytes[12..16]==b"IHDR"=>(u32::from_be_bytes(bytes[16..20].try_into().unwrap()),u32::from_be_bytes(bytes[20..24].try_into().unwrap())),
  "image/gif" if bytes.len()>=10=>(u16::from_le_bytes(bytes[6..8].try_into().unwrap()) as u32,u16::from_le_bytes(bytes[8..10].try_into().unwrap()) as u32),
  "image/jpeg"=>jpeg_dimensions(bytes)?,
  _=>return Err("Unsupported or incomplete image header".into())
 };
 if w==0||h==0||w>8192||h>8192||u64::from(w)*u64::from(h)>32_000_000{return Err("Image dimension limit".into());}
 Ok((w,h))
}
#[cfg(test)]
mod dimension_tests{
 use super::*;
 #[test]fn bounds_gif_dimensions(){
  assert_eq!(dimensions(b"GIF89a\x10\x00\x20\x00").unwrap(),(16,32));
  assert!(dimensions(b"GIF89a\xff\xff\xff\xff").is_err());
  assert!(dimensions(b"GIF89a\x00\x00\x01\x00").is_err());
 }
}

fn jpeg_dimensions(bytes:&[u8])->Result<(u32,u32),String>{
 let mut i=2;
 while i<bytes.len(){
  if bytes[i]!=0xff{return Err("Invalid JPEG marker".into());}
  while i<bytes.len()&&bytes[i]==0xff{i+=1;}
  let marker=*bytes.get(i).ok_or("Truncated JPEG marker")?;i+=1;
  if marker==0xda||marker==0xd9{break;}
  if marker==0x01||(0xd0..=0xd7).contains(&marker){continue;}
  let header=bytes.get(i..i+2).ok_or("Truncated JPEG segment")?;
  let len=u16::from_be_bytes([header[0],header[1]]) as usize;
  if len<2||i+len>bytes.len(){return Err("Invalid JPEG segment length".into());}
  if matches!(marker,0xc0|0xc1|0xc2|0xc3|0xc5|0xc6|0xc7|0xc9|0xca|0xcb|0xcd|0xce|0xcf){
   if len<8{return Err("Truncated JPEG frame".into());}
   let h=u16::from_be_bytes([bytes[i+3],bytes[i+4]]) as u32;
   let w=u16::from_be_bytes([bytes[i+5],bytes[i+6]]) as u32;
   return Ok((w,h));
  }
  i+=len;
 }
 Err("Missing JPEG frame".into())
}
#[cfg(test)]mod jpeg_tests{
 use super::*;
 #[test]fn bounded_frame(){
  let bytes=[0xff,0xd8,0xff,0xc0,0,11,8,0,32,0,16,1,1,0x11,0];
  assert_eq!(dimensions(&bytes).unwrap(),(16,32));
  assert!(dimensions(&bytes[..8]).is_err());
 }
}

 /// Bound aggregate encoded bytes and header-declared pixels across distinct assets.
 pub fn validate_asset_set(assets:&std::collections::BTreeMap<String,Vec<u8>>)->Result<(),String>{
  if assets.len()>128{return Err("Image count limit".into());}
  let mut encoded=0usize;let mut pixels=0u64;
  for bytes in assets.values(){
   let (w,h)=dimensions(bytes)?;
   encoded+=bytes.len();pixels+=u64::from(w)*u64::from(h);
   if encoded>16*1024*1024||pixels>64_000_000{return Err("Aggregate image resource limit".into());}
  }
  Ok(())
 }
 #[cfg(test)]mod aggregate_tests{
  use super::*;
  #[test]fn rejects_excessive_aggregate_pixels(){
   let image=b"GIF89a\x00\x10\x00\x10".to_vec();
   let assets=(0..4).map(|i|(i.to_string(),image.clone())).collect();
   assert!(validate_asset_set(&assets).is_err());
  }
 }

 /// Validate encoded container boundaries without claiming pixel decoding.
 pub fn validate_container(bytes:&[u8])->Result<(u32,u32),String>{
  let size=dimensions(bytes)?;
  match mime(bytes)?{
   "image/png"=>{
    let mut p=8;let mut count=0;let mut data=false;let mut ended=false;
    while p<bytes.len(){
     count+=1;if count>4096||p+12>bytes.len(){return Err("Invalid PNG chunk".into());}
     let n=u32::from_be_bytes(bytes[p..p+4].try_into().unwrap()) as usize;
     let end=p.checked_add(12).and_then(|x|x.checked_add(n)).ok_or("PNG chunk overflow")?;
     if end>bytes.len(){return Err("Truncated PNG chunk".into());}
     let kind=&bytes[p+4..p+8];
     let mut crc=0xffffffffu32;
     for &b in &bytes[p+4..end-4]{crc^=u32::from(b);for _ in 0..8{crc=(crc>>1)^if crc&1!=0{0xedb88320}else{0};}}
     if !crc!=u32::from_be_bytes(bytes[end-4..end].try_into().unwrap()){return Err("PNG CRC mismatch".into());}
     if count==1&&(kind!=b"IHDR"||n!=13){return Err("Invalid PNG header".into());}
     if kind==b"IDAT"{data=true;}
     if kind==b"IEND"{if n!=0||end!=bytes.len()||!data{return Err("Invalid PNG ending".into());}ended=true;break;}
     p=end;
    }
    if !ended{return Err("Missing PNG ending".into());}
   },
   "image/jpeg"=>{if !bytes.ends_with(b"\xff\xd9")||!bytes.windows(2).any(|w|w==b"\xff\xda"){return Err("Incomplete JPEG scan".into());}},
   "image/gif"=>validate_gif_frames(bytes)?,
   _=>return Err("Unsupported raster".into())
  }Ok(size)
 }
 /// Count GIF frames without decoding pixels; reject animated budgets that explode memory.
 fn validate_gif_frames(bytes:&[u8])->Result<(),String>{
  if bytes.len()<14||bytes.last()!=Some(&0x3b){return Err("Incomplete GIF container".into());}
  let packed=bytes[10];
  let mut i=13;
  if packed&0x80!=0{let gct=3*(1usize<<(1+(packed&7)));if i+gct>bytes.len(){return Err("Truncated GIF colour table".into());}i+=gct;}
  let (w,h)=dimensions(bytes)?;
  let mut frames=0u32;
  while i<bytes.len(){
   match bytes[i]{
    0x3b=>{i+=1;break;}
    0x21=>{
     i+=2;if i>bytes.len(){return Err("Truncated GIF extension".into());}
     loop{let n=*bytes.get(i).ok_or("Truncated GIF sub-block")? as usize;i+=1;if n==0{break;}i=i.checked_add(n).ok_or("GIF overflow")?;if i>bytes.len(){return Err("Truncated GIF sub-block".into());}}
    }
    0x2c=>{
     frames+=1;if frames>64||u64::from(frames)*u64::from(w)*u64::from(h)>64_000_000{return Err("GIF frame resource limit".into());}
     if i+10>bytes.len(){return Err("Truncated GIF image descriptor".into());}
     let local=bytes[i+9];i+=10;
     if local&0x80!=0{let lct=3*(1usize<<(1+(local&7)));i=i.checked_add(lct).ok_or("GIF overflow")?;if i>bytes.len(){return Err("Truncated GIF colour table".into());}}
     i+=1; // LZW minimum code size
     loop{let n=*bytes.get(i).ok_or("Truncated GIF image data")? as usize;i+=1;if n==0{break;}i=i.checked_add(n).ok_or("GIF overflow")?;if i>bytes.len(){return Err("Truncated GIF image data".into());}}
    }
    _=>return Err("Invalid GIF block".into()),
   }
  }
  if frames==0||i!=bytes.len(){return Err("Incomplete GIF container".into());}
  Ok(())
 }
 #[cfg(test)]mod container_tests{
  use super::*;
  #[test]fn rejects_header_only_images(){assert!(validate_container(b"GIF89a\x10\x00\x20\x00").is_err());assert!(validate_container(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x01\x00\x00\x00\x01").is_err());}
  #[test]fn rejects_excessive_gif_frames(){
   // Logical 256x256 screen with 65 empty-looking image descriptors → frame budget.
   let mut bytes=b"GIF89a\x00\x01\x00\x01\x00\x00\x00".to_vec();
   for _ in 0..65{
    bytes.extend_from_slice(&[0x2c,0,0,0,0,1,0,1,0,0,2,0]); // descriptor + min code + empty data
   }
   bytes.push(0x3b);
   assert!(validate_container(&bytes).is_err());
  }
 }
