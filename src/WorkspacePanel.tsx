import { useState, useEffect, useRef } from 'react';
import { PublicationPanel } from './PublicationPanel';
import { ImportPanel } from './ImportPanel';
import { GovernancePanel } from './GovernancePanel';
import { ConfigurationPanel } from './ConfigurationPanel';
import { OperationsPanel } from './OperationsPanel';
import { CollectionPanel } from './CollectionPanel';
import { invoke } from '@tauri-apps/api/core';
type Snapshot = { text: string; hash: number[] };
type Entry = { path: string; title: string; id: string | null; duplicate_id: boolean };
export function WorkspacePanel({ onRead, onSaved, onBusy, disabled, buffer, dirty }: { onRead: (source: string) => void; onSaved: (source: string) => void; onBusy?: (busy:boolean)=>void; disabled: boolean; buffer: string; dirty: boolean }) {
  const [diagnostics,setDiagnostics]=useState<{path:string;hash:string;items:{field:string;code:string;message:string}[]}|null>(null);
  const [source, setSource] = useState('');
  const [output, setOutput] = useState('');
  const [newName, setNewName] = useState('');
  const [name, setName] = useState('');
  const [entries, setEntries] = useState<Entry[]>([]);
  const [query, setQuery] = useState('');
  const [error, setError] = useState('');
  const [autosave,setAutosave]=useState(false);
  const [saveBlocked,setSaveBlocked]=useState(false);
  const [external,setExternal]=useState<{path:string;snapshot:Snapshot}|null>(null);
  const [merged,setMerged]=useState('');
  const running=useRef(false);
  const [busy, setBusy] = useState(false);
  const [active, setActive] = useState<{path:string;hash:number[]} | null>(null);
  const [reports,setReports]=useState<{record:string;path:string;status:string;replacement_hash:number[]|null}[]>([]);
  const [recovery,setRecovery]=useState<{path:string;original:string;record_hash:number[];current_hash:number[]|null;record:string}|null>(null);
  const [reason,setReason]=useState('');
  const [reviewer,setReviewer]=useState('');
  const [reviewMessage,setReviewMessage]=useState('');
  const [register,setRegister]=useState('');
  const [dashboard,setDashboard]=useState<{path:string;title:string;review_date:string|null;status:string}[]|null>(null);
  const [comparison,setComparison]=useState<{number:number;buffer:string;changes:{line:number;before:string|null;after:string|null}[]}|null>(null);
  const [summary,setSummary]=useState('');
  const [history,setHistory]=useState<{number:number;summary:string;source:string}[]>([]);
  const [newPath, setNewPath] = useState('');
  const [referenceId,setReferenceId]=useState('');
  const [moveId,setMoveId]=useState('');
  const [moves,setMoves]=useState<[string,{from:string;to:string;hash:number[]},string][]>([]);
  const [moveReport,setMoveReport]=useState('');
  const [renamePath,setRenamePath]=useState('');
  const [assetReference,setAssetReference]=useState('');
  useEffect(()=>{const detach=()=>{setActive(null);setHistory([]);setComparison(null);setAssetReference('');};window.addEventListener('policyloop-detach',detach);return()=>window.removeEventListener('policyloop-detach',detach);},[]);
  async function run(action: () => Promise<void>) {
    if(running.current)return;running.current=true;onBusy?.(true);setBusy(true); setError('');
    try { await action(); } catch (e) { setError(String(e)); } finally { running.current=false;setBusy(false);onBusy?.(false); }
  }
  const refresh = async () => setEntries(await invoke<Entry[]>('list_documents',{force:true}));
  useEffect(()=>{if(!name || busy || disabled)return;let cancelled=false;let running=false;const timer=window.setInterval(()=>{if(running)return;running=true;void invoke<Entry[]>('list_documents',{force:false}).then(rows=>{if(!cancelled)setEntries(rows);}).catch(e=>{if(!cancelled)setError(String(e));}).finally(()=>{running=false;});},5000);return()=>{cancelled=true;window.clearInterval(timer);};},[name,busy,disabled]);
  useEffect(()=>{setSaveBlocked(false);setExternal(null);},[active?.path,name]);
  async function saveWorking(){
    if(!active)return;
    try{
      const saved=await invoke<Snapshot>('save_document',{path:active.path,expected:active.hash,text:buffer});
      setActive({path:active.path,hash:saved.hash});onSaved(saved.text);setSaveBlocked(false);setExternal(null);await refresh();
    }catch(e){setSaveBlocked(true);throw e;}
  }
  useEffect(()=>{
    if(!autosave||saveBlocked||external||!active||!dirty||busy||disabled)return;
    const timer=window.setTimeout(()=>void run(saveWorking),2000);
    return()=>window.clearTimeout(timer);
  },[autosave,saveBlocked,external,active,dirty,busy,disabled,buffer]);
  return <section><h2>Workspace library (experimental)</h2>
    {!name ? <><label>Private directory <input value={source} onChange={e=>setSource(e.target.value)}/></label>
      <label>Publication directory <input value={output} onChange={e=>setOutput(e.target.value)}/></label>
      <button disabled={busy || disabled || !source || !output} onClick={()=>void run(async()=>{setName(await invoke('open_workspace',{source,output})); await refresh();})}>Open workspace</button><label>New workspace name <input value={newName} onChange={e=>setNewName(e.target.value)}/></label><button disabled={busy || disabled || !source || !output || !newName} onClick={()=>void run(async()=>{if(!window.confirm('Initialise the empty private directory?'))return;setName(await invoke('initialise_workspace',{source,output,name:newName}));await refresh();})}>Create workspace</button></> :
      <><h3>{name}</h3><button disabled={busy || disabled} onClick={()=>void run(refresh)}>Refresh</button>
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{if(dirty && !window.confirm('Close workspace with unsaved editor changes?')) return; await invoke('close_workspace');setName('');setMoves([]);setMoveId('');setMoveReport('');setDiagnostics(null);setEntries([]);setReports([]);setRegister('');setDashboard(null);setActive(null);setHistory([]);setComparison(null);})}>Close workspace</button>
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{setRegister(await invoke<string>('document_register'));})}>Generate private CSV register</button>
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{
        const now=new Date();
        const today=[now.getFullYear(),String(now.getMonth()+1).padStart(2,'0'),String(now.getDate()).padStart(2,'0')].join('-');
        setDashboard(await invoke('review_dashboard',{today}));
      })}>Refresh draft review dashboard</button>
      {dashboard!==null&&<section><h4>Working-document review dates</h4><p>These dates are draft metadata, not approved revision status.</p>
        <table><thead><tr><th scope="col">Document</th><th scope="col">Review date</th><th scope="col">Status</th></tr></thead>
        <tbody>{dashboard.map(row=><tr key={row.path}><td>{row.title}</td><td>{row.review_date??'Not recorded'}</td><td>{row.status.replaceAll('_',' ')}</td></tr>)}</tbody></table>
        {dashboard.length===0&&<p>No documents.</p>}</section>}
      {register&&<details><summary>Register preview (private)</summary><textarea readOnly value={register} rows={8}/><button onClick={()=>{const url=URL.createObjectURL(new Blob([register],{type:'text/csv;charset=utf-8'}));const a=document.createElement('a');a.href=url;a.download='policyloop-register.csv';a.click();window.setTimeout(()=>URL.revokeObjectURL(url),1000);}}>Download CSV</button></details>}
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{setRecovery(null);setReports(await invoke('inspect_recovery'));})}>Inspect recovery records</button>
      {reports.length>0&&<ul>{reports.map(r=><li key={r.record}>{r.path}: {r.status} <button disabled={busy || disabled} onClick={()=>void run(async()=>{const preview=await invoke<{path:string;original:string;record_hash:number[];current_hash:number[]|null}>('read_recovery',{record:r.record});setRecovery({...preview,record:r.record});})}>Preview saved original</button> {r.status==='ReplacementPresent'&&r.replacement_hash&&<button disabled={busy||disabled||dirty} onClick={()=>void run(async()=>{
        if(!window.confirm('Restore the original document from this recovery record? Current saved bytes will be retained in a new recovery record.'))return;
        const saved=await invoke<Snapshot>('restore_recovery',{record:r.record,expected:r.replacement_hash});
        if(active?.path===r.path){setActive({path:r.path,hash:saved.hash});onRead(saved.text);setHistory([]);setComparison(null);}
        setReports(await invoke('inspect_recovery'));await refresh();
      })}>Restore original</button>}</li>)}</ul>}
      {recovery&&<section aria-label="Recovery preview"><h3>Saved original — {recovery.path}</h3><pre>{recovery.original}</pre>
        <button disabled={busy || disabled || !recovery.current_hash} onClick={()=>void run(async()=>{
          if(!recovery.current_hash || !window.confirm('Restore this saved original? The current draft will be retained in recovery. Unsaved editor changes will be discarded.'))return;
          const saved=await invoke<Snapshot>('restore_previewed_recovery',{record:recovery.record,expectedRecord:recovery.record_hash,expected:recovery.current_hash});
          setActive({path:recovery.path,hash:saved.hash});onRead(saved.text);setHistory([]);setComparison(null);setRecovery(null);setReports(await invoke('inspect_recovery'));await refresh();
        })}>Restore saved original</button>
        {!recovery.current_hash&&<p>Current document unavailable. Automatic replacement is blocked.</p>}
      </section>}
      <CollectionPanel disabled={busy || disabled} onDraft={text=>{if(dirty && !window.confirm('Discard unsaved editor changes?'))return;setActive(null);setHistory([]);setComparison(null);onRead(text);}}/>
      <PublicationPanel key={name} disabled={busy||disabled||dirty} run={run}/>
      <ImportPanel key={name} disabled={busy||disabled} dirty={dirty} run={run} refresh={refresh}/>
      <GovernancePanel key={name+':'+(active?.path??'')} active={active} id={entries.find(e=>e.path===active?.path)?.id??null} dirty={dirty} disabled={busy||disabled} run={run}/>
      <ConfigurationPanel key={name+':'+(active?.path??'')} active={active} dirty={dirty} disabled={busy||disabled} run={run} refresh={refresh}/>
      <button disabled={busy||disabled||dirty||!active} onClick={()=>void run(async()=>{if(active)setDiagnostics({path:active.path,hash:active.hash.join(','),items:await invoke('metadata_diagnostics',{path:active.path})});})}>Validate saved metadata</button>
      {!dirty&&diagnostics&&active?.path===diagnostics.path&&active.hash.join(',')===diagnostics.hash&&<section aria-label="Saved metadata diagnostics">{diagnostics.items.length===0?<p role="status">No metadata issues detected.</p>:<ul>{diagnostics.items.map(d=><li key={d.field+':'+d.code}>{d.field}: {d.message}</li>)}</ul>}</section>}
      <p>{active ? 'Editing: '+active.path : 'No workspace document selected'}</p>
      <label><input type="checkbox" checked={autosave} onChange={e=>setAutosave(e.target.checked)}/> Autosave saved workspace drafts after two seconds of inactivity</label>
      {saveBlocked&&<p role="alert">Automatic saving paused after a failed save. Working text is retained. Inspect the saved file before retrying.</p>}
      <button disabled={busy||disabled||!active||!dirty} onClick={()=>void run(saveWorking)}>Save document</button>
      <button disabled={busy||disabled||!active} onClick={()=>void run(async()=>{if(!active)return;const snapshot=await invoke<Snapshot>('read_document',{path:active.path});if(snapshot.hash.join(',')!==active.hash.join(',')){setExternal({path:active.path,snapshot});setMerged(buffer);setSaveBlocked(true);}else{setExternal(null);setSaveBlocked(false);}})}>Inspect external edits</button>
      {external&&external.path===active?.path&&<section><h4>External saved version</h4><p>Working text has not been replaced. Export a draft copy before discarding changes.</p><label>Working version<textarea readOnly value={buffer} rows={10}/></label><label>Manually reconciled version<textarea value={merged} disabled={busy||disabled} onChange={e=>setMerged(e.target.value)} rows={10}/></label><button disabled={busy||disabled} onClick={()=>void run(async()=>{if(!window.confirm('Save reconciled text against the inspected external version?'))return;const saved=await invoke<Snapshot>('save_document',{path:external.path,expected:external.snapshot.hash,text:merged});setActive({path:external.path,hash:saved.hash});onRead(saved.text);setExternal(null);setSaveBlocked(false);await refresh();})}>Save reconciled version</button><textarea readOnly value={external.snapshot.text} rows={10}/><button disabled={busy||disabled} onClick={()=>void run(async()=>{if(!window.confirm('Discard working edits and reload the latest saved file?'))return;const snapshot=await invoke<Snapshot>('read_document',{path:external.path});setActive({path:external.path,hash:snapshot.hash});onRead(snapshot.text);setExternal(null);setSaveBlocked(false);})}>Reload latest saved version</button></section>}
      <label>Import raster asset <input type="file" accept=".png,.jpg,.jpeg,.gif" disabled={busy||disabled||!active} onChange={e=>{
        const file=e.target.files?.[0];e.target.value='';if(!file||!active)return;
        const path=active.path;setAssetReference('');
        void run(async()=>{
          if(file.size>16*1024*1024)throw new Error('Asset exceeds 16 MiB limit');
          const bytes=Array.from(new Uint8Array(await file.arrayBuffer()));
          const destination=await invoke<string>('import_document_asset',{path,bytes});
          setAssetReference('![Describe image]('+destination+')');
        });
      }}/></label>
      {assetReference&&<label>Imported Markdown reference (copy into source)<input readOnly value={assetReference}/></label>}
      <label>Rename or move document (existing directory) <input value={renamePath} onChange={e=>{setRenamePath(e.target.value);setMoveReport('');}}/></label>
      <button disabled={busy||disabled||dirty||!active||!renamePath.trim()} onClick={()=>void run(async()=>{if(active)setMoveReport(JSON.stringify(await invoke('move_preflight',{from:active.path,to:renamePath,expected:active.hash}),null,2));})}>Inspect move preflight</button>
      <button disabled={busy||disabled||dirty||!active||!renamePath.trim()} onClick={()=>void run(async()=>{if(active)setMoveReport(JSON.stringify(await invoke('linked_move_plan',{from:active.path,to:renamePath,expected:active.hash}),null,2));})}>Preview linked move rewrites (read only)</button>
      <button disabled={busy||disabled||dirty||!active||!renamePath.trim()} onClick={()=>void run(async()=>{
       if(!active)return;const args={from:active.path,to:renamePath,expected:active.hash};
       const [plan,digest]=await invoke<[{blockers:string[]},string]>('linked_move_preview',args);setMoveReport(JSON.stringify(plan,null,2));
       if(plan.blockers.length)return;
       if(!window.confirm('Reserve this linked migration? No working documents will change until execution.'))return;
       const id=crypto.randomUUID();setMoveId(id);await invoke('reserve_linked_move',{id,...args,previewDigest:digest});
      })}>Reserve linked migration</button>
      <button disabled={busy||disabled||dirty||!active||!moveId||!renamePath.trim()} onClick={()=>void run(async()=>{
       if(!window.confirm('Execute reserved migration? Interrupted changes require journal inspection.'))return;
       const saved=await invoke<Snapshot>('execute_linked_move',{id:moveId});setActive(null);onRead(saved.text);setRenamePath('');setHistory([]);setComparison(null);await refresh();
      })}>Execute reserved migration</button>
      <button disabled={busy||disabled||!moveId} onClick={()=>void run(async()=>setMoveReport(JSON.stringify(await invoke('inspect_linked_move',{id:moveId}),null,2)))}>Inspect linked migration journal</button>
      <button disabled={busy||disabled||!moveId} onClick={()=>void run(async()=>setMoveReport(JSON.stringify({progress:await invoke('migration_progress',{id:moveId}),states:await invoke('inspect_linked_move',{id:moveId})},null,2)))}>Inspect migration progress and current states</button>
      <button disabled={busy||disabled||dirty||!moveId} onClick={()=>void run(async()=>{if(!window.confirm('Acknowledge reconciled migration? Journals and documents will be retained.'))return;await invoke('acknowledge_migration',{id:moveId});setMoveReport(JSON.stringify(await invoke('migration_progress',{id:moveId}),null,2));})}>Acknowledge reconciled migration</button>
      <button disabled={busy||disabled} onClick={()=>void run(async()=>setMoveReport(JSON.stringify(await invoke('list_linked_migrations'),null,2)))}>List linked migration journals</button>
      <button disabled={busy||disabled||dirty||!moveId} onClick={()=>void run(async()=>{if(!window.confirm('Retry an untouched reserved migration?'))return;await invoke('resume_linked_move',{id:moveId});setActive(null);setHistory([]);setComparison(null);await refresh();setMoveReport(JSON.stringify(await invoke('inspect_linked_move',{id:moveId}),null,2));})}>Retry untouched migration</button>
      <button disabled={busy||disabled||dirty||!moveId} onClick={()=>void run(async()=>{if(!window.confirm('Restore captured original documents? The destination will be retained for manual reconciliation.'))return;await invoke('rollback_linked_move',{id:moveId});setActive(null);setHistory([]);setComparison(null);await refresh();setMoveReport(JSON.stringify(await invoke('inspect_linked_move',{id:moveId}),null,2));})}>Restore migration originals</button>
      <button disabled={busy||disabled||dirty||!active||!renamePath.trim()} onClick={()=>void run(async()=>{
        if(!active||!window.confirm('Rename the saved document? Existing destination files will not be overwritten.'))return;
        const preflight=await invoke<{blockers:string[]}>('move_preflight',{from:active.path,to:renamePath,expected:active.hash});if(preflight.blockers.length){setMoveReport(JSON.stringify(preflight,null,2));return;}
        const id=crypto.randomUUID();setMoveId(id);setMoveReport('');
        const saved=await invoke<Snapshot>('move_unlinked_document',{id,from:active.path,to:renamePath,expected:active.hash});
        setActive({path:renamePath,hash:saved.hash});setAssetReference('');setRenamePath('');setHistory([]);setComparison(null);setReports([]);setDashboard(null);setRegister('');await refresh();
      })}>Rename or move saved document</button>
      <label>Move transaction ID <input value={moveId} onChange={e=>{setMoveId(e.target.value);setMoveReport('');}}/></label>
      <button disabled={busy||disabled||!moveId} onClick={()=>void run(async()=>setMoveReport(JSON.stringify(await invoke('inspect_move',{id:moveId}),null,2)))}>Inspect move recovery</button>
      {moveReport&&<pre>{moveReport}</pre>}
      <button disabled={busy||disabled} onClick={()=>void run(async()=>setMoves(await invoke('list_move_records')))}>List move records</button>
      {moves.map(([id,record,status])=><div key={id}>{record.from} → {record.to}: {status}
      <button disabled={busy||disabled||dirty||status!=='SourceOnly'} onClick={()=>void run(async()=>{if(!window.confirm('Retry this move without overwriting the destination?'))return;const saved=await invoke<Snapshot>('retry_move',{id});if(active?.path===record.from){setActive({path:record.to,hash:saved.hash});onRead(saved.text);}setMoves(await invoke('list_move_records'));await refresh();})}>Retry move</button></div>)}
      <label>Revision summary <input value={summary} onChange={e=>setSummary(e.target.value)}/></label>
      <button disabled={busy||disabled||dirty||!active||!summary.trim()} onClick={()=>void run(async()=>{if(!active)return;await invoke('checkpoint_document',{path:active.path,expected:active.hash,summary});setSummary('');setHistory([]);setComparison(null);})}>Create private checkpoint</button>
      <button disabled={busy||disabled||!active||!entries.find(e=>e.path===active.path)?.id} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(id)setHistory(await invoke('list_revisions',{id}));})}>View revision history</button>
      <label>Local reviewer <input value={reviewer} onChange={e=>setReviewer(e.target.value)}/></label>
      <label>Return reason <input value={reason} onChange={e=>setReason(e.target.value)}/></label>
      {reviewMessage&&<p role="status">{reviewMessage}</p>}
      {history.map(r=><details key={r.number}><summary>Revision {r.number}: {r.summary}</summary><pre>{r.source}</pre><button disabled={busy||disabled} onClick={()=>void run(async()=>{const changes=await invoke<{line:number;before:string|null;after:string|null}[]>('compare_revision',{before:r.source,after:buffer});setComparison({number:r.number,buffer,changes});})}>Show changed lines</button>{comparison?.number===r.number&&comparison.buffer===buffer&&<div><p>{comparison.changes.length} changed line positions</p>{comparison.changes.map((change,index)=><div key={index}><strong>Line {change.line}</strong>{change.before!==null&&<pre style={{whiteSpace:'pre-wrap'}}>Removed: {change.before}</pre>}{change.after!==null&&<pre style={{whiteSpace:'pre-wrap'}}>Added: {change.after}</pre>}</div>)}</div>}<details><summary>Compare with working buffer (side by side)</summary><div style={{display:'grid',gridTemplateColumns:'1fr 1fr',gap:12}}><div>Checkpoint<pre style={{whiteSpace:'pre-wrap'}}>{r.source}</pre></div><div>Working buffer<pre style={{whiteSpace:'pre-wrap'}}>{buffer}</pre></div></div></details><button disabled={busy||disabled||!active||!reason.trim()} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(!id)return;await invoke('return_to_draft',{id,number:r.number,reason});setReviewMessage(id+' revision '+r.number+': returned for changes');})}>Return for changes</button><button disabled={busy||disabled||!reviewer.trim()||!active} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(!id)return;await invoke('request_review',{id,number:r.number,reviewer});setReviewMessage('Review requested for '+id+' revision '+r.number+'; not approved.');})}>Request review</button><button disabled={busy||disabled||!active} onClick={()=>void run(async()=>{const id=entries.find(e=>e.path===active?.path)?.id;if(!id)return;const request=await invoke<{reviewer:string}|null>('review_request',{id,number:r.number});const returned=await invoke<boolean>('returned',{id,number:r.number});setReviewMessage(id+' revision '+r.number+': '+(returned?'Returned for changes':request?'In review — '+request.reviewer:'No review request'));})}>Check review status</button><button disabled={busy||disabled||dirty||!active} onClick={()=>void run(async()=>{if(!active||!window.confirm('Restore this checkpoint to the working draft? Previous working bytes will be retained in recovery.'))return;const saved=await invoke<Snapshot>('restore_checkpoint',{path:active.path,expected:active.hash,number:r.number});setActive({path:active.path,hash:saved.hash});onRead(saved.text);await refresh();})}>Restore to working draft</button></details>)}
      <label>New document path <input value={newPath} onChange={e=>setNewPath(e.target.value)} placeholder="policy.md"/></label>
      <button disabled={busy || disabled || !newPath} onClick={()=>void run(async()=>{if(!window.confirm('Create a new workspace document from the current editor buffer?'))return;const saved=await invoke<Snapshot>('create_document',{path:newPath,text:buffer});setActive({path:newPath,hash:saved.hash});setHistory([]);setComparison(null);onSaved(saved.text);setNewPath('');await refresh();})}>Create from editor</button>
      <label>Find document by stable ID <input value={referenceId} onChange={e=>setReferenceId(e.target.value)}/></label>
      <button disabled={busy||disabled||!referenceId.trim()} onClick={()=>void run(async()=>{if(dirty&&!window.confirm('Discard unsaved working edits?'))return;const ref=await invoke<{path:string}>('resolve_document_reference',{id:referenceId});const snapshot=await invoke<Snapshot>('read_document',{path:ref.path});setActive({path:ref.path,hash:snapshot.hash});setHistory([]);setComparison(null);onRead(snapshot.text);})}>Open referenced document</button>
      <label>Search documents <input value={query} onChange={e=>setQuery(e.target.value)}/></label>
      <ul>{entries.filter(e=>(e.title+' '+e.path+' '+(e.id??'')).toLowerCase().includes(query.toLowerCase())).map(e=><li key={e.path}><button disabled={busy || disabled} onClick={()=>void run(async()=>{if(dirty && !window.confirm('Discard unsaved editor changes?'))return;const snapshot=await invoke<Snapshot>('read_document',{path:e.path});setActive({path:e.path,hash:snapshot.hash});setAssetReference('');setHistory([]);setComparison(null);onRead(snapshot.text);})}>{e.title} — {e.path}{e.duplicate_id ? ' (duplicate ID)' : ''}</button></li>)}</ul></>}
    <OperationsPanel key={name||'closed'} open={!!name} disabled={busy||disabled} run={run}/>
    {error && <p role="alert">{error}</p>}
  </section>;
}
