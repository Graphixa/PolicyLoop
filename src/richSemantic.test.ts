import {describe,it,expect} from 'vitest';
import {toRichSemantic} from './richSemantic';
describe('rich semantic projection',()=>{
  it('preserves nested marks and link metadata',()=>{
    expect(toRichSemantic('Test',{type:'doc',content:[{type:'paragraph',content:[{type:'text',text:'Example',marks:[{type:'bold'},{type:'link',attrs:{href:'/local',title:'Title'}}]}]}]})).toEqual({title:'Test',blocks:[{level:null,children:[{type:'strong',children:[{type:'link',destination:'/local',title:'Title',children:[{type:'text',text:'Example'}]}]}]}]});
  });
  it('rejects unknown marks and blocks',()=>{
    expect(()=>toRichSemantic('Test',{type:'doc',content:[{type:'table'}]})).toThrow();
    expect(()=>toRichSemantic('Test',{type:'doc',content:[{type:'paragraph',content:[{type:'text',text:'x',marks:[{type:'unknown'}]}]}]})).toThrow();
  });
});

it('projects nested mixed lists and multiple paragraphs without flattening',()=>{
 const paragraph=(text:string)=>({type:'paragraph',content:[{type:'text',text}]});
 const root={type:'doc',content:[{type:'orderedList',attrs:{start:3},content:[{type:'listItem',content:[paragraph('First'),paragraph('Continuation'),{type:'bulletList',content:[{type:'listItem',content:[paragraph('Nested')]}]}]}]}]};
 const p=(text:string)=>({level:null,children:[{type:'text',text}]});
 expect(toRichSemantic('Test',root).blocks).toEqual([{type:'list',ordered:true,start:3,items:[[p('First'),p('Continuation'),{type:'list',ordered:false,start:null,items:[[p('Nested')]]}]]}]);
});
it('rejects malformed list items and invalid numbering',()=>{
 expect(()=>toRichSemantic('Test',{type:'doc',content:[{type:'bulletList',content:[{type:'paragraph'}]}]})).toThrow();
 expect(()=>toRichSemantic('Test',{type:'doc',content:[{type:'orderedList',attrs:{start:-1}}]})).toThrow();
});
