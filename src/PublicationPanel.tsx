import {useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
type Plan={transaction_id:string;manifest:{profile:string;entries:{id:string;revision:number;output_name:string}[]}};
export function PublicationPanel({disabled,run}:{disabled:boolean;run:(action:()=>Promise<void>)=>Promise<void>}){
 const [id,setId]=useState('');
 const [previous,setPrevious]=useState('');
 const [profile,setProfile]=useState('staff');
 const [theme,setTheme]=useState('base');
 const [renderer,setRenderer]=useState('');
 const [selection,setSelection]=useState('[{"id":"POL-001","revision":1}]');
 const [plan,setPlan]=useState<Plan|null>(null);
 const [result,setResult]=useState('');
 const [artifact,setArtifact]=useState('');
 const [allowRemoval,setAllowRemoval]=useState(false);
 useEffect(()=>{void invoke<string>('bundled_typst').then(path=>{setRenderer(path);setResult('Using built-in Typst.');}).catch(()=>{});},[]);
 const args={id,renderer:renderer.trim()||null};
 const action=(command:string,params:Record<string,unknown>,confirmation?:string)=>void run(async()=>{if(confirmation&&!window.confirm(confirmation))return;const response=await invoke(command,params);setResult(response==null?'Operation completed: '+command:JSON.stringify(response,null,2));});
 const loaded=plan?.transaction_id===id?plan:null;
 return <section className="panel-publication">
 <h2>Publish approved revisions</h2>
 <p>Use approved revisions only. Preparation, staging and archiving are private. Staff writes require explicit confirmation and exclusive access to the output directory.</p>
 <ol className="publish-stepper" aria-label="Publication steps">
  <li>Select approved revisions</li>
  <li>Prepare</li>
  <li>Stage artefacts</li>
  <li>Seal &amp; archive</li>
  <li>Ready</li>
  <li>Commit or resume</li>
 </ol>
 <fieldset disabled={disabled}><legend>Prepare publication</legend>
 <label>Transaction ID <input value={id} onChange={e=>{setId(e.target.value);setPlan(null);setResult('');}}/></label>
 <label>Output profile <input value={profile} onChange={e=>setProfile(e.target.value)}/></label>
 <label>Theme <input value={theme} onChange={e=>setTheme(e.target.value)}/></label>
 <label>Trusted local Typst executable (absolute path; PDF only) <input value={renderer} onChange={e=>setRenderer(e.target.value)}/></label>
 <button onClick={()=>void run(async()=>{setRenderer(await invoke<string>('bundled_typst'));setResult('Bundled renderer selected.');})}>Use bundled Typst</button>
 <label>Approved document IDs and revision numbers (JSON) <textarea rows={4} value={selection} onChange={e=>setSelection(e.target.value)}/></label>
 <button disabled={!id.trim()} onClick={()=>void run(async()=>{setPlan(await invoke<Plan>('publication_prepare',{...args,profile,theme,selection:JSON.parse(selection)}));setResult('Private plan prepared.');})}>Prepare selected revisions</button>
 <button disabled={!id.trim()} onClick={()=>void run(async()=>setPlan(await invoke<Plan>('publication_plan',{id})))}>Load prepared plan</button>
 </fieldset>
 {loaded&&<fieldset disabled={disabled}><legend>Stage approved artifacts</legend>
 <table><thead><tr><th scope="col">Document</th><th scope="col">Revision</th><th scope="col">Output</th><th scope="col">Action</th></tr></thead><tbody>{loaded.manifest.entries.map(e=><tr key={e.output_name}><td>{e.id}</td><td>{e.revision}</td><td>{e.output_name}</td><td><button disabled={e.output_name.endsWith('.pdf')&&!renderer.trim()} onClick={()=>action(e.output_name.endsWith('.pdf')?'publication_stage_pdf':'publication_stage_html',e.output_name.endsWith('.pdf')?{id,name:e.output_name,theme,renderer}:{id,name:e.output_name,theme})}>Stage</button></td></tr>)}</tbody></table>
 <button onClick={()=>action('publication_stage_inspect',{id})}>Inspect staging</button>
 <button onClick={()=>action('publication_seal',{id})}>Seal stage</button>
 <button onClick={()=>action('publication_archive',{id})}>Archive sealed stage</button>
 <button onClick={()=>action('publication_ready',args)}>Verify readiness</button>
 <button onClick={()=>action('publication_abort',{id},'Abort this private publication transaction?')}>Abort</button>
 </fieldset>}
 <fieldset disabled={disabled||!id.trim()}><legend>Staff distribution and recovery</legend>
 <button onClick={()=>action('publication_staff_inspect',{id})}>Inspect staff artifacts</button>
 <button onClick={()=>action('publication_commit',args,'Commit verified artifacts to staff output? Existing files must not be overwritten.')}>Commit new publication</button>
 <button onClick={()=>action('publication_resume',args,'Resume interrupted first-time publication? Conflicting files will block recovery.')}>Resume first-time publication</button>
 <label>Missing artifact filename <input value={artifact} onChange={e=>setArtifact(e.target.value)}/></label>
 <button disabled={!artifact.trim()} onClick={()=>action('publication_restore_missing',{...args,name:artifact},'Restore a missing committed artifact from its verified archive?')}>Restore missing artifact</button>
 </fieldset>
 <fieldset disabled={disabled}><legend>Dependency impact and replacement</legend>
 <button onClick={()=>action('current_impact',{})}>Inspect current dependency impact</button>
 <label>Previous committed transaction <input value={previous} onChange={e=>setPrevious(e.target.value)}/></label>
 <button disabled={!previous||!id} onClick={()=>action('publication_rebuild',{...args,previous,theme})}>Prepare presentation rebuild</button>
 <button disabled={!previous||!id||!profile} onClick={()=>void run(async()=>{if(!window.confirm('Prepare a private migration to the selected successor profile using the previous approved revisions?'))return;setPlan(await invoke<Plan>('prepare_profile_migration',{...args,previous,profile,theme}));setResult('Migration prepared privately. Stage, seal and archive before reserving the lifecycle.');})}>Prepare successor profile migration</button>
 <button disabled={!previous||!id} onClick={()=>action('publication_manifest_changes',{previous,id})}>Preview manifest additions, removals and changes</button>
 <p>Lifecycle execution requires exclusive staff-folder access. Inspect the current states before proceeding.</p>
 <label><input type="checkbox" checked={allowRemoval} onChange={e=>setAllowRemoval(e.target.checked)}/> Authorise proposed obsolete artefact removal</label>
 <button disabled={!previous||!id} onClick={()=>action('lifecycle_reserve',{...args,previous,allowRemoval},'Reserve this manifest pair privately?')}>Reserve changed-set lifecycle</button>
 <button disabled={!id} onClick={()=>action('lifecycle_inspect',{id})}>Inspect lifecycle staff states</button>
 <button disabled={!id} onClick={()=>action('lifecycle_cancel',{id},'Cancel unchanged lifecycle reservation?')}>Cancel lifecycle reservation</button>
 <button disabled={!id} onClick={()=>action('lifecycle_apply',{...args,rollback:false,allowRemoval},'Execute or resume this lifecycle, including authorised obsolete removals? Confirm exclusive staff-folder access.')}>Execute or resume lifecycle</button>
 <button disabled={!id} onClick={()=>action('lifecycle_apply',{...args,rollback:true,allowRemoval:false},'Restore previous generation and remove verified new additions? Confirm exclusive staff-folder access.')}>Rollback lifecycle</button>
 <button disabled={!previous||!id} onClick={()=>action('publication_replacement_check',{...args,previous})}>Check replacement</button>
 <button disabled={!previous||!id} onClick={()=>action('publication_replacement_reserve',{...args,previous},'Reserve replacement of the previous publication?')}>Reserve replacement</button>
 <button disabled={!id} onClick={()=>action('publication_replacement_inspect',{id})}>Inspect replacement progress</button>
 <button disabled={!id} onClick={()=>action('publication_replacement_execute',args,'Replace or resume staff output? Confirm exclusive access and review the replacement inspection first.')}>Execute or resume replacement</button>
 <button disabled={!id} onClick={()=>action('publication_replacement_rollback',args,'Restore the previous verified publication and abort this replacement? Exclusive staff-folder access is required. Conflicting or missing files will block restoration.')}>Restore previous publication</button>
 <button disabled={!id} onClick={()=>action('publication_replacement_events',{id})}>Inspect recorded replacement events</button>
 <label>Missing replacement artefact <input value={artifact} onChange={e=>setArtifact(e.target.value)}/></label>
 <button disabled={!id||!artifact.trim()} onClick={()=>action('publication_replacement_restore',{...args,name:artifact,previous:true},'Restore missing previous-generation artefact from verified archive?')}>Restore missing previous artefact</button>
 <button disabled={!id||!artifact.trim()} onClick={()=>action('publication_replacement_restore',{...args,name:artifact,previous:false},'Restore missing next-generation artefact from verified archive?')}>Restore missing next artefact</button>
 </fieldset>
 {result&&<pre role="status" style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{result}</pre>}
 </section>;
}
