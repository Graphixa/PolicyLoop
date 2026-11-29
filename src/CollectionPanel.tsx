import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { stringify } from 'yaml';
type Schema = {schema_version:number;name:string;required_metadata:string[];review_interval_months:number};
type Entry = {id:string;schema:Schema};
export function CollectionPanel({disabled,onDraft}:{disabled:boolean;onDraft:(text:string)=>void}) {
 const [entries,setEntries]=useState<Entry[]>([]);
 const [id,setId]=useState(''); const [name,setName]=useState('');
 const [fields,setFields]=useState('owner, review_date, template');
 const [months,setMonths]=useState(12);
 const [selected,setSelected]=useState('');
 const [values,setValues]=useState<Record<string,string>>({});
 const [error,setError]=useState(''); const [busy,setBusy]=useState(false);
 const refresh=async()=>setEntries(await invoke<Entry[]>('list_collections'));
 useEffect(()=>{void refresh().catch(e=>setError(String(e)));},[]);
 const schema=entries.find(e=>e.id===selected)?.schema;
 const keys=Array.from(new Set(['id','title',...(schema?.required_metadata??[])])).filter(k=>k!=='collection');
 return <fieldset disabled={disabled||busy}><legend>Collections</legend>
 <label>Identifier <input value={id} onChange={e=>setId(e.target.value)}/></label>
 <label>Name <input value={name} onChange={e=>setName(e.target.value)}/></label>
 <label>Required fields (comma separated) <input value={fields} onChange={e=>setFields(e.target.value)}/></label>
 <label>Review interval (months) <input type="number" min={1} max={120} value={months} onChange={e=>setMonths(Number(e.target.value))}/></label>
 <button disabled={!id||!name} onClick={async()=>{setBusy(true);setError('');try{await invoke('create_collection',{id,schema:{schema_version:1,name,required_metadata:fields.split(',').map(s=>s.trim()).filter(Boolean),review_interval_months:months}});await refresh();setSelected(id);setValues({});}catch(e){setError(String(e));}finally{setBusy(false);}}}>Create collection</button>
 <label>New draft collection <select value={selected} onChange={e=>{setSelected(e.target.value);setValues({});}}><option value="">Select collection</option>{entries.map(e=><option key={e.id} value={e.id}>{e.schema.name}</option>)}</select></label>
 {schema&&<>{keys.map(key=><label key={key}>{key} <input value={values[key]??''} onChange={e=>setValues(v=>({...v,[key]:e.target.value}))}/></label>)}
 <button disabled={keys.some(k=>!values[k]?.trim())} onClick={()=>onDraft('---\n'+stringify({...Object.fromEntries(keys.map(k=>[k,values[k]])),collection:selected})+'---\n## Purpose\n\n## Scope\n')}>Prepare draft</button></>}
 {error&&<p role="alert">{error}</p>}</fieldset>;
}
