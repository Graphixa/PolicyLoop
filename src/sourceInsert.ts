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

export function markdownComponent(path:string):string {
 if(path.length>1024||!/^components\/[A-Za-z0-9/_\-.]+\.md$/.test(path)||path.split('/').some(p=>!p||p==='.'||p==='..'))
  throw new Error('Expected a workspace-relative component Markdown path');
 return '{{include:'+path+'}}';
}

// Replace only a uniquely identified standalone directive. Never rewrite other source.
export function replaceComponentReference(body:string,previous:string,next:string):string {
 const before=markdownComponent(previous),after=markdownComponent(next);
 const lines=body.split(/(\r\n|\n)/);
 let found=-1;
 let fence:{marker:string;length:number}|undefined;
 for(let i=0;i<lines.length;i+=2){
  const line=lines[i];
  const marker=/^ {0,3}(`{3,}|~{3,})(.*)$/.exec(line);
  if(marker){
   if(!fence)fence={marker:marker[1][0],length:marker[1].length};
   else if(marker[1][0]===fence.marker&&marker[1].length>=fence.length&&!marker[2].trim())fence=undefined;
   continue;
  }
  if(!fence&&line===before){if(found!==-1)throw new Error('Multiple matching references; edit the intended occurrence in source mode');found=i;}
 }
 if(found===-1)throw new Error('Standalone reference not found');
 lines[found]=after;
 return lines.join('');
}
