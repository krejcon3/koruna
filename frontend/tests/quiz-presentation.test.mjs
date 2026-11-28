import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import ts from 'typescript'
const source = await readFile(new URL('../src/quizPresentation.ts', import.meta.url), 'utf8')
const code = ts.transpile(source, { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 })
const { presentationItems } = await import('data:text/javascript;base64,' + Buffer.from(code).toString('base64'))
test('pořadí promítání zahrne skupiny, samostatné otázky i přestávky', () => {
  const timeline = [{type:'group',title:'Historie',question_ids:['a','b']},{type:'pause',minutes:10},{type:'question',question_id:'c'},{type:'group',title:'Prázdná',question_ids:[]}]
  assert.deepEqual(presentationItems(timeline), [{type:'question',questionId:'a',group:'Historie',number:1},{type:'question',questionId:'b',group:'Historie',number:2},{type:'pause',minutes:10},{type:'question',questionId:'c',group:null,number:3}])
  assert.deepEqual(presentationItems([]), [])
})
