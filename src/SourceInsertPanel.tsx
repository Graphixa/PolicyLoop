import {invoke} from '@tauri-apps/api/core';
import {useState} from 'react';
import {splitSource} from './format';
import {markdownTable,markdownAttributedImage,markdownComponent,markdownAlert,listWorkingComponentReferences,readPlainTable,type AlertKind,type ImageAttributes,type TableAlignment} from './sourceInsert';
export function SourceInsertPanel({disabled,source,onInsert,onReplace,onReplaceBlock}:{disabled:boolean;source:string;onInsert:(body:string)=>void;onReplace:(previous:string,next:string)=>void;onReplaceBlock:(previous:string,next:string)=>void}){
 const [tableOriginal,setTableOriginal]=useState('');
 const [imageOriginal,setImageOriginal]=useState('');
 const [width,setWidth]=useState('');
 const [alignment,setAlignment]=useState<ImageAttributes['alignment']>();
 const [caption,setCaption]=useState('');
 function imageBlock(){return markdownAttributedImage(destination,alt,{width:width?Number(width):undefined,alignment,caption:caption||undefined});}
 function replaceBlock(before:string,after:()=>string){try{onReplaceBlock(before,after());setError('');}catch(e){setError(String(e));}}
 const [columns,setColumns]=useState(2);
 const [alignments,setAlignments]=useState<TableAlignment[]>(['default','default']);
 const [cells,setCells]=useState<string[][]>([['',''],['','']]);
 const [destination,setDestination]=useState('');
 const [alt,setAlt]=useState('');
 const [targets,setTargets]=useState<string[]>([]);
 const [query,setQuery]=useState('');
 const [previous,setPrevious]=useState('');
 const [workingRefs,setWorkingRefs]=useState<string[]>([]);
 const [report,setReport]=useState('');
 const [pending,setPending]=useState(false);
 async function inspect(fn:()=>Promise<void>){setPending(true);setReport('');setError('');try{await fn();}catch(e){setError(String(e));}finally{setPending(false);}}
 const [component,setComponent]=useState('');
 const [alertKind,setAlertKind]=useState<AlertKind>('NOTE');
 const [alertBody,setAlertBody]=useState('');
 const [error,setError]=useState('');
 function perform(fn:()=>string){try{onInsert(fn());setError('');}catch(e){setError(String(e));}}
 return <details><summary>Insert table, imported image, alert or reusable component into source</summary><fieldset disabled={disabled}>
 <legend>Table builder</legend>
 <label>Existing canonical table <textarea value={tableOriginal} onChange={e=>setTableOriginal(e.target.value)}/></label>
 <button onClick={()=>{try{const table=readPlainTable(tableOriginal);setCells(table.cells);setColumns(table.alignments.length);setAlignments(table.alignments);setError('');}catch(e){setError(String(e));}}}>Load existing plain table</button>
 <label>Columns <input type="number" min={1} max={32} value={columns} onChange={e=>{const n=Number(e.target.value);if(!Number.isInteger(n)||n<1||n>32)return;if(n<columns&&cells.some(r=>r.slice(n).some(Boolean))&&!window.confirm('Remove populated columns?'))return;setColumns(n);setAlignments(old=>Array.from({length:n},(_,i)=>old[i]??'default'));setCells(old=>old.map(r=>Array.from({length:n},(_,i)=>r[i]??'')));}}/></label>
 <table><thead><tr>{alignments.map((alignment,i)=><th key={i} scope="col"><label>Column {i+1} alignment <select value={alignment} onChange={e=>setAlignments(old=>old.map((a,j)=>j===i?e.target.value as TableAlignment:a))}><option value="default">Default</option><option value="left">Left</option><option value="center">Centre</option><option value="right">Right</option></select></label></th>)}</tr></thead><tbody>{cells.map((row,i)=><tr key={i}>{row.map((value,j)=><td key={j}><input aria-label={(i===0?'Header':'Row '+i)+' column '+(j+1)} value={value} onChange={e=>setCells(old=>old.map((r,k)=>k===i?r.map((v,l)=>l===j?e.target.value:v):r))}/></td>)}</tr>)}</tbody></table>
 <button disabled={cells.length>=512} onClick={()=>setCells(old=>[...old,Array(columns).fill('')])}>Add row</button>
 <button disabled={cells.length<=1} onClick={()=>{if(cells.at(-1)?.some(Boolean)&&!window.confirm('Remove populated row?'))return;setCells(old=>old.slice(0,-1));}}>Remove last row</button>
 <button onClick={()=>perform(()=>markdownTable(cells[0],cells.slice(1),alignments))}>Append table</button>
 <button onClick={()=>replaceBlock(tableOriginal,()=>{readPlainTable(tableOriginal);return markdownTable(cells[0],cells.slice(1),alignments);})}>Replace existing table</button>
 </fieldset><fieldset disabled={disabled}><legend>Imported image</legend>
 <label>Relative asset path <input value={destination} onChange={e=>setDestination(e.target.value)}/></label>
 <label>Image description <input value={alt} onChange={e=>setAlt(e.target.value)}/></label>
 <label>Width (%) <input type="number" min={1} max={100} value={width} onChange={e=>setWidth(e.target.value)}/></label>
 <label>Alignment <select value={alignment??''} onChange={e=>setAlignment((e.target.value||undefined) as ImageAttributes['alignment'])}><option value="">Default</option><option value="left">Left</option><option value="centre">Centre</option><option value="right">Right</option></select></label>
 <label>Caption <input value={caption} onChange={e=>setCaption(e.target.value)}/></label>
 <button onClick={()=>perform(imageBlock)}>Append image</button>
 <label>Existing standalone image source <textarea value={imageOriginal} onChange={e=>setImageOriginal(e.target.value)}/></label>
 <button onClick={()=>replaceBlock(imageOriginal,()=>{if(!/^!\[.*\]\([^\r\n]+\)(?:\{[^\r\n]*\})?$/.test(imageOriginal))throw new Error('Expected standalone image source');return imageBlock();})}>Replace existing image</button>
 </fieldset><fieldset disabled={disabled}><legend>Alert</legend>
 <label>Kind <select value={alertKind} onChange={e=>setAlertKind(e.target.value as AlertKind)}><option value="NOTE">Note</option><option value="TIP">Tip</option><option value="IMPORTANT">Important</option><option value="WARNING">Warning</option><option value="CAUTION">Caution</option></select></label>
 <label>Paragraphs (blank line separates) <textarea value={alertBody} onChange={e=>setAlertBody(e.target.value)} rows={4}/></label>
 <button onClick={()=>perform(()=>markdownAlert(alertKind,alertBody.split(/\r?\n\r?\n/).map(p=>p.trim()).filter(Boolean)))}>Append alert</button>
 </fieldset><fieldset disabled={disabled||pending}><legend>Reusable component</legend>
 <button onClick={()=>void inspect(async()=>{setTargets([]);setTargets(await invoke<string[]>('list_component_paths'));})}>Discover workspace components</button>
 <label>Filter targets <input value={query} onChange={e=>setQuery(e.target.value)}/></label>
 <label>Discovered target <select value={targets.includes(component)?component:''} onChange={e=>{setComponent(e.target.value);setReport('');}}><option value="">Select component</option>{targets.filter(p=>p===component||p.toLowerCase().includes(query.toLowerCase())).map(p=><option key={p} value={p}>{p}</option>)}</select></label>
 <label>Workspace-relative component path <input value={component} placeholder="components/example.md" onChange={e=>{setComponent(e.target.value);setReport('');}}/></label>
 <p>Appends a reference, not a copy of the component. Target existence and dependency cycles are checked by workspace validation and approval capture.</p>
 <button onClick={()=>perform(()=>markdownComponent(component))}>Append component reference</button>
 <button onClick={()=>void inspect(async()=>{markdownComponent(component);const count=await invoke<number>('validate_component_reference',{path:component});setReport('Resolved '+count+' component dependencies for '+component);})}>Validate target</button>
 <button onClick={()=>void inspect(async()=>{markdownComponent(component);setReport(JSON.stringify(await invoke('component_impact',{path:component}),null,2));})}>Inspect saved-document impact</button>
 <button onClick={()=>{try{const refs=listWorkingComponentReferences(splitSource(source).body);setWorkingRefs(refs);if(refs.length===1)setPrevious(refs[0]);setError('');}catch(e){setError(String(e));}}}>Scan working source references</button>
 <label>Working reference <select value={workingRefs.includes(previous)?previous:''} onChange={e=>setPrevious(e.target.value)}><option value="">Select existing reference</option>{workingRefs.map(p=><option key={p} value={p}>{p}</option>)}</select></label>
 <label>Existing reference path <input value={previous} onChange={e=>setPrevious(e.target.value)}/></label>
 <button onClick={()=>{try{onReplace(previous,component);setError('');}catch(e){setError(String(e));}}}>Replace unique reference in working source</button>
 {report&&<pre>{report}</pre>}
 </fieldset>{error&&<p role="alert">{error}</p>}</details>;
}
