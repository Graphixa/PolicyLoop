import {parseDocument,isMap,isScalar} from 'yaml';
import {splitSource} from './format';
export const protectedKeys=new Set(['id','approval','status','revision','approved_by','approved_at']);
function parse(source:string){
 const parts=splitSource(source);
 if(!parts.frontmatter)throw new Error('Missing frontmatter');
 const raw=parts.frontmatter.slice(parts.frontmatter.indexOf('\n')+1).replace(/^---(?:\r?\n|$)$/m,'');
 const doc=parseDocument(raw,{uniqueKeys:true});
 if(doc.errors.length||doc.warnings.length||!isMap(doc.contents)||!doc.contents.items.every(p=>isScalar(p.key)&&typeof p.key.value==='string'))throw new Error('Unsupported metadata mapping');
 return {parts,doc};
}
export function metadataFields(source:string):[string,string][]{
 const {doc}=parse(source);
 if(!isMap(doc.contents))throw new Error('Expected mapping');
 return doc.contents.items.flatMap(p=>isScalar(p.key)&&typeof p.key.value==='string'&&isScalar(p.value)&&typeof p.value.value==='string'&&!p.value.tag&&!p.value.anchor?[[p.key.value,p.value.value] as [string,string]]:[]);
}
export function updateMetadata(source:string,field:string,value:string):string{
 if(protectedKeys.has(field)||!/^[A-Za-z0-9_]{1,80}$/.test(field)||value.length>4096||/[\u0000-\u001f\u007f]/.test(value))throw new Error('Unsupported or protected metadata field');
 const {parts,doc}=parse(source);
 if(doc.has(field)&&!metadataFields(source).some(([key])=>key===field))throw new Error('Existing non-string or tagged metadata cannot be replaced');
 if(doc.get(field)===value)return source;
 // Replace an existing scalar at its parser-provided range, leaving all other YAML bytes intact.
 const existing=doc.get(field,true);
 if(isScalar(existing)&&existing.range){
  const [start,end]=existing.range;
  const rawStart=parts.frontmatter.indexOf('\n')+1;
  const replacement=JSON.stringify(value);
  const next=source.slice(0,rawStart+start)+replacement+source.slice(rawStart+end);
  const checked=parse(next);
  if(checked.parts.body!==parts.body||checked.doc.get(field)!==value)throw new Error('Metadata replacement verification failed');
  return next;
 }
 if(doc.has(field))throw new Error('Existing scalar has no safe replacement range');
 if(!isMap(doc.contents)||doc.contents.flow)throw new Error('Adding fields to flow mappings requires source mode');
 const eol=parts.frontmatter.startsWith('---\r\n')?'\r\n':'\n';
 const closing=parts.frontmatter.lastIndexOf('\n---')+1;
 const next=source.slice(0,closing)+JSON.stringify(field)+': '+JSON.stringify(value)+eol+source.slice(closing);
 const checked=parse(next);
 if(checked.parts.body!==parts.body||checked.doc.get(field)!==value)throw new Error('Metadata insertion verification failed');
 return next;
}
