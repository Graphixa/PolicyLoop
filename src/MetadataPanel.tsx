import {useState} from 'react';
import {parseDocument,isMap,isScalar} from 'yaml';
import {splitSource} from './format';
const protectedKeys=new Set(['id','approval','status','revision','approved_by','approved_at']);
export function MetadataPanel({source,disabled,onChange}:{source:string;disabled:boolean;onChange:(s:string)=>void}){
 const [error,setError]=useState('');
 const [field,setField]=useState('owner');
 const [value,setValue]=useState('');
 const [editingSource,setEditingSource]=useState<string|null>(null);
 let fields:[string,string][]=[];
 let supported=false;
 try{
  const parts=splitSource(source);
  if(parts.frontmatter){
   const raw=parts.frontmatter.replace(/^---\r?\n/,'').replace(/^---(?:\r?\n|$)/m,'');
   const doc=parseDocument(raw,{uniqueKeys:true});
   if(!doc.errors.length&&isMap(doc.contents)&&doc.contents.items.every(p=>isScalar(p.key)&&typeof p.key.value==='string'&&isScalar(p.value)&&typeof p.value.value==='string')){
    fields=doc.contents.items.map(p=>[String((p.key as {value:unknown}).value),String((p.value as {value:unknown}).value)]);
    supported=true;
   }
  }
 }catch{/* Source editor remains available. */}
 function apply(){
  try{
   if(editingSource!==source)throw new Error('The source changed since this metadata edit began. Select the field again.');
   if(!supported||protectedKeys.has(field)||!/^[A-Za-z0-9_]{1,80}$/.test(field)||value.length>4096||/[\u0000-\u001f\u007f]/.test(value))throw new Error('Unsupported or protected metadata field');
   const parts=splitSource(source);
   const raw=parts.frontmatter.replace(/^---\r?\n/,'').replace(/^---(?:\r?\n|$)/m,'');
   const doc=parseDocument(raw,{uniqueKeys:true});doc.set(field,value);
   const next='---\n'+doc.toString()+'---\n'+parts.body;
   if(splitSource(next).body!==parts.body)throw new Error('Body preservation check failed');
   if(!window.confirm('Apply metadata to the working editor? YAML formatting may be normalised. Save separately.'))return;
   onChange(next);setEditingSource(null);setValue('');setError('');
  }catch(e){setError(String(e));}
 }
 return <details><summary>Edit document metadata</summary>
 {!supported?<p>Structured editing is unavailable for this frontmatter. Use source mode to preserve unsupported YAML.</p>:<fieldset disabled={disabled}><legend>String metadata fields</legend>
 <table><thead><tr><th scope="col">Field</th><th scope="col">Value</th></tr></thead><tbody>{fields.map(([k,v])=><tr key={k}><td>{k}</td><td>{v} {!protectedKeys.has(k)&&<button onClick={()=>{setField(k);setValue(v);setEditingSource(source);setError('');}}>Edit</button>}</td></tr>)}</tbody></table>
 <label>Field <input value={field} onChange={e=>{setField(e.target.value);setValue('');setEditingSource(source);}}/></label>
 <label>Value <input value={value} onChange={e=>{if(editingSource===null)setEditingSource(source);setValue(e.target.value);}}/></label>
 {editingSource!==null&&editingSource!==source&&<p role="status">Source changed. Select a field again before applying.</p>}
 <button disabled={protectedKeys.has(field)||editingSource!==source} onClick={apply}>Apply to working editor</button>
 </fieldset>}
 {error&&<p role="alert">{error}</p>}
 </details>;
}
