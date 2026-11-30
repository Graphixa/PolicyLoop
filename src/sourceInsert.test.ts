import {describe,it,expect} from 'vitest';
import {markdownTable,markdownImage,appendSourceBlock} from './sourceInsert';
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

it('serialises explicit column alignments',()=>{
 expect(markdownTable(['A','B','C'],[],['left','center','right'])).toBe('| A | B | C |\n| :--- | :---: | ---: |');
 expect(()=>markdownTable(['A'],[],[])).toThrow();
});
it('appends blocks without changing original bytes or CRLF convention',()=>{
 expect(appendSourceBlock('','A')).toBe('A\n');
 expect(appendSourceBlock('Old\r\n','A\nB')).toBe('Old\r\n\r\nA\r\nB\r\n');
 expect(appendSourceBlock('Old\n\n','A')).toBe('Old\n\nA\n');
});
