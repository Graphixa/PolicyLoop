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

export type AlertKind='NOTE'|'TIP'|'IMPORTANT'|'WARNING'|'CAUTION';
/** Canonical GitHub-style alert for source mode; keeps visual entry gated. */
export function markdownAlert(kind:AlertKind,paragraphs:string[]):string{
 if(!['NOTE','TIP','IMPORTANT','WARNING','CAUTION'].includes(kind))throw new Error('Unsupported alert kind');
 if(!paragraphs.length||paragraphs.length>32)throw new Error('Invalid alert paragraph count');
 const lines=[`> [!${kind}]`];
 for(const [i,paragraph] of paragraphs.entries()){
  if(!paragraph.trim()||paragraph.length>4096||/[\r\n\u0000]/.test(paragraph))throw new Error('Invalid alert paragraph');
  if(i>0)lines.push('>');
  lines.push('> '+paragraph);
 }
 return lines.join('\n');
}

/** List standalone include paths in working source (outside fences), for replace pickers. */
export function listWorkingComponentReferences(body:string):string[]{
 const found=new Set<string>();
 const lines=body.split(/\r?\n/);
 let fence:{marker:string;length:number}|undefined;
 for(const line of lines){
  const marker=/^ {0,3}(`{3,}|~{3,})(.*)$/.exec(line);
  if(marker){
   if(!fence)fence={marker:marker[1][0],length:marker[1].length};
   else if(marker[1][0]===fence.marker&&marker[1].length>=fence.length&&!marker[2].trim())fence=undefined;
   continue;
  }
  if(fence)continue;
  const match=/^\{\{include:(components\/[A-Za-z0-9/_\-.]+\.md)\}\}$/.exec(line);
  if(match){markdownComponent(match[1]);found.add(match[1]);}
 }
 return [...found].sort();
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

export type ImageAttributes={width?:number;alignment?:'left'|'centre'|'right';caption?:string};
export function markdownAttributedImage(destination:string,alt:string,attrs:ImageAttributes={}):string{
 const image=markdownImage(destination,alt),parts:string[]=[];
 if(attrs.width!==undefined){if(!Number.isInteger(attrs.width)||attrs.width<1||attrs.width>100)throw new Error('Image width must be 1–100%');parts.push('width='+attrs.width+'%');}
 if(attrs.alignment!==undefined){if(!['left','centre','right'].includes(attrs.alignment))throw new Error('Invalid image alignment');parts.push('align='+attrs.alignment);}
 if(attrs.caption!==undefined){if(!attrs.caption.trim()||new TextEncoder().encode(attrs.caption).length>1024||/[\u0000-\u001f\u007f-\u009f]/.test(attrs.caption))throw new Error('Invalid image caption');parts.push('caption='+encodeURIComponent(attrs.caption).replace(/[!'()*~]/g,c=>'%'+c.charCodeAt(0).toString(16).toUpperCase()));}
 return image+(parts.length?'{'+parts.join(' ')+'}':'');
}
export function readPlainTable(block:string):{cells:string[][];alignments:TableAlignment[]}{
 const lines=block.split(/\r?\n/);
 if(lines.length<2||lines.length>513)throw new Error('Invalid table size');
 const parse=(line:string)=>{if(!line.startsWith('| ')||!line.endsWith(' |'))throw new Error('Expected canonical table rows');return line.slice(2,-2).split(/(?<!\\) \| /).map(cell=>cell.replace(/\\([\\|`*_<>\[\]])/g,'$1'));};
 const headers=parse(lines[0]),markers=parse(lines[1]);
 const mapping:Record<string,TableAlignment>={'---':'default',':---':'left',':---:':'center','---:':'right'};
 const alignments=markers.map(m=>{if(!mapping[m])throw new Error('Unsupported table alignment');return mapping[m];});
 const cells=[headers,...lines.slice(2).map(parse)];
 if(markdownTable(headers,cells.slice(1),alignments)!==lines.join('\n'))throw new Error('Table is not losslessly editable in the plain-cell builder');
 return {cells,alignments};
}
export function replaceUniqueSourceBlock(body:string,before:string,after:string):string{
 if(!before||!after)throw new Error('Source block required');
 const eol=body.includes('\r\n')?'\r\n':'\n';
 const needle=before.replace(/\r?\n/g,eol),replacement=after.replace(/\r?\n/g,eol);
 const lines=body.split(/\r?\n/);let offset=0,found=-1;let fence:string|undefined;
 for(const line of lines){
  const marker=/^ {0,3}(`{3,}|~{3,})(.*)$/.exec(line);
  if(marker){if(!fence)fence=marker[1];else if(marker[1][0]===fence[0]&&marker[1].length>=fence.length&&!marker[2].trim())fence=undefined;}
  else if(!fence&&body.startsWith(needle,offset)&&(offset===0||body.slice(0,offset).endsWith(eol+eol))&&(offset+needle.length===body.length||body.slice(offset+needle.length)===eol||body.slice(offset+needle.length).startsWith(eol+eol))){if(found>=0)throw new Error('Multiple matching blocks');found=offset;}
  offset+=line.length+eol.length;
 }
 if(found<0)throw new Error('Unique standalone block not found');
 return body.slice(0,found)+replacement+body.slice(found+needle.length);
}
