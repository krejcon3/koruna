<script setup lang="ts">
import AppSelect from '../components/AppSelect.vue'
import { computed,onMounted,ref } from 'vue'
import { Plus, Search } from '@lucide/vue'
import { api,type Question } from '../api'
import QuestionTile from '../components/QuestionTile.vue'
const questions=ref<Question[]>([]),loading=ref(true),error=ref(''),search=ref(''),tag=ref('')
const tags=computed(()=>Array.from(new Set(questions.value.flatMap(q=>q.tags))).sort((a,b)=>a.localeCompare(b,'cs')))
const filtered=computed(()=>questions.value.filter(q=>(!tag.value||q.tags.includes(tag.value)) && (q.prompt+' '+q.tags.join(' ')).toLocaleLowerCase('cs').includes(search.value.toLocaleLowerCase('cs').trim())))
onMounted(async()=>{try{questions.value=await api<Question[]>('/questions')}catch(e){error.value=(e as Error).message}finally{loading.value=false}})
</script>
<template><main class="wrap manage-page"><div class="page-heading"><div><div class="eyebrow"><span class="spark">✳</span> PŘIPRAVUJEME KVÍZ</div><h1>Zásobník otázek<span class="orange">.</span></h1><p>Všechny otázky na jednom místě, připravené pro další večer.</p></div><RouterLink class="button primary admin-primary" to="/sprava/otazky/nova"><Plus :size="18"/> Nová otázka</RouterLink></div><div class="question-toolbar"><label class="question-search"><Search :size="18"/><span class="sr-only">Hledat otázky</span><input v-model="search" placeholder="Hledat v otázkách…" /></label><AppSelect v-model="tag" aria-label="Filtrovat štítky" :options="[{label:'Všechny štítky',value:''}, ...tags.map(item=>({label:item,value:item}))]" /></div><p v-if="loading">Načítáme otázky…</p><p v-else-if="error" class="form-error" role="alert">{{error}}</p><div v-else-if="filtered.length" class="question-grid"><QuestionTile v-for="q in filtered" :key="q.id" :question="q" link /></div><div v-else class="empty-events"><span class="empty-icon">✳</span><div><h3>{{questions.length ? 'Nic jsme nenašli' : 'Zásobník je zatím prázdný'}}</h3><p>{{questions.length ? 'Zkuste změnit hledání nebo štítek.' : 'Přidejte první otázku a pusťte se do přípravy kvízu.'}}</p></div></div></main></template>
