// @vitest-environment jsdom
/// <reference types="vite/client" />
import { Editor } from '@tiptap/core';
import { editorExtensions } from './editor-extensions';
import { describe, expect, it } from 'vitest';
import { splitSource, joinSource, visualEligibility } from './format';

const create = (body: string) => new Editor({
  extensions: editorExtensions, content: body, contentType: 'markdown',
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
import { applyVisualBody, assertRoundTrip, assertVisualEntry, visualMarkdown } from './roundtrip';
import mixedBody from '../spikes/typst/example.md?raw';
import mixedDocument from '../spikes/typst/example.json';
describe('shared native/editor parity corpus', () => {
  it('preserves the full PDF sample through visual save', () => {
    expect(visualEligibility(mixedBody)).toBe(true);
    const editor = create(mixedBody);
    try {
      expect(toSemantic(mixedDocument.title, editor.getJSON())).toEqual(mixedDocument);
      const output = visualMarkdown(editor);
      const reopened = create(output);
      try { expect(toSemantic(mixedDocument.title, reopened.getJSON())).toEqual(mixedDocument); }
      finally { reopened.destroy(); }
    } finally { editor.destroy(); }
  });
  it.each(fixtures)('matches expected semantic model: $body', fixture => {
    const editor = create(fixture.body);
    try {
      const expected = {title:fixture.title,blocks:fixture.blocks};
      expect(toSemantic(fixture.title, editor.getJSON())).toEqual(expected);
      const output = visualMarkdown(editor);
      if ('sameSource' in fixture && fixture.sameSource) expect(output.trimEnd()).toBe(fixture.body);
      const reopened = create(output);
      try { expect(toSemantic(fixture.title, reopened.getJSON())).toEqual(expected); }
      finally { reopened.destroy(); }
    }
    finally { editor.destroy(); }
  });
});

describe('conservative visual entry safety', () => {
  it('keeps a terminal image reference after an edit without creating an image element', () => {
    const editor = create('Purpose.\n\n![Workflow diagram](assets/workflow.png)');
    try {
      editor.commands.setTextSelection(1);
      editor.commands.insertContent('Policy ');
      expect(visualMarkdown(editor).trim()).toBe('Policy Purpose.\n\n![Workflow diagram](assets/workflow.png)');
      expect(editor.view.dom.querySelector('img')).toBeNull();
      expect(editor.view.dom.querySelector('figcaption')?.textContent).toBe('Workflow diagram');
    } finally { editor.destroy(); }
  });
  it('inserts a table and reopens edits in the same cell', () => {
    const editor = create('Introduction.');
    try {
      editor.commands.setTextSelection(editor.state.doc.content.size - 1);
      expect(editor.commands.insertTable({rows: 2, cols: 2})).toBe(true);
      editor.commands.insertContent('Role');
      expect(visualMarkdown(editor)).toContain('| Role |  |');
    } finally { editor.destroy(); }
  });
  it('preserves pasted plain text and blocks applying unsupported rich paste', () => {
    const editor = create('Example.');
    try {
      const event = new Event('paste') as ClipboardEvent;
      editor.commands.setTextSelection(editor.state.doc.content.size - 1);
      expect(editor.view.pasteText(' Plain text.', event)).toBe(true);
      expect(visualMarkdown(editor).trim()).toBe('Example. Plain text.');
      expect(editor.view.pasteHTML('<a href="/policy.md">Policy link</a>', event)).toBe(true);
      expect(() => visualMarkdown(editor)).toThrow('Unsupported formatting');
    } finally { editor.destroy(); }
  });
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
    '***nested***', '+ List entry', '[label](https://example.test)', 'Hello &amp; world',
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
});

 describe('canonical strikethrough visual editing',()=>{
 it('preserves canonical strike source',()=>{expect(()=>assertVisualEntry('~~Obsolete~~ text.')).not.toThrow();});
 it('serialises a newly applied strike mark',()=>{const editor=create('Example');try{editor.commands.setTextSelection({from:1,to:8});editor.commands.toggleStrike();expect(assertRoundTrip(editor)).toBe('~~Example~~');}finally{editor.destroy();}});
 it.each(['~~~','~~ spaced ~~','~~**nested**~~','~~unclosed'])('rejects unsupported strike syntax: %s',body=>{expect(()=>assertVisualEntry(body)).toThrow();});
 });

describe('guarded visual lists', () => {
  it.each(['- First\n- Second', '1. First\n2. Second'])('admits canonical tight lists: %s', body => {
    expect(() => assertVisualEntry(body)).not.toThrow();
    const editor = create(body);
    try { expect(applyVisualBody(editor, body)).toBe(body); }
    finally { editor.destroy(); }
  });
  it.each(['- [ ] Task', '- **unclosed', '- <b>HTML</b>', '   - Ambiguous'])('rejects unsupported list syntax: %s', body => {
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
  it('rejects complex item content rather than flattening it', () => {
    expect(() => toTightListItems({type:'doc',content:[{type:'bulletList',content:[{type:'listItem',content:[{type:'paragraph',content:[{type:'text',text:'First'}]},{type:'paragraph',content:[{type:'text',text:'Second'}]}]}]}]})).toThrow();
  });
});
