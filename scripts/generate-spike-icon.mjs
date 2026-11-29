import { mkdirSync, writeFileSync } from 'node:fs';
// Deterministic 32x32 opaque BGRA bitmap inside an ICO container.
const n = 32, pixels = n*n*4, mask = n*4;
const ico = Buffer.alloc(22+40+pixels+mask);
ico.writeUInt16LE(1,2); ico.writeUInt16LE(1,4);
ico[6]=n; ico[7]=n; ico.writeUInt16LE(1,10); ico.writeUInt16LE(32,12);
ico.writeUInt32LE(40+pixels+mask,14); ico.writeUInt32LE(22,18);
ico.writeUInt32LE(40,22); ico.writeInt32LE(n,26); ico.writeInt32LE(n*2,30);
ico.writeUInt16LE(1,34); ico.writeUInt16LE(32,36); ico.writeUInt32LE(pixels,42);
for(let y=0;y<n;y++) for(let x=0;x<n;x++){
  const p=62+(y*n+x)*4;
  const white=x>=8&&x<=23&&y>=6&&y<=25&&(x<=11||y<=9||y>=16&&y<=19||x>=20&&y>=19);
  ico[p]=white?255:89; ico[p+1]=white?255:91; ico[p+2]=white?255:36; ico[p+3]=255;
}
mkdirSync('src-tauri/icons',{recursive:true}); writeFileSync('src-tauri/icons/icon.ico',ico);
