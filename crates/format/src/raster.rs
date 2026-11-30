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
/// JPEG remains unsupported by this dimension inspection operation.
pub fn dimensions(bytes:&[u8])->Result<(u32,u32),String>{
 let (w,h)=match mime(bytes)?{
  "image/png" if bytes.len()>=24&&&bytes[12..16]==b"IHDR"=>(u32::from_be_bytes(bytes[16..20].try_into().unwrap()),u32::from_be_bytes(bytes[20..24].try_into().unwrap())),
  "image/gif" if bytes.len()>=10=>(u16::from_le_bytes(bytes[6..8].try_into().unwrap()) as u32,u16::from_le_bytes(bytes[8..10].try_into().unwrap()) as u32),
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
