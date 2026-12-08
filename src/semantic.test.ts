import { describe, it, expect } from 'vitest';
import { toSemantic } from './semantic';
describe('renderer-neutral model', () => {
  it('preserves heading levels and text', () => {
    expect(toSemantic('Policy', {type:'doc',content:[{type:'heading',attrs:{level:3},content:[{type:'text',text:'Scope'}]},{type:'paragraph',content:[{type:'text',text:'Example'}]}]})).toEqual({title:'Policy',blocks:[{type:'heading',level:3,text:'Scope'},{type:'paragraph',text:'Example'}]});
  });
  it('rejects unsupported blocks and marks', () => {
    expect(() => toSemantic('Policy',{type:'doc',content:[{type:'table'}]})).toThrow();
    expect(() => toSemantic('Policy',{type:'doc',content:[{type:'paragraph',content:[{type:'text',text:'Bold',marks:[{type:'bold'}]}]}]})).toThrow();
  });
});
