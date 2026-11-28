export type Event = { id: string; title: string; description: string; starts_at: string; location: string; address: string; capacity: number; status: 'draft' | 'published'; registered: number; has_image: boolean; tags: string[]; quiz_id: string | null; closed: boolean; quiz_state:'ready'|'running'|'finished'|'closed' }
export type Question = { id:string; kind:'choice'|'text'; prompt:string; answers:string[]; correct_answer:string; tags:string[]; images:string[]; quiz_count:number; last_used:string|null; use_count:number }
export type QuizItem = { type:'question'; question_id:string } | { type:'pause'; minutes:number } | { type:'group'; title:string; question_ids:string[] }
export type Quiz = { id:string; title:string; description:string; timeline:QuizItem[]; tags:string[]; created_at:string; updated_at:string }
export type ResultRow = { registration_id:string; team_name:string; score_half:number|null }
export type Results = { teams:ResultRow[]; announced:boolean; published:boolean }
export type PublishedQuiz = { quiz:Pick<Quiz,'title'|'description'|'timeline'|'tags'>; questions:Pick<Question,'id'|'kind'|'prompt'|'answers'|'correct_answer'|'images'>[] }
export type PublicTeam = { id: string; team_name: string; member_count: number }
export type Registration = { id: string; team_name: string; member_count: number; user_id: string }
export type TeamWithCaptain = Registration & { captain_name: string; captain_email: string }
export async function api<T>(path: string, init?: RequestInit): Promise<T> {
 const response = await fetch('/api'+path, { credentials: 'same-origin', ...init, headers: { ...(init?.body ? { 'Content-Type': 'application/json' } : {}), ...init?.headers } })
 if (!response.ok) { const body = await response.json().catch(() => ({})); throw new Error(body.message || 'Nepodařilo se spojit se serverem.') }
 return response.status === 204 ? undefined as T : response.json()
}
export function dateTime(value:string) { return new Intl.DateTimeFormat('cs-CZ', { dateStyle:'long', timeStyle:'short', timeZone:'Europe/Prague' }).format(new Date(value)) }
