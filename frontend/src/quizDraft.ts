import type { QuizItem } from './api'

export type QuizDraft = {
  returnPath: string
  title: string
  description: string
  tags: string[]
  timeline: QuizItem[]
  search: string
}
const prefix = 'koruna.quiz-draft.'
const validToken = (token: string) => /^[a-z0-9-]{1,80}$/.test(token)
const validPath = (path: string) => path === '/sprava/kvizy/novy' || /^\/sprava\/kvizy\/[0-9a-f-]{36}$/i.test(path)
export function saveQuizDraft(token:string, draft:QuizDraft):void {
  if (!validToken(token) || !validPath(draft.returnPath)) throw new Error('Koncept kvízu se nepodařilo uložit.')
  sessionStorage.setItem(prefix+token,JSON.stringify(draft))
}
export function readQuizDraft(token:string):QuizDraft|null {
  if (!validToken(token)) return null
  try {
    const raw=sessionStorage.getItem(prefix+token)
    if(!raw)return null
    const draft=JSON.parse(raw) as QuizDraft
    return validPath(draft.returnPath) && Array.isArray(draft.timeline) && Array.isArray(draft.tags) ? draft : null
  } catch { return null }
}
export function removeQuizDraft(token:string):void { sessionStorage.removeItem(prefix+token) }
