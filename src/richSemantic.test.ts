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
