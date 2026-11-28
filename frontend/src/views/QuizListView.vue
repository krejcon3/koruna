<script setup lang="ts">
import { onMounted,ref } from 'vue'
import { Plus, ListChecks } from '@lucide/vue'
import { api,type Quiz } from '../api'
const quizzes=ref<Quiz[]>([]),loading=ref(true),error=ref('')
onMounted(async()=>{try{quizzes.value=await api<Quiz[]>('/quizzes')}catch(e){error.value=(e as Error).message}finally{loading.value=false}})
</script>
<template><main class="wrap manage-page"><div class="page-heading"><div><div class="eyebrow"><span class="spark">✳</span> PŘIPRAVUJEME KVÍZ</div><h1>Kvízy<span class="orange">.</span></h1><p>Sestavte otázky, tematické bloky a přestávky do jednoho večera.</p></div><RouterLink class="button primary admin-primary" to="/sprava/kvizy/novy"><Plus :size="18"/> Nový kvíz</RouterLink></div><p v-if="loading">Načítáme kvízy…</p><p v-else-if="error" class="form-error" role="alert">{{error}}</p><div v-else-if="quizzes.length" class="question-grid"><RouterLink v-for="q in quizzes" :key="q.id" :to="'/sprava/kvizy/'+q.id" class="question-tile"><div class="question-tile-top"><span class="question-kind">ROZPRACOVANÝ KVÍZ</span><ListChecks :size="18"/></div><h3>{{q.title}}</h3><p>{{q.description || 'Bez popisu'}}</p><div class="question-stats">{{q.timeline.length}} položek v programu</div></RouterLink></div><div v-else class="empty-events"><span class="empty-icon">✳</span><div><h3>Žádný kvíz tu zatím není</h3><p>Vytvořte první kvíz a sestavte jeho program.</p></div></div></main></template>
