// @vitest-environment jsdom
import { Editor } from '@tiptap/core';
import StarterKit from '@tiptap/starter-kit';
import { policyLists, replacedListOptions } from './policyLists';
import { Markdown } from '@tiptap/markdown';
import { describe, expect, it } from 'vitest';
import { splitSource, joinSource, visualEligibility, richVisualEligibility } from './format';

const create = (body: string) => new Editor({
  extensions: [StarterKit.configure(replacedListOptions), ...policyLists, Markdown], content: body, contentType: 'markdown',
});
describe('visual editor conformance spike', () => {
  it.each(['## Purpose\n\nA simple policy.', 'First paragraph.\n\nSecond paragraph.', '## Café\n\nAustralian English – example.'])('preserves semantic nodes: %s', body => {
    const first = create(body);
    try {
      const output = first.getMarkdown();
      expect(visualEligibility(output)).toBe(true);
      const second = create(output);
      try { expect(second.getJSON()).toEqual(first.getJSON()); }
      finally { second.destroy(); }
    } finally { first.destroy(); }
  });
  it('preserves metadata after editing body', () => {
    const source = '---\nid: TEST-001\ncustom: true\n---\n## Purpose\n\nExample.';
    const doc = splitSource(source);
    const editor = create(doc.body);
    try {
      editor.commands.insertContent('Updated ');
      expect(splitSource(joinSource({...doc, body: editor.getMarkdown()})).frontmatter).toBe(doc.frontmatter);
    } finally { editor.destroy(); }
  });
});

import fixtures from '../tests/fixtures/semantic-parity.json';
import { toSemantic } from './semantic';
import { applyVisualBody, assertRoundTrip, assertVisualEntry } from './roundtrip';
describe('shared native/editor parity corpus', () => {
  it.each(fixtures)('matches expected semantic model: $body', fixture => {
    const editor = create(fixture.body);
    try {
      const expected = {title:fixture.title,blocks:fixture.blocks};
      expect(toSemantic(fixture.title, editor.getJSON())).toEqual(expected);
      const output = assertRoundTrip(editor);
      expect(visualEligibility(output)).toBe(true);
      const reopened = create(output);
      try { expect(toSemantic(fixture.title, reopened.getJSON())).toEqual(expected); }
      finally { reopened.destroy(); }
    }
    finally { editor.destroy(); }
  });
});

 describe('conservative visual entry safety', () => {
  it.each(['- - -', 'Title\n--', 'Title\n-', '## ', 'Text  \nNext'])('blocks ambiguous source: %s', body => {
    expect(visualEligibility(body)).toBe(false);
  });
  it('preserves CRLF metadata and unknown keys byte for byte', () => {
    const source = '---\r\nid: TEST-002\r\ncustom: [one, two]\r\n---\r\n## Scope\r\n\r\nExample.';
    const doc = splitSource(source);
    expect(joinSource(doc)).toBe(source);
    const editor = create(doc.body);
    try { expect(splitSource(joinSource({...doc, body: editor.getMarkdown()})).frontmatter).toBe(doc.frontmatter); }
    finally { editor.destroy(); }
  });
});

describe('visual entry safety', () => {
  it.each(['## Purpose\n\nA simple policy.', 'First paragraph.\n\nSecond paragraph.'])('admits stable source: %s', body => {
    expect(() => assertVisualEntry(body)).not.toThrow();
  });
  it.each([
    '+ List entry', '[label](javascript:alert(1))', 'Hello &amp; world',
    'Text  \nNext', '> quoted', 'Paragraph\n---\n', 'A \\*literal\\* example',
  ])('blocks unsupported or normalising source before editing: %s', body => {
    expect(() => assertVisualEntry(body)).toThrow();
  });
  it('does not alter unsupported source or YAML metadata', () => {
    const source = '---\nid: TEST-003\ncustom: [a, b]\n---\nText  \nNext';
    expect(() => assertVisualEntry(splitSource(source).body)).toThrow();
    expect(joinSource(splitSource(source))).toBe(source);
  });
});

describe('visual apply byte preservation', () => {
  it.each(['Example.\n', '## Scope\r\n\r\nExample.\r\n', 'Example.\n\n'])('preserves unchanged source bytes: %s', body => {
    const editor = create(body);
    try { expect(applyVisualBody(editor, body)).toBe(body); }
    finally { editor.destroy(); }
  });
  it('serialises a changed model', () => {
    const editor = create('Example.');
    try { editor.commands.insertContent('Updated '); expect(applyVisualBody(editor, 'Example.')).toContain('Updated'); }
    finally { editor.destroy(); }
  });
});

it('retains CRLF convention when visual content changes',()=>{
 const body='First.\r\n\r\nSecond.';
 const editor=create(body);
 try{editor.commands.insertContent('Updated ');const next=applyVisualBody(editor,body);expect(next).toContain('\r\n');expect(next.replace(/\r\n/g,'')).not.toContain('\n');}
 finally{editor.destroy();}
});

describe('restricted rich visual editing',()=>{
 it.each(['**Bold** text.','*Italic* text.','## **Heading**','A **bold** and *italic* example.'])('round trips canonical marks: %s',body=>{
  expect(()=>assertVisualEntry(body)).not.toThrow();
  const editor=create(body);try{expect(applyVisualBody(editor,body)).toBe(body);}finally{editor.destroy();}
 });
 it('serialises a newly applied bold mark',()=>{
  const editor=create('Example');try{editor.commands.setTextSelection({from:1,to:8});editor.commands.toggleBold();expect(assertRoundTrip(editor)).toBe('**Example**');}finally{editor.destroy();}
 });
 it.each(['Use `code` here.','See [Example](https://example.com).'])('round trips canonical code and links: %s',body=>{
  expect(()=>assertVisualEntry(body)).not.toThrow();
  const editor=create(body);try{expect(applyVisualBody(editor,body)).toBe(body);}finally{editor.destroy();}
 });
 it('serialises newly applied code and link marks',()=>{
  const editor=create('Example');
  try{
   editor.commands.setTextSelection({from:1,to:8});editor.commands.toggleCode();
   expect(assertRoundTrip(editor)).toBe('`Example`');
   editor.commands.selectAll();editor.commands.toggleCode();
   editor.commands.setTextSelection({from:1,to:8});editor.commands.setMark('link',{href:'https://example.com'});
   expect(assertRoundTrip(editor)).toContain('https://example.com');
  }finally{editor.destroy();}
 });
});

 describe('canonical strikethrough visual editing',()=>{
 it('preserves canonical strike source',()=>{expect(()=>assertVisualEntry('~~Obsolete~~ text.')).not.toThrow();});
 it('serialises a newly applied strike mark',()=>{const editor=create('Example');try{editor.commands.setTextSelection({from:1,to:8});editor.commands.toggleStrike();expect(assertRoundTrip(editor)).toBe('~~Example~~');}finally{editor.destroy();}});
 it.each(['~~~','~~ spaced ~~','~~**nested**~~','~~unclosed'])('rejects unsupported strike syntax: %s',body=>{expect(()=>assertVisualEntry(body)).toThrow();});
 });

describe('nested strong and emphasis visual editing',()=>{
 it.each(['***nested***','**bold *italic* still**','*italic **bold** italic*'])('round trips nested marks: %s',body=>{
  expect(()=>assertVisualEntry(body)).not.toThrow();
  const editor=create(body);try{expect(applyVisualBody(editor,body)).toBe(body);}finally{editor.destroy();}
 });
 it('rejects relative destinations that PDF rendering cannot emit',()=>{
  expect(()=>assertVisualEntry('See [local](./other.md).')).toThrow();
 });
});

import richInline from '../tests/fixtures/rich-inline-parity.json';
describe('shared rich inline parity corpus',()=>{
 it.each(richInline)('admits native-compatible nested marks and links: $body',fixture=>{
  expect(()=>assertVisualEntry(fixture.body)).not.toThrow();
  const editor=create(fixture.body);
  try{expect(applyVisualBody(editor,fixture.body)).toBe(fixture.body);}
  finally{editor.destroy();}
 });
});

describe('guarded visual lists', () => {
  it.each(['- First\n- Second', '1. First\n2. Second'])('admits canonical tight lists: %s', body => {
    expect(() => assertVisualEntry(body)).not.toThrow();
    const editor = create(body);
    try { expect(applyVisualBody(editor, body)).toBe(body); }
    finally { editor.destroy(); }
  });
  it.each(['- [ ] Task', '- **unclosed', '- <b>HTML</b>', '   - Ambiguous', '- First\n\n  ## Heading inside item'])('rejects unsupported list syntax: %s', body => {
    expect(() => assertVisualEntry(body)).toThrow();
  });
  it('checks nested list model fidelity before applying', () => {
    const editor = create('- Parent\n  - Child');
    try {
      const output = assertRoundTrip(editor);
      const reopened = create(output);
      try { expect(reopened.getJSON()).toEqual(editor.getJSON()); }
      finally { reopened.destroy(); }
    } finally { editor.destroy(); }
  });
  it('rejects applying an unsupported original even if its parsed model is unchanged', () => {
    const editor = create('> Quoted');
    try { expect(() => applyVisualBody(editor, '> Quoted')).toThrow(); }
    finally { editor.destroy(); }
  });
});

import tightLists from '../tests/fixtures/tight-list-parity.json';
import { toTightListItems } from './semantic';
describe('shared tight-list semantic parity', () => {
  it.each(tightLists)('projects native-compatible list hierarchy: $body', fixture => {
    const editor = create(fixture.body);
    try { expect(toTightListItems(editor.getJSON())).toEqual(fixture.items); }
    finally { editor.destroy(); }
  });
  it.each(tightLists)('eligibility admits shared fixture bodies: $body', fixture => {
    expect(richVisualEligibility(fixture.body)).toBe(true);
  });
  it('admits nested lists that Tiptap preserves without renumbering or reindent', () => {
    expect(() => assertVisualEntry('- Parent\n  - Child\n- Next')).not.toThrow();
    expect(() => assertVisualEntry('1. First\n   - Child\n2. Next')).not.toThrow();
  });
  it('preserves ordered starts and rejects ambiguous under-indented substeps', () => {
    expect(() => assertVisualEntry('3. First\n   - Child\n4. Next')).not.toThrow();
    expect(() => assertVisualEntry('1. First\n  - Child\n2. Next')).toThrow();
  });
  it('rejects complex item content rather than flattening it', () => {
    expect(() => toTightListItems({type:'doc',content:[{type:'bulletList',content:[{type:'listItem',content:[{type:'paragraph',content:[{type:'text',text:'First'}]},{type:'paragraph',content:[{type:'text',text:'Second'}]}]}]}]})).toThrow();
  });
});


describe('everyday policy authoring', () => {
 it.each(['Support 100% of staff & families / carers.', 'Dose: 2.5% + 1 = 3.5%; cost $20.', '1. First step.\n\n   Explain the step.\n\n2. Next step.'])('preserves punctuation and procedure paragraphs: %s', body => {
  const editor=create(body);
  try {
   const emitted=assertRoundTrip(editor);
   expect(emitted).toContain(body.startsWith('1.') ? 'Explain the step.' : body);
   const reopened=create(emitted);
   try { expect(reopened.getJSON()).toEqual(editor.getJSON()); } finally { reopened.destroy(); }
  } finally { editor.destroy(); }
 });
 it('rejects a trailing paragraph after nested substeps until the native model supports it', () => {
  expect(richVisualEligibility('1. Parent\n   - Child\n\n   After child.')).toBe(false);
 });
});


import procedures from '../tests/fixtures/procedure-parity.json';
describe('shared procedure paragraph corpus', () => {
 it.each(procedures)('retains native-compatible paragraph order: $body', fixture => {
  const editor=create(fixture.body);
  try {
   const emitted=assertRoundTrip(editor);
   expect(emitted).toBe(fixture.canonical);
   const reopened=create(emitted);
   try {
    expect(reopened.getJSON()).toEqual(editor.getJSON());
    const paragraphs:string[]=[];
    reopened.state.doc.descendants(node => {if(node.type.name==='paragraph') paragraphs.push(node.textContent);});
    expect(paragraphs).toEqual(fixture.paragraphs);
   } finally {reopened.destroy();}
  } finally {editor.destroy();}
 });
});
