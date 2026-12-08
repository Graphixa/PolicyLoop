import {describe,it,expect} from 'vitest';
import {markdownTable,markdownImage,appendSourceBlock,markdownAlert} from './sourceInsert';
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

describe('source alert authoring',()=>{
 it('serialises single and multi-paragraph alerts',()=>{
  expect(markdownAlert('WARNING',['Check equipment'])).toBe('> [!WARNING]\n> Check equipment');
  expect(markdownAlert('NOTE',['First','Second'])).toBe('> [!NOTE]\n> First\n>\n> Second');
 });
 it('rejects empty or multiline paragraphs',()=>{
  expect(()=>markdownAlert('NOTE',[])).toThrow();
  expect(()=>markdownAlert('NOTE',['line\nbreak'])).toThrow();
 });
});

import { markdownComponent, replaceComponentReference, listWorkingComponentReferences } from './sourceInsert';
describe('component reference authoring',()=>{
 it('lists standalone working references outside fences',()=>{
  expect(listWorkingComponentReferences('{{include:components/a.md}}\n\n```\n{{include:components/b.md}}\n```\n{{include:components/c.md}}\n')).toEqual(['components/a.md','components/c.md']);
 });
 it('creates a standalone canonical reference',()=>{expect(markdownComponent('components/clinical/example.md')).toBe('{{include:components/clinical/example.md}}');});
 it.each(['../components/a.md','components/../a.md','components//a.md','components/a.md\n','components/a.md}}','https://example.test/a.md','components/a.docx'])('rejects invalid path %s',path=>{expect(()=>markdownComponent(path)).toThrow();});
 it('replaces a unique reference while retaining CRLF and unrelated bytes',()=>{
  const body='Before\r\n\r\n{{include:components/a.md}}\r\n\r\nAfter\r\n';
  expect(replaceComponentReference(body,'components/a.md','components/b.md')).toBe(body.replace('components/a.md','components/b.md'));
 });
 it('rejects ambiguous and fenced references',()=>{
  const ref=markdownComponent('components/a.md');
  expect(()=>replaceComponentReference(ref+'\n'+ref,'components/a.md','components/b.md')).toThrow();
  expect(()=>replaceComponentReference('```\n'+ref+'\n```','components/a.md','components/b.md')).toThrow();
 });
});

import { markdownAttributedImage, readPlainTable, replaceUniqueSourceBlock } from './sourceInsert';
describe('structured source block editing',()=>{
 it('round trips canonical plain tables',()=>{const source=markdownTable(['Name','Value'],[['A','B']],['left','right']);const t=readPlainTable(source);expect(markdownTable(t.cells[0],t.cells.slice(1),t.alignments)).toBe(source);});
 it('rejects rich cell markup',()=>{expect(()=>readPlainTable('| **Name** |\n| --- |')).toThrow();});
 it('encodes native image attributes',()=>{expect(markdownAttributedImage('../assets/'+'a'.repeat(64)+'.png','Diagram',{width:50,alignment:'centre',caption:'Stage 1'})).toContain('{width=50% align=centre caption=Stage%201}');});
 it('preserves unrelated source bytes',()=>{expect(replaceUniqueSourceBlock('Before\r\n\r\nOld\r\n\r\nAfter','Old','New')).toBe('Before\r\n\r\nNew\r\n\r\nAfter');});
 it('rejects ambiguous blocks',()=>{expect(()=>replaceUniqueSourceBlock('Old\n\nOld','Old','New')).toThrow();});
});
