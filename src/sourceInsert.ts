function escapeCell(value:string):string {
 if(value.length>4096||/[\r\n\u0000]/.test(value))throw new Error('Invalid table cell');
 return value.replace(/[\\|`*_<>\[\]]/g,c=>'\\'+c);
}
export type TableAlignment = 'default'|'left'|'center'|'right';
export function markdownTable(headers:string[],rows:string[][],alignments:TableAlignment[]=headers.map(()=> 'default')):string {
 if(!headers.length||headers.length>32||rows.length>511||rows.some(r=>r.length!==headers.length))throw new Error('Invalid table dimensions');
 if(alignments.length!==headers.length||alignments.some(a=>!['default','left','center','right'].includes(a)))throw new Error('Invalid table alignment');
 const markers={default:'---',left:':---',center:':---:',right:'---:'};
 const line=(r:string[])=>'| '+r.map(escapeCell).join(' | ')+' |';
 return [line(headers),line(alignments.map(a=>markers[a])), ...rows.map(line)].join('\n');
}
export function markdownImage(destination:string,alt:string):string {
 if(!/^(?:\.\.\/)+assets\/[a-f0-9]{64}\.(?:png|jpg|jpeg|gif)$/.test(destination))throw new Error('Expected imported asset path');
 if(!alt.trim()||alt.length>1024||/[\r\n\u0000]/.test(alt))throw new Error('Image description required');
 return '!['+alt.replace(/[\\\[\]]/g,c=>'\\'+c)+']('+destination+')';
}

// Append a standalone block without rewriting existing body bytes.
export function appendSourceBlock(body:string,block:string):string {
 const eol=body.includes('\r\n')?'\r\n':'\n';
 const separator=!body||/(?:\r?\n){2}$/.test(body)?'':/\r?\n$/.test(body)?eol:eol+eol;
 return body+separator+block.replace(/\r?\n/g,eol)+eol;
}
