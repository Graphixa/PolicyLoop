import {useState} from 'react';
import {metadataFields,updateMetadata,protectedKeys} from './metadata';
export function MetadataPanel({source,disabled,onChange}:{source:string;disabled:boolean;onChange:(s:string)=>void}){
 const [error,setError]=useState('');
 const [field,setField]=useState('owner');
 const [value,setValue]=useState('');
 const [editingSource,setEditingSource]=useState<string|null>(null);
 let fields:[string,string][]=[];
 let supported=false;
 try{
  fields=metadataFields(source);supported=true;
 }catch{/* Source editor remains available. */}
 function apply(){
  try{
   if(editingSource!==source)throw new Error('The source changed since this metadata edit began. Select the field again.');
   if(!supported)throw new Error('Unsupported metadata');
   const next=updateMetadata(source,field,value);
   if(!window.confirm('Apply metadata to the working editor? YAML formatting may be normalised. Save separately.'))return;
   onChange(next);setEditingSource(null);setValue('');setError('');
  }catch(e){setError(String(e));}
 }
 return <section className="panel-metadata">
 <h2>Document metadata</h2>
 <p className="helper-text">Unknown fields are preserved. Apply updates the working editor only; save separately. YAML formatting may be normalised.</p>
 {!supported?<p>Structured editing is unavailable for this frontmatter. Use source mode to preserve unsupported YAML.</p>:<fieldset disabled={disabled}><legend>String metadata fields</legend>
 <table><thead><tr><th scope="col">Field</th><th scope="col">Value</th></tr></thead><tbody>{fields.map(([k,v])=><tr key={k}><td>{k}</td><td>{v} {!protectedKeys.has(k)&&<button aria-label={'Edit '+k} onClick={()=>{setField(k);setValue(v);setEditingSource(source);setError('');}}>Edit</button>}</td></tr>)}</tbody></table>
 <label>Field <input maxLength={80} value={field} onChange={e=>{setField(e.target.value);setValue('');setEditingSource(source);}}/></label>
 <label>Value <input maxLength={4096} value={value} onChange={e=>{if(editingSource===null)setEditingSource(source);setValue(e.target.value);}}/></label>
 {editingSource!==null&&editingSource!==source&&<p role="status">Source changed. Select a field again before applying.</p>}
 <button disabled={protectedKeys.has(field)||editingSource!==source} onClick={apply}>Apply to working editor</button>
 </fieldset>}
 {error&&<p role="alert">{error}</p>}
 </section>;
}
