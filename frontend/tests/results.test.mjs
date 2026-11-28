import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import ts from 'typescript'
const source=await readFile(new URL('../src/results.ts',import.meta.url),'utf8')
const code=ts.transpile(source,{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022})
const {rankTeams,resultGroups,formatScore}=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'))
test('pořadí zachová půlbody, remízy a vynechá nezadané výsledky',()=>{
 const rows=[{registration_id:'a',team_name:'A',score_half:7},{registration_id:'b',team_name:'B',score_half:10},{registration_id:'c',team_name:'C',score_half:10},{registration_id:'d',team_name:'D',score_half:null}]
 const ranked=rankTeams(rows)
 assert.deepEqual(ranked.map(t=>[t.team_name,t.rank]),[['B',1],['C',1],['A',3]])
 assert.deepEqual(resultGroups(ranked).map(g=>g.length),[2,1])
 assert.equal(formatScore(7),'3,5')
})
