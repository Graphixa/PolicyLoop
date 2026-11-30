import { useState, useEffect } from 'react';
import { CollectionPanel } from './CollectionPanel';
import { invoke, type Entry, type RecoveryPreview } from './ipc';
export function WorkspacePanel({ onRead, onSaved, disabled, buffer, dirty }: { onRead: (source: string) => void; onSaved: (source: string) => void; disabled: boolean; buffer: string; dirty: boolean }) {
  const [source, setSource] = useState('');
  const [output, setOutput] = useState('');
  const [newName, setNewName] = useState('');
  const [name, setName] = useState('');
  const [entries, setEntries] = useState<Entry[]>([]);
  const [query, setQuery] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [active, setActive] = useState<{path:string;hash:number[]} | null>(null);
  const [reports,setReports]=useState<{record:string;path:string;status:string}[]>([]);
  const [recovery,setRecovery]=useState<(RecoveryPreview & {record:string})|null>(null);
  const [reason,setReason]=useState('');
  const [reviewer,setReviewer]=useState('');
  const [reviewMessage,setReviewMessage]=useState('');
  const [register,setRegister]=useState('');
  const [comparison,setComparison]=useState<{number:number;buffer:string;changes:{line:number;before:string|null;after:string|null}[]}|null>(null);
  const [summary,setSummary]=useState('');
  const [history,setHistory]=useState<{number:number;summary:string;source:string}[]>([]);
  const [newPath, setNewPath] = useState('');
  useEffect(()=>{const detach=()=>{setActive(null);setHistory([]);setComparison(null);};window.addEventListener('policyloop-detach',detach);return()=>window.removeEventListener('policyloop-detach',detach);},[]);
  async function run(action: () => Promise<void>) {
    setBusy(true); setError('');
    try { await action(); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  }
  const refresh = async () => setEntries(await invoke('list_documents',{force:true}));
  useEffect(()=>{if(!name || busy || disabled)return;let cancelled=false;let running=false;const timer=window.setInterval(()=>{if(running)return;running=true;void invoke('list_documents',{force:false}).then(rows=>{if(!cancelled)setEntries(rows);}).catch(e=>{if(!cancelled)setError(String(e));}).finally(()=>{running=false;});},5000);return()=>{cancelled=true;window.clearInterval(timer);};},[name,busy,disabled]);
  return <section><h2>Workspace library (experimental)</h2>
    {!name ? <><label>Private directory <input value={source} onChange={e=>setSource(e.target.value)}/></label>
      <label>Publication directory <input value={output} onChange={e=>setOutput(e.target.value)}/></label>
      <button disabled={busy || disabled || !source || !output} onClick={()=>void run(async()=>{setName(await invoke('open_workspace',{source,output})); await refresh();})}>Open workspace</button><label>New workspace name <input value={newName} onChange={e=>setNewName(e.target.value)}/></label><button disabled={busy || disabled || !source || !output || !newName} onClick={()=>void run(async()=>{if(!window.confirm('Initialise the empty private directory?'))return;setName(await invoke('initialise_workspace',{source,output,name:newName}));await refresh();})}>Create workspace</button></> :
      <><h3>{name}</h3><button disabled={busy || disabled} onClick={()=>void run(refresh)}>Refresh</button>
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{if(dirty && !window.confirm('Close workspace with unsaved editor changes?')) return; await invoke('close_workspace');setName('');setEntries([]);setReports([]);setRecovery(null);setRegister('');setActive(null);setHistory([]);setComparison(null);})}>Close workspace</button>
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{setRegister(await invoke('document_register'));})}>Generate private CSV register</button>
      {register&&<details><summary>Register preview (private)</summary><textarea readOnly value={register} rows={8}/><button onClick={()=>{const url=URL.createObjectURL(new Blob([register],{type:'text/csv;charset=utf-8'}));const a=document.createElement('a');a.href=url;a.download='policyloop-register.csv';a.click();window.setTimeout(()=>URL.revokeObjectURL(url),1000);}}>Download CSV</button></details>}
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{setRecovery(null);setReports(await invoke('inspect_recovery'));})}>Inspect recovery records</button>
      {reports.length>0&&<ul>{reports.map(r=><li key={r.record}>{r.path}: {r.status} <button disabled={busy || disabled} onClick={()=>void run(async()=>{setRecovery({...await invoke('read_recovery',{record:r.record}),record:r.record});})}>Preview saved original</button></li>)}</ul>}
      {recovery&&<section aria-label="Recovery preview"><h3>Saved original � {recovery.path}</h3><pre>{recovery.original}</pre>
        <button disabled={busy || disabled || !recovery.current_hash} onClick={()=>void run(async()=>{
          if(!recovery.current_hash || !window.confirm('Restore this saved original? The current draft will be retained in recovery. Unsaved editor changes will be discarded.'))return;
          const saved=await invoke('restore_recovery',{record:recovery.record,expectedRecord:recovery.record_hash,expected:recovery.current_hash});
          setActive({path:recovery.path,hash:saved.hash});onRead(saved.text);setHistory([]);setComparison(null);setRecovery(null);setReports(await invoke('inspect_recovery'));await refresh();
        })}>Restore saved original</button>
        {!recovery.current_hash&&<p>Current document unavailable. Automatic replacement is blocked.</p>}
      </section>}
      <CollectionPanel disabled={busy || disabled} onDraft={text=>{if(dirty && !window.confirm('Discard unsaved editor changes?'))return;setActive(null);setHistory([]);setComparison(null);onRead(text);}}/>
      <p>{active ? 'Editing: '+active.path : 'No workspace document selected'}</p>
      <button disabled={busy || disabled || !active || !dirty} onClick={()=>void run(async()=>{if(!active)return;const saved=await invoke('save_document',{path:active.path,expected:active.hash,text:buffer});setActive({path:active.path,hash:saved.hash});onSaved(saved.text);await refresh();})}>Save document</button>
      <label>Revision summary <input value={summary} onChange={e=>setSummary(e.target.value)}/></label>
      <button disabled={busy||disabled||dirty||!active||!summary.trim()} onClick={()=>void run(async()=>{if(!active)return;await invoke('checkpoint_document',{path:active.path,expected:active.hash,summary});setSummary('');setHistory([]);setComparison(null);})}>Create private checkpoint</button>
      <button disabled={busy||disabled||!active||!entries.find(e=>e.path===active.path)?.id} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(id)setHistory(await invoke('list_revisions',{id}));})}>View revision history</button>
      <label>Local reviewer <input value={reviewer} onChange={e=>setReviewer(e.target.value)}/></label>
      <label>Return reason <input value={reason} onChange={e=>setReason(e.target.value)}/></label>
      {reviewMessage&&<p role="status">{reviewMessage}</p>}
      {history.map(r=><details key={r.number}><summary>Revision {r.number}: {r.summary}</summary><pre>{r.source}</pre><button disabled={busy||disabled} onClick={()=>void run(async()=>{const changes=await invoke('compare_revision',{before:r.source,after:buffer});setComparison({number:r.number,buffer,changes});})}>Show changed lines</button>{comparison?.number===r.number&&comparison.buffer===buffer&&<div><p>{comparison.changes.length} changed line positions</p>{comparison.changes.map(change=><div key={change.line}><strong>Line {change.line}</strong>{change.before!==null&&<pre style={{whiteSpace:'pre-wrap'}}>Removed: {change.before}</pre>}{change.after!==null&&<pre style={{whiteSpace:'pre-wrap'}}>Added: {change.after}</pre>}</div>)}</div>}<details><summary>Compare with working buffer (side by side)</summary><div style={{display:'grid',gridTemplateColumns:'1fr 1fr',gap:12}}><div>Checkpoint<pre style={{whiteSpace:'pre-wrap'}}>{r.source}</pre></div><div>Working buffer<pre style={{whiteSpace:'pre-wrap'}}>{buffer}</pre></div></div></details><button disabled={busy||disabled||!active||!reason.trim()} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(!id)return;await invoke('return_to_draft',{id,number:r.number,reason});setReviewMessage(id+' revision '+r.number+': returned for changes');})}>Return for changes</button><button disabled={busy||disabled||!reviewer.trim()||!active} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(!id)return;await invoke('request_review',{id,number:r.number,reviewer});setReviewMessage('Review requested for '+id+' revision '+r.number+'; not approved.');})}>Request review</button><button disabled={busy||disabled||!active} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(!id)return;const request=await invoke('review_request',{id,number:r.number});const returned=await invoke('returned',{id,number:r.number});setReviewMessage(id+' revision '+r.number+': '+(returned?'Returned for changes':request?'In review — '+request.reviewer:'No review request'));})}>Check review status</button><button disabled={busy||disabled||dirty||!active} onClick={()=>void run(async()=>{if(!active||!window.confirm('Restore this checkpoint to the working draft? Previous working bytes will be retained in recovery.'))return;const saved=await invoke('restore_checkpoint',{path:active.path,expected:active.hash,number:r.number});setActive({path:active.path,hash:saved.hash});onRead(saved.text);await refresh();})}>Restore to working draft</button></details>)}
      <label>New document path <input value={newPath} onChange={e=>setNewPath(e.target.value)} placeholder="policy.md"/></label>
      <button disabled={busy || disabled || !newPath} onClick={()=>void run(async()=>{if(!window.confirm('Create a new workspace document from the current editor buffer?'))return;const saved=await invoke('create_document',{path:newPath,text:buffer});setActive({path:newPath,hash:saved.hash});setHistory([]);setComparison(null);onSaved(saved.text);setNewPath('');await refresh();})}>Create from editor</button>
      <label>Search documents <input value={query} onChange={e=>setQuery(e.target.value)}/></label>
      <ul>{entries.filter(e=>(e.title+' '+e.path).toLowerCase().includes(query.toLowerCase())).map(e=><li key={e.path}><button disabled={busy || disabled} onClick={()=>void run(async()=>{if(dirty && !window.confirm('Discard unsaved editor changes?'))return;const snapshot=await invoke('read_document',{path:e.path});setActive({path:e.path,hash:snapshot.hash});setHistory([]);setComparison(null);onRead(snapshot.text);})}>{e.title} — {e.path}{e.duplicate_id ? ' (duplicate ID)' : ''}</button></li>)}</ul></>}
    {error && <p role="alert">{error}</p>}
  </section>;
}
