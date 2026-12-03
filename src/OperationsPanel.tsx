import {useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function OperationsPanel({open,disabled,run}:{open:boolean;disabled:boolean;run:(action:()=>Promise<void>)=>Promise<void>}){
 const [yaml,setYaml]=useState('schema_version: 1\nid: review\ntrigger: manual\nactions: [validate]\nmax_retries: 0\n');
 const [id,setId]=useState('review');
 const [key,setKey]=useState('');
 const [trigger,setTrigger]=useState('manual');
 const [result,setResult]=useState('');
 const [backup,setBackup]=useState('');
 const [destination,setDestination]=useState('');
 const [staff,setStaff]=useState('');
 const today=()=>{const d=new Date();return [d.getFullYear(),String(d.getMonth()+1).padStart(2,'0'),String(d.getDate()).padStart(2,'0')].join('-');};
 return <section className="panel-operations">
 <h2>Backup and local operations</h2>
 {open&&<fieldset disabled={disabled}><legend>Automation</legend>
 <label>Automation YAML <textarea rows={7} value={yaml} onChange={e=>setYaml(e.target.value)}/></label>
 <button onClick={()=>void run(async()=>{await invoke('create_automation',{yaml});setResult('Automation created.');})}>Create automation</button>
 <label>Automation ID <input value={id} onChange={e=>setId(e.target.value)}/></label>
 <label>Trigger <select value={trigger} onChange={e=>setTrigger(e.target.value)}><option value="manual">Manual</option><option value="review_due">Review due</option></select></label>
 <label>Run key <input value={key} onChange={e=>setKey(e.target.value)}/></label>
 <button onClick={()=>void run(async()=>setResult(JSON.stringify(await invoke('automation_plan',{id,trigger}),null,2)))}>Dry run</button>
 <button disabled={!key.trim()} onClick={()=>void run(async()=>{if(!window.confirm('Execute this local automation?'))return;setResult(JSON.stringify(await invoke('automation_run',{id,key,trigger,today:today()}),null,2));})}>Run automation</button>
 <button disabled={!key.trim()} onClick={()=>void run(async()=>setResult(JSON.stringify(await invoke('inspect_builtin_attempts',{id,key,today:today()}),null,2)))}>Inspect today's attempts</button>
 <button disabled={!key.trim()} onClick={()=>void run(async()=>{if(!window.confirm('Retry this dated run within its configured retry limit? Interrupted attempts remain blocked.'))return;setResult(JSON.stringify(await invoke('automation_run',{id,key,trigger,today:today()}),null,2));})}>Retry dated run</button>
 <button onClick={()=>void run(async()=>setResult(JSON.stringify(await invoke('published_reminders',{today:today()}),null,2)))}>Published review reminders</button>
 </fieldset>}
 <fieldset disabled={disabled}><legend>Portable backup</legend>
 <label>Backup directory <input value={backup} onChange={e=>setBackup(e.target.value)}/></label>
 {open&&<button disabled={!backup.trim()} onClick={()=>void run(async()=>{if(!window.confirm('Export private workspace data to a new backup directory?'))return;const m=await invoke<{entries:unknown[]}>('backup_workspace',{destination:backup});setResult('Exported '+m.entries.length+' files.');})}>Export backup</button>}
 {open&&<button disabled={!backup.trim()} onClick={()=>void run(async()=>{if(!window.confirm('Resume an export bound to this workspace? Existing conflicting files will block recovery.'))return;const m=await invoke<{entries:unknown[]}>('resume_backup_export',{destination:backup});setResult('Verified '+m.entries.length+' files.');})}>Resume interrupted export</button>}
 <button disabled={!backup.trim()} onClick={()=>void run(async()=>setResult('Verified '+await invoke<number>('verify_backup',{path:backup})+' files.'))}>Verify backup</button>
 <button disabled={!backup.trim()} onClick={()=>void run(async()=>setResult(JSON.stringify(await invoke('backup_inspection',{path:backup}))))}>Inspect backup state</button>
 <button disabled={!backup.trim()} onClick={()=>void run(async()=>{if(!window.confirm('Verify and finalise an interrupted export with a complete manifest?'))return;await invoke('backup_reconcile',{path:backup});setResult('Backup reconciled.');})}>Reconcile complete interrupted export</button>
 {!open&&<><label>New private directory <input value={destination} onChange={e=>setDestination(e.target.value)}/></label><label>Separate staff directory <input value={staff} onChange={e=>setStaff(e.target.value)}/></label><button disabled={!backup||!destination||!staff} onClick={()=>void run(async()=>{if(!window.confirm('Restore into a new private directory? Staff output will not be restored.'))return;await invoke('restore_backup',{backup,destination,staff});setResult('Restored. Open the new workspace explicitly.');})}>Restore backup</button><button disabled={!backup||!destination} onClick={()=>void run(async()=>setResult(JSON.stringify(await invoke('inspect_restore_target',{backup,destination}),null,2)))}>Inspect interrupted restore</button></>}
 </fieldset>
 {result&&<pre role="status">{result}</pre>}
 </section>;
}
