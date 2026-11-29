import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
type Entry = { path: string; title: string };
export function WorkspacePanel({ onRead, disabled }: { onRead: (source: string) => void; disabled: boolean }) {
  const [source, setSource] = useState('');
  const [output, setOutput] = useState('');
  const [name, setName] = useState('');
  const [entries, setEntries] = useState<Entry[]>([]);
  const [query, setQuery] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  async function run(action: () => Promise<void>) {
    setBusy(true); setError('');
    try { await action(); } catch (e) { setError(String(e)); } finally { setBusy(false); }
  }
  const refresh = async () => setEntries(await invoke<Entry[]>('list_documents'));
  return <section><h2>Workspace library (experimental)</h2>
    {!name ? <><label>Private directory <input value={source} onChange={e=>setSource(e.target.value)}/></label>
      <label>Publication directory <input value={output} onChange={e=>setOutput(e.target.value)}/></label>
      <button disabled={busy || disabled || !source || !output} onClick={()=>void run(async()=>{setName(await invoke<string>('open_workspace',{source,output})); await refresh();})}>Open workspace</button></> :
      <><h3>{name}</h3><button disabled={busy || disabled} onClick={()=>void run(refresh)}>Refresh</button>
      <button disabled={busy || disabled} onClick={()=>void run(async()=>{await invoke('close_workspace');setName('');setEntries([]);})}>Close workspace</button>
      <label>Search documents <input value={query} onChange={e=>setQuery(e.target.value)}/></label>
      <ul>{entries.filter(e=>(e.title+' '+e.path).toLowerCase().includes(query.toLowerCase())).map(e=><li key={e.path}><button disabled={busy || disabled} onClick={()=>void run(async()=>{if(window.confirm('Replace the current editor buffer? Export unsaved changes first.')) onRead(await invoke<string>('read_document',{path:e.path}));})}>{e.title} — {e.path}</button></li>)}</ul></>}
    {error && <p role="alert">{error}</p>}
  </section>;
}
