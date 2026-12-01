import {describe,it,expect} from 'vitest';
import {metadataFields,updateMetadata} from './metadata';
describe('metadata editing',()=>{
 const source='---\r\nid: TEST\r\ntitle: Old\r\ncustom: [one, two]\r\nrevision: 2\r\n---\r\nBody\r\n';
 it('edits strings alongside non-string metadata',()=>{
  expect(metadataFields(source)).toContainEqual(['title','Old']);
  const next=updateMetadata(source,'title','New');
  expect(next).toContain('title: "New"\r\n');
  expect(next).toMatch(/custom: \[\s*one,\s*two\s*\]/);
  expect(next).toContain('revision: 2');
  expect(next.endsWith('Body\r\n')).toBe(true);
 });
 it('rejects protected and non-string replacements',()=>{
  expect(()=>updateMetadata(source,'id','Other')).toThrow();
  expect(()=>updateMetadata(source,'custom','Other')).toThrow();
 });
 it('preserves exact bytes for unchanged values',()=>expect(updateMetadata(source,'title','Old')).toBe(source));
});

it('preserves unrelated YAML bytes and inline comments when replacing a scalar',()=>{
 const source='---\n# heading\ntitle: Old # keep\ncustom: [a,b]\n---\nBody';
 expect(updateMetadata(source,'title','New')).toBe(source.replace('Old','"New"'));
});
it('quotes values that would otherwise be interpreted as YAML numbers or booleans',()=>{
 const source='---\ntitle: Old\n---\nBody';
 expect(metadataFields(updateMetadata(source,'title','true'))).toEqual([['title','true']]);
});

it('adds a field without normalising existing YAML',()=>{
 const source='---\r\ntitle: Old # comment\r\ncustom: [a,b]\r\n---\r\nBody';
 expect(updateMetadata(source,'owner','Team')).toBe(source.replace('\r\n---\r\n','\r\n"owner": "Team"\r\n---\r\n'));
});
it('rejects adding fields to flow mappings',()=>expect(()=>updateMetadata('---\n{title: Old}\n---\nBody','owner','Team')).toThrow());
