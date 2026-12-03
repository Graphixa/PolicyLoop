import {parseDocument} from 'yaml';
import {useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
type Profile={schema_version:number;name:string;pdf:boolean;html:boolean};
export function ConfigurationPanel({active,disabled,dirty,run,refresh}:{active:{path:string;hash:number[]}|null;disabled:boolean;dirty:boolean;run:(action:()=>Promise<void>)=>Promise<void>;refresh:()=>Promise<void>}){
 const [theme,setTheme]=useState('base');
 const [yaml,setYaml]=useState("schema_version: 1\ntokens:\n  brand: PolicyLoop\n  accent: '#245b59'\n  body_size: 11\n  heading_size: 18\n");
 const [brand,setBrand]=useState('PolicyLoop');
 const [accent,setAccent]=useState('#245b59');
 const [bodySize,setBodySize]=useState(11);
 const [headingSize,setHeadingSize]=useState(18);
 const [digest,setDigest]=useState<{id:string;hash:number[]}|null>(null);
 const [themes,setThemes]=useState('');
 const [renderer,setRenderer]=useState('');
 const [preview,setPreview]=useState<{html:string;typst:string}|null>(null);
 const [templateSnapshot,setTemplateSnapshot]=useState<{id:string;hash:number[]}|null>(null);
 const [templateIds,setTemplateIds]=useState<string[]>([]);
 const [template,setTemplate]=useState('clinical');
 const [templateName,setTemplateName]=useState('Clinical procedure');
 const [body,setBody]=useState('## Purpose\n\n## Procedure\n');
 const [path,setPath]=useState('');
 const [id,setId]=useState('');
 const [title,setTitle]=useState('');
 const [defaultState,setDefaultState]=useState<{collection:string;id:string|null}|null>(null);
 const [collection,setCollection]=useState('');
 const [fields,setFields]=useState('{}');
 const [profile,setProfile]=useState<Profile>({schema_version:1,name:'staff',pdf:true,html:false});
 const [expected,setExpected]=useState<Profile|null>(null);
 const [profiles,setProfiles]=useState<Profile[]>([]);
 const [successor,setSuccessor]=useState('');
 const [message,setMessage]=useState('');
 useEffect(()=>{void invoke<string>('bundled_typst').then(path=>{setRenderer(path);setMessage('Using built-in Typst.');}).catch(()=>{});},[]);
 return <section className="panel-configuration">
 <h2>Brand &amp; templates</h2>
 <fieldset disabled={disabled}><legend>Themes and saved-draft previews</legend>
 <label>Theme ID <input value={theme} onChange={e=>{setTheme(e.target.value);setDigest(null);setPreview(null);}}/></label>
 <button onClick={()=>void run(async()=>setThemes(JSON.stringify(await invoke('list_themes'),null,2)))}>List themes</button>
 {themes&&<pre>{themes}</pre>}
 <fieldset><legend>Basic visual theme tokens</legend>
 <label>Brand <input value={brand} onChange={e=>setBrand(e.target.value)}/></label>
 <label>Accent <input type="color" value={accent} onChange={e=>setAccent(e.target.value)}/></label>
 <label>Body size <input type="number" min="8" max="24" value={bodySize} onChange={e=>setBodySize(Number(e.target.value))}/></label>
 <label>Heading size <input type="number" min="10" max="48" value={headingSize} onChange={e=>setHeadingSize(Number(e.target.value))}/></label>
 <div style={{borderLeft:'4px solid '+accent,padding:12}}><strong style={{color:accent,fontSize:headingSize+'pt'}}>{brand}</strong><p style={{fontSize:bodySize+'pt'}}>Sample document text</p></div>
 <button onClick={()=>void run(async()=>{const doc=parseDocument(yaml,{uniqueKeys:true});if(doc.errors.length)throw new Error('Invalid theme YAML');if(!doc.get('tokens'))doc.set('tokens',{});for(const [k,v] of Object.entries({brand,accent,body_size:bodySize,heading_size:headingSize}))doc.setIn(['tokens',k],v);setYaml(doc.toString());})}>Apply basic tokens to YAML</button>
 </fieldset>
 <label>Theme YAML <textarea rows={10} value={yaml} onChange={e=>setYaml(e.target.value)}/></label>
 <button onClick={()=>void run(async()=>{await invoke('create_theme',{id:theme,yaml});setMessage('Theme created.');})}>Create theme</button>
 <button onClick={()=>void run(async()=>{setDigest({id:theme,hash:await invoke<number[]>('theme_digest',{id:theme})});setMessage('Current theme digest loaded. Compare the existing configuration before replacing.');})}>Load replacement digest</button>
 <button disabled={digest?.id!==theme} onClick={()=>void run(async()=>{if(!digest||!window.confirm('Replace the private theme configuration?'))return;await invoke('replace_theme',{id:theme,expected:digest.hash,yaml});setDigest(null);setMessage('Theme replaced.');})}>Replace theme</button>
 <button disabled={!active||dirty} onClick={()=>void run(async()=>{if(active)setPreview(await invoke('draft_preview',{path:active.path,theme}));})}>Generate saved draft preview source</button>
 <label>Trusted Typst executable (absolute path) <input value={renderer} onChange={e=>setRenderer(e.target.value)}/></label>
 <button onClick={()=>void run(async()=>{setRenderer(await invoke<string>('bundled_typst'));setMessage('Using built-in Typst.');})}>Use bundled Typst</button>
 <button disabled={!active||dirty||!renderer.trim()} onClick={()=>void run(async()=>{if(!active)return;const bytes=await invoke<number[]>('draft_pdf',{path:active.path,theme,executable:renderer});const url=URL.createObjectURL(new Blob([Uint8Array.from(bytes)],{type:'application/pdf'}));const a=document.createElement('a');a.href=url;a.download='private-draft-preview.pdf';a.click();window.setTimeout(()=>URL.revokeObjectURL(url),1000);setMessage('Private PDF preview generated.');})}>Generate private PDF preview file</button>
 {preview&&<><label>HTML source <textarea readOnly rows={8} value={preview.html}/></label><label>Typst source <textarea readOnly rows={8} value={preview.typst}/></label></>}
 </fieldset>
 <fieldset disabled={disabled}><legend>Custom templates</legend>
 <button onClick={()=>void run(async()=>setTemplateIds(await invoke<string[]>('list_custom_templates')))}>List custom templates</button>
 {templateIds.length>0&&<label>Existing template <select value={templateIds.includes(template)?template:''} onChange={e=>setTemplate(e.target.value)}><option value="">Select template</option>{templateIds.map(id=><option key={id}>{id}</option>)}</select></label>}
 <label>Template ID <input value={template} onChange={e=>setTemplate(e.target.value)}/></label>
 <button onClick={()=>void run(async()=>{if(!window.confirm('Load saved template into the template editor?'))return;const [saved,hash]=await invoke<[{name:string;body:string},number[]]>('custom_template_snapshot',{id:template});setTemplateName(saved.name);setBody(saved.body);setTemplateSnapshot({id:template,hash});})}>Load template for editing</button>
 <button disabled={templateSnapshot?.id!==template} onClick={()=>void run(async()=>{if(!templateSnapshot||!window.confirm('Replace this template for future drafts? Existing documents are unchanged.'))return;await invoke('replace_custom_template',{id:template,expected:templateSnapshot.hash,next:{schema_version:1,name:templateName,body}});setTemplateSnapshot(null);setMessage('Template replaced.');})}>Save template changes</button>
 <label>Template name <input value={templateName} onChange={e=>setTemplateName(e.target.value)}/></label>
 <label>Markdown body <textarea rows={6} value={body} onChange={e=>setBody(e.target.value)}/></label>
 <button onClick={()=>void run(async()=>{await invoke('create_custom_template',{id:template,template:{schema_version:1,name:templateName,body}});setMessage('Template created.');})}>Create custom template</button>
 <label>New document path <input value={path} onChange={e=>setPath(e.target.value)}/></label>
 <label>Document ID <input value={id} onChange={e=>setId(e.target.value)}/></label>
 <label>Title <input value={title} onChange={e=>setTitle(e.target.value)}/></label>
 <label>Collection <input value={collection} onChange={e=>setCollection(e.target.value)}/></label>
 <label>Additional metadata (JSON string mapping) <textarea value={fields} onChange={e=>setFields(e.target.value)}/></label>
 <button disabled={dirty||!path||!id||!title||!collection} onClick={()=>void run(async()=>{await invoke('create_custom_draft',{path,template,id,title,collection,fields:JSON.parse(fields)});await refresh();setMessage('Private draft created. Select it in the library.');})}>Create draft from template</button>
 <button disabled={!collection} onClick={()=>void run(async()=>{setDefaultState({collection,id:await invoke<string|null>('custom_default',{collection})});})}>Load custom collection default</button>
 {defaultState?.collection===collection&&<p>Custom default: {defaultState.id??'None (built-in fallback)'}</p>}
 <button disabled={defaultState?.collection!==collection||!template} onClick={()=>void run(async()=>{if(!defaultState||!window.confirm('Set this custom template as the collection default?'))return;await invoke('set_custom_default',{collection,expected:defaultState.id,next:template});setDefaultState({collection,id:template});})}>Set custom default</button>
 <button disabled={defaultState?.collection!==collection||!defaultState?.id} onClick={()=>void run(async()=>{if(!defaultState?.id||!window.confirm('Clear custom default and revert to built-in fallback?'))return;await invoke('clear_custom_default',{collection,expected:defaultState.id});setDefaultState({collection,id:null});})}>Clear custom default</button>
 <button disabled={dirty||!path||!id||!title||!collection} onClick={()=>void run(async()=>{await invoke('create_default_draft',{path,id,title,collection,fields:JSON.parse(fields)});await refresh();setMessage('Private draft created from collection default.');})}>Create draft from collection default</button>
 </fieldset>
 <fieldset disabled={disabled}><legend>Output profiles</legend>
 <button onClick={()=>void run(async()=>setProfiles(await invoke<Profile[]>('list_profiles')))}>List profiles</button>
 <label>Saved profile <select value="" onChange={e=>{const p=profiles.find(p=>p.name===e.target.value);if(p){setProfile(p);setExpected(p);}}}><option value="">Select profile</option>{profiles.map(p=><option key={p.name}>{p.name}</option>)}</select></label>
 <label>Successor name <input value={successor} onChange={e=>setSuccessor(e.target.value)}/></label>
 <button disabled={!expected||!successor||(!profile.pdf&&!profile.html)} onClick={()=>void run(async()=>{if(!expected||!window.confirm('Create a separate successor configuration? Existing publications are unchanged.'))return;await invoke('fork_profile',{expected,next:{...profile,name:successor}});setMessage('Successor created. No staff publication migrated.');})}>Create successor profile</button>
 <label>Profile name <input value={profile.name} onChange={e=>{setProfile({...profile,name:e.target.value});setExpected(null);}}/></label>
 <label><input type="checkbox" checked={profile.pdf} onChange={e=>setProfile({...profile,pdf:e.target.checked})}/> PDF</label>
 <label><input type="checkbox" checked={profile.html} onChange={e=>setProfile({...profile,html:e.target.checked})}/> HTML</label>
 <button disabled={!profile.pdf&&!profile.html} onClick={()=>void run(async()=>{await invoke('create_profile',{profile});setMessage('Profile created.');})}>Create profile</button>
 <button onClick={()=>void run(async()=>{const p=await invoke<Profile>('read_profile',{name:profile.name});setExpected(p);setProfile(p);})}>Load profile</button>
 <button disabled={!expected||(!profile.pdf&&!profile.html)} onClick={()=>void run(async()=>{if(!expected||!window.confirm('Replace this unused profile?'))return;await invoke('replace_profile',{expected,next:profile});setExpected(null);setMessage('Profile replaced.');})}>Replace unused profile</button>
 </fieldset>
 {message&&<p role="status">{message}</p>}
 </section>;
}
