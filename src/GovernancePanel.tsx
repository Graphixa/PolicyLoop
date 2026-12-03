import {useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
type PublishedReview={document_id:string;revision:number;title:string;review_date:string|null;status:string};
export function GovernancePanel({active,id,dirty,disabled,run,reviewsOnly=false}:{active:{path:string;hash:number[]}|null;id:string|null;dirty:boolean;disabled:boolean;run:(action:()=>Promise<void>)=>Promise<void>;reviewsOnly?:boolean}){
 const [actor,setActor]=useState('');
 const [revision,setRevision]=useState('');
 const [successor,setSuccessor]=useState('');
 const [reason,setReason]=useState('');
 const [candidate,setCandidate]=useState<{id:string;number:number;digest:number[]}|null>(null);
 const [message,setMessage]=useState('');
 const [reviews,setReviews]=useState<PublishedReview[]|null>(null);
 const [showTechnical,setShowTechnical]=useState(false);
 const number=Number(revision);
 const valid=!!id&&Number.isSafeInteger(number)&&number>0;
 const blocked=disabled||dirty||!valid||!actor.trim();
 const selected=candidate&&candidate.id===id&&candidate.number===number?candidate:null;
 const today=()=>{const d=new Date();return [d.getFullYear(),String(d.getMonth()+1).padStart(2,'0'),String(d.getDate()).padStart(2,'0')].join('-');};
 return <section className="panel-governance">
 {!reviewsOnly&&<>
 <h2>Approve this version</h2>
 <p>Recorded local names are not a login. Approval freezes a snapshot; it does not publish to staff.</p>
 <fieldset disabled={disabled}><legend>Revision decisions</legend>
 <p>Document: {id??'Select a managed document'}</p>
 <label>Revision number <input type="number" min="1" value={revision} onChange={e=>{setRevision(e.target.value);setCandidate(null);}}/></label>
 <label>Recorded as (local name — not a login) <input value={actor} onChange={e=>setActor(e.target.value)}/></label>
 <button type="button" className="btn-primary" disabled={blocked||!active} onClick={()=>void run(async()=>{if(!active||!id||!window.confirm('Capture the saved revision and its dependencies for approval?'))return;const digest=await invoke<number[]>('capture_candidate',{path:active.path,number,expected:active.hash,actor});setCandidate({id,number,digest});setMessage('Candidate captured; not approved.');})}>Capture candidate</button>
 <button type="button" className="btn-secondary" disabled={!valid} onClick={()=>void run(async()=>{if(!id)return;const digest=await invoke<number[]>('candidate_digest',{id,number});setCandidate({id,number,digest});setMessage('Candidate digest loaded. Review the checkpoint before approving.');})}>Load candidate</button>
 {selected&&showTechnical&&<p>Candidate SHA-256: <code>{selected.digest.map(n=>n.toString(16).padStart(2,'0')).join('')}</code></p>}
 {selected&&<button type="button" className="btn-tertiary" onClick={()=>setShowTechnical(v=>!v)}>{showTechnical?'Hide technical details':'Technical details'}</button>}
 <button type="button" className="btn-primary" disabled={blocked||!selected} onClick={()=>void run(async()=>{if(!id||!selected||!window.confirm('Approve this version? This does not publish it to staff.'))return;await invoke('approve_candidate',{id,number,expected:selected.digest,actor});setMessage('Approval recorded.');setCandidate(null);})}>Approve this version</button>
 <label>Withdrawal reason <input value={reason} onChange={e=>setReason(e.target.value)}/></label>
 <button type="button" className="btn-danger" disabled={blocked||!reason.trim()} onClick={()=>void run(async()=>{if(!id||!window.confirm('Withdraw this candidate? This does not remove existing staff files.'))return;await invoke('withdraw_candidate',{id,number,actor,reason});setCandidate(null);setMessage('Withdrawal recorded.');})}>Withdraw candidate</button>
 <label>Successor revision <input type="number" min="1" value={successor} onChange={e=>setSuccessor(e.target.value)}/></label>
 <button type="button" className="btn-danger" disabled={blocked||!Number.isSafeInteger(Number(successor))||Number(successor)<=number} onClick={()=>void run(async()=>{if(!id||!window.confirm('Record candidate supersession? Staff output will not change.'))return;await invoke('supersede_candidate',{id,number,successor:Number(successor),actor});setCandidate(null);setMessage('Supersession recorded.');})}>Supersede candidate</button>
 <button type="button" className="btn-secondary" disabled={!valid} onClick={()=>void run(async()=>{if(!id)return;const withdrawal=await invoke('candidate_withdrawal',{id,number});const supersession=await invoke('candidate_supersession',{id,number});let approval:'none'|'present'|'inactive'='none';try{await invoke('approved_snapshot',{id,number});approval='present';}catch{approval=withdrawal||supersession?'inactive':'none';}setMessage(`Withdrawal: ${withdrawal?'recorded':'none'}; supersession: ${supersession?'recorded':'none'}; approval: ${approval}.`);})}>Check candidate status</button>
 </fieldset>
 {message&&<p role="status">{message}</p>}
 </>}
 <h3>Published review dates</h3>
 <button type="button" className="btn-secondary" disabled={disabled} onClick={()=>void run(async()=>setReviews(await invoke<PublishedReview[]>('published_reviews',{today:today()})))}>Published review dashboard</button>
 <button type="button" className="btn-secondary" disabled={disabled} onClick={()=>void run(async()=>setReviews(await invoke<PublishedReview[]>('published_reminders',{today:today()})))}>Published reminders</button>
 {reviews&&<table className="library-table"><caption>Captured published revision metadata</caption><thead><tr><th scope="col">Document</th><th scope="col">Revision</th><th scope="col">Review date</th><th scope="col">Status</th></tr></thead><tbody>{reviews.map(r=><tr key={r.document_id+':'+r.revision}><td>{r.title}</td><td>{r.revision}</td><td>{r.review_date??'Not recorded'}</td><td><span className="chip chip-ok">{r.status.replaceAll('_',' ')}</span></td></tr>)}</tbody></table>}
 </section>;
}
