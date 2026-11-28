import { readonly, ref } from 'vue'
export type User = { id: string; email: string; display_name: string; role: 'user' | 'moderator' }
const user = ref<User | null>(null)
const loaded = ref(false)
async function request(path: string, init?: RequestInit) {
  const response = await fetch(`/api/auth/${path}`, { credentials: 'same-origin', ...init, headers: { ...(init?.body ? { 'Content-Type': 'application/json' } : {}), ...init?.headers } })
  if (!response.ok) { const data = await response.json().catch(() => ({})); throw new Error(data.message || 'Nepodařilo se spojit se serverem.') }
  return response.status === 204 ? null : response.json()
}
export const auth = {
  user: readonly(user), loaded: readonly(loaded),
  async load() { try { user.value = await request('me') } catch { user.value = null } finally { loaded.value = true } },
  async submit(mode: 'login' | 'register', payload: Record<string, string>) { user.value = await request(mode, { method: 'POST', body: JSON.stringify(payload) }); loaded.value = true },
  async logout() { await request('logout', { method: 'POST' }); user.value = null },
}
