import {useState} from 'react';
import {markdownTable,markdownImage,markdownComponent,type TableAlignment} from './sourceInsert';
export function SourceInsertPanel({disabled,onInsert}:{disabled:boolean;onInsert:(body:string)=>void}){
 const [columns,setColumns]=useState(2);
 const [alignments,setAlignments]=useState<TableAlignment[]>(['default','default']);
 const [cells,setCells]=useState<string[][]>([['',''],['','']]);
 const [destination,setDestination]=useState('');
 const [alt,setAlt]=useState('');
 const [component,setComponent]=useState('');
 const [error,setError]=useState('');
 function perform(fn:()=>string){try{onInsert(fn());setError('');}catch(e){setError(String(e));}}
 return <details><summary>Insert table, imported image or reusable component into source</summary><fieldset disabled={disabled}>
 <legend>Table builder</legend>
 <label>Columns <input type="number" min={1} max={32} value={columns} onChange={e=>{const n=Number(e.target.value);if(!Number.isInteger(n)||n<1||n>32)return;if(n<columns&&cells.some(r=>r.slice(n).some(Boolean))&&!window.confirm('Remove populated columns?'))return;setColumns(n);setAlignments(old=>Array.from({length:n},(_,i)=>old[i]??'default'));setCells(old=>old.map(r=>Array.from({length:n},(_,i)=>r[i]??'')));}}/></label>
 <table><thead><tr>{alignments.map((alignment,i)=><th key={i} scope="col"><label>Column {i+1} alignment <select value={alignment} onChange={e=>setAlignments(old=>old.map((a,j)=>j===i?e.target.value as TableAlignment:a))}><option value="default">Default</option><option value="left">Left</option><option value="center">Centre</option><option value="right">Right</option></select></label></th>)}</tr></thead><tbody>{cells.map((row,i)=><tr key={i}>{row.map((value,j)=><td key={j}><input aria-label={(i===0?'Header':'Row '+i)+' column '+(j+1)} value={value} onChange={e=>setCells(old=>old.map((r,k)=>k===i?r.map((v,l)=>l===j?e.target.value:v):r))}/></td>)}</tr>)}</tbody></table>
 <button disabled={cells.length>=512} onClick={()=>setCells(old=>[...old,Array(columns).fill('')])}>Add row</button>
 <button disabled={cells.length<=1} onClick={()=>{if(cells.at(-1)?.some(Boolean)&&!window.confirm('Remove populated row?'))return;setCells(old=>old.slice(0,-1));}}>Remove last row</button>
 <button onClick={()=>perform(()=>markdownTable(cells[0],cells.slice(1),alignments))}>Append table</button>
 </fieldset><fieldset disabled={disabled}><legend>Imported image</legend>
 <label>Relative asset path <input value={destination} onChange={e=>setDestination(e.target.value)}/></label>
 <label>Image description <input value={alt} onChange={e=>setAlt(e.target.value)}/></label>
 <button onClick={()=>perform(()=>markdownImage(destination,alt))}>Append image</button>
 </fieldset><fieldset disabled={disabled}><legend>Reusable component</legend>
 <label>Workspace-relative component path <input value={component} placeholder="components/example.md" onChange={e=>setComponent(e.target.value)}/></label>
 <p>Appends a reference, not a copy of the component. Target existence and dependency cycles are checked by workspace validation and approval capture.</p>
 <button onClick={()=>perform(()=>markdownComponent(component))}>Append component reference</button>
 </fieldset>{error&&<p role="alert">{error}</p>}</details>;
}
