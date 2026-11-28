import type { QuizItem } from './api'

export type PresentationItem = { type: 'question'; questionId: string; group: string | null; number: number } | { type: 'pause'; minutes: number }

export function presentationItems(timeline: QuizItem[]): PresentationItem[] {
  const result: PresentationItem[] = []
  let number = 0
  for (const item of timeline) {
    if (item.type === 'pause') result.push({ type: 'pause', minutes: item.minutes })
    else if (item.type === 'question') result.push({ type: 'question', questionId: item.question_id, group: null, number: ++number })
    else for (const questionId of item.question_ids) result.push({ type: 'question', questionId, group: item.title, number: ++number })
  }
  return result
}
