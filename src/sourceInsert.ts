function escapeCell(value:string):string {
 if(value.length>4096||/[\r\n\u0000]/.test(value))throw new Error('Invalid table cell');
 return value.replace(/[\\|`*_<>\[\]]/g,c=>'\\'+c);
}
export function markdownTable(headers:string[],rows:string[][]):string {
 if(!headers.length||headers.length>32||rows.length>511||rows.some(r=>r.length!==headers.length))throw new Error('Invalid table dimensions');
 const line=(r:string[])=>'| '+r.map(escapeCell).join(' | ')+' |';
 return [line(headers),line(headers.map(()=> '---')), ...rows.map(line)].join('\n');
}
export function markdownImage(destination:string,alt:string):string {
 if(!/^(?:\.\.\/)+assets\/[a-f0-9]{64}\.(?:png|jpg|jpeg|gif)$/.test(destination))throw new Error('Expected imported asset path');
 if(!alt.trim()||alt.length>1024||/[\r\n\u0000]/.test(alt))throw new Error('Image description required');
 return '!['+alt.replace(/[\\\[\]]/g,c=>'\\'+c)+']('+destination+')';
}
