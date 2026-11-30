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
