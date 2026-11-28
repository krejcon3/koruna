import { createApp } from 'vue'
import { createRouter, createWebHistory } from 'vue-router'
import PrimeVue from 'primevue/config'
import Aura from '@primeuix/themes/aura'
import { definePreset } from '@primeuix/themes'
import App from './App.vue'
import HomeView from './views/HomeView.vue'
import AuthView from './views/AuthView.vue'
import AccountView from './views/AccountView.vue'
import NotFoundView from './views/NotFoundView.vue'
import EventView from './views/EventView.vue'
import EventAdminView from './views/EventAdminView.vue'
import EventFormView from './views/EventFormView.vue'
import AdminDashboardView from './views/AdminDashboardView.vue'
import { auth } from './auth'
import QuestionBankView from './views/QuestionBankView.vue'
import QuestionFormView from './views/QuestionFormView.vue'
import QuizListView from './views/QuizListView.vue'
import QuizFormView from './views/QuizFormView.vue'
import QuizPresenterView from './views/QuizPresenterView.vue'
import QuizProjectionView from './views/QuizProjectionView.vue'
import ResultsView from './views/ResultsView.vue'
import PublishedQuizView from './views/PublishedQuizView.vue'
import './assets/main.css'

const preset = definePreset(Aura, { semantic: { primary: { 50: '#eef4fd', 100: '#dce9fb', 200: '#bfd5f6', 300: '#90b7ed', 400: '#5c91de', 500: '#356ec5', 600: '#244e9c', 700: '#1c4184', 800: '#19386c', 900: '#153360', 950: '#102347' } } })
const router = createRouter({ history: createWebHistory(), scrollBehavior(to) { return to.hash ? { el: to.hash, behavior: 'smooth' } : { top: 0 } }, routes: [
  { path: '/', component: HomeView }, { path: '/prihlaseni', component: AuthView, props: { mode: 'login' } },
  { path: '/registrace', component: AuthView, props: { mode: 'register' } }, { path: '/ucet', component: AccountView },
  { path: '/akce/:id', component: EventView },
  { path: '/akce/:id/kviz', component: PublishedQuizView },
  { path: '/sprava', component: AdminDashboardView, meta: { admin: true } },
  { path: '/sprava/akce', component: EventAdminView, meta: { admin: true } },
  { path: '/sprava/akce/nova', component: EventFormView, meta: { admin: true } },
  { path: '/sprava/akce/:id/vysledky', component: ResultsView, meta: { admin: true } },
  { path: '/sprava/akce/:id/moderovat', component: QuizPresenterView, meta: { admin: true } },
  { path: '/sprava/akce/:id/projekce', component: QuizProjectionView, meta: { admin: true, projection: true } },
  { path: '/sprava/akce/:id/upravit', component: EventFormView, meta: { admin: true } },
  { path: '/sprava/akce/:id', component: EventView, meta: { admin: true } },
  { path: '/sprava/otazky', component: QuestionBankView, meta: { admin: true } },
  { path: '/sprava/otazky/nova', component: QuestionFormView, meta: { admin: true } },
  { path: '/sprava/otazky/:id/upravit', component: QuestionFormView, meta: { admin: true } },
  { path: '/sprava/kvizy', component: QuizListView, meta: { admin: true } },
  { path: '/sprava/kvizy/novy', component: QuizFormView, meta: { admin: true } },
  { path: '/sprava/kvizy/:id', component: QuizFormView, meta: { admin: true } },
  { path: '/:pathMatch(.*)*', component: NotFoundView },
] })
router.beforeEach(async (to) => {
  if (!to.meta.admin) return true
  if (!auth.loaded.value) await auth.load()
  if (!auth.user.value) return { path: '/prihlaseni' }
  if (auth.user.value.role !== 'moderator') return { path: '/ucet' }
  return true
})
createApp(App).use(router).use(PrimeVue, { theme: { preset, options: { darkModeSelector: 'none' } } }).mount('#app')
