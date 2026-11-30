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
