import {useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
type Review={digest:number[];markdown:string;warnings:string[];assets:string[]};
export function ImportPanel({disabled,dirty,run,refresh}:{disabled:boolean;dirty:boolean;run:(action:()=>Promise<void>)=>Promise<void>;refresh:()=>Promise<void>}){
 const [executable,setExecutable]=useState('');
 const [file,setFile]=useState<File|null>(null);
 const [review,setReview]=useState<Review|null>(null);
 const [path,setPath]=useState('');
 const [metadata,setMetadata]=useState('{"id":"","title":"","collection":""}');
 const [message,setMessage]=useState('');
 return <details><summary>DOCX import (optional Pandoc)</summary>
 <p>Use a trusted local Pandoc executable. Conversion may lose formatting; inspect Markdown and media before creating a private draft.</p>
 <fieldset disabled={disabled}><legend>Convert and review</legend>
 <label>Absolute Pandoc executable path <input value={executable} onChange={e=>setExecutable(e.target.value)}/></label>
 <label>DOCX file <input type="file" accept=".docx" onChange={e=>{setFile(e.target.files?.[0]??null);setReview(null);setMessage('');}}/></label>
 <button disabled={!file||!executable.trim()} onClick={()=>void run(async()=>{if(!file)return;setReview(null);if(file.size>32*1024*1024)throw new Error('DOCX exceeds 32 MiB');setReview(await invoke<Review>('convert_docx_review',{bytes:Array.from(new Uint8Array(await file.arrayBuffer())),executable}));})}>Convert for review</button>
 {review&&<>
 <label>Converted Markdown <textarea readOnly rows={12} value={review.markdown}/></label>
 <p>Conversion warnings: {review.warnings.length}</p><ul>{review.warnings.map((w,i)=><li key={i}>{w}</li>)}</ul>
 <p>Extracted media: {review.assets.length}</p><ul>{review.assets.map(a=><li key={a}>{a}</li>)}</ul>
 <label>New document path <input value={path} onChange={e=>setPath(e.target.value)}/></label>
 <label>Document metadata (JSON string mapping) <textarea rows={5} value={metadata} onChange={e=>setMetadata(e.target.value)}/></label>
 <button disabled={dirty||!path.trim()} onClick={()=>void run(async()=>{if(!window.confirm('Accept this conversion and create a new private draft? Review the resulting document before approval.'))return;await invoke('accept_docx_review',{path,expected:review.digest,metadata:JSON.parse(metadata)});setReview(null);await refresh();setMessage('Imported private draft. Select it in the library.');})}>Accept reviewed conversion</button>
 <button onClick={()=>void run(async()=>{await invoke('discard_docx_review');setReview(null);})}>Discard conversion</button>
 </>}
 </fieldset>{message&&<p role="status">{message}</p>}
 </details>;
}
