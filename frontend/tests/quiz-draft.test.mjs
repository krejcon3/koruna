import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import ts from 'typescript'

const source = await readFile(new URL('../src/quizDraft.ts', import.meta.url), 'utf8')
const code = ts.transpile(source, { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 })
const storage = new Map()
globalThis.sessionStorage = {
  getItem: key => storage.get(key) ?? null,
  setItem: (key, value) => storage.set(key, value),
  removeItem: key => storage.delete(key),
}
const { saveQuizDraft, readQuizDraft, removeQuizDraft } = await import('data:text/javascript;base64,' + Buffer.from(code).toString('base64'))

test('rozpracovaný nový kvíz přežije cestu k otázce a zpět', () => {
  const draft = { returnPath: '/sprava/kvizy/novy', title: 'Hudba', description: 'Popis', tags: ['tematický'], search: 'rock', timeline: [{ type:'pause', minutes:10 }, { type:'group', title:'Rock', question_ids:[] }] }
  saveQuizDraft('test-1', draft)
  const restored = readQuizDraft('test-1')
  assert.deepEqual(restored, draft)
  restored.timeline.push({type:'question', question_id:'new-question'})
  saveQuizDraft('test-1', restored)
  assert.deepEqual(readQuizDraft('test-1').timeline.map(item=>item.type), ['pause','group','question'])
  removeQuizDraft('test-1')
  assert.equal(readQuizDraft('test-1'), null)
})

test('uložený kvíz zachová vlastní adresu a cizí adresy odmítne', () => {
  const draft = { returnPath:'/sprava/kvizy/55555555-5555-4555-8555-555555555555',title:'',description:'',tags:[],timeline:[],search:'' }
  saveQuizDraft('test-2',draft)
  assert.equal(readQuizDraft('test-2').returnPath,draft.returnPath)
  assert.throws(()=>saveQuizDraft('test-3',{...draft,returnPath:'https://example.com'}))
  assert.throws(()=>saveQuizDraft('../other',draft))
  removeQuizDraft('test-2')
})
