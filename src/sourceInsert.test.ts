import {describe,it,expect} from 'vitest';
import {markdownTable,markdownImage} from './sourceInsert';
describe('structured source insertion',()=>{
 it('escapes table delimiters and preserves shape',()=>{
  expect(markdownTable(['A','B'],[['x|y','**literal**']])).toBe('| A | B |\n| --- | --- |\n| x\\|y | \\*\\*literal\\*\\* |');
  expect(()=>markdownTable(['A'],[['B','C']])).toThrow();
  expect(()=>markdownTable(['A\nB'],[])).toThrow();
 });
 it('requires a local imported asset and description',()=>{
  const path='../assets/'+'a'.repeat(64)+'.png';
  expect(markdownImage(path,'A [diagram]')).toBe('![A \\[diagram\\]]('+path+')');
  expect(()=>markdownImage('https://example.com/a.png','Diagram')).toThrow();
  expect(()=>markdownImage(path,'')).toThrow();
 });
});
