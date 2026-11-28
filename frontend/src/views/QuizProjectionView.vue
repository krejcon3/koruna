<script setup lang="ts">
import { computed,onMounted,onUnmounted,ref } from 'vue'
import { useRoute } from 'vue-router'
import { api,type Event,type Quiz,type Question,type Results } from '../api'
import { rankTeams,resultGroups } from '../results'
import ResultsSlide from '../components/ResultsSlide.vue'
import { presentationItems } from '../quizPresentation'
import QuizSlide from '../components/QuizSlide.vue'
const id=String(useRoute().params.id), key=`koruna:presentation:${id}`, quiz=ref<Quiz|null>(null),questions=ref<Question[]>([]),index=ref(-1),error=ref(''),loading=ref(true),mode=ref('quiz'),revealed=ref(0),results=ref<Results|null>(null)
const items=computed(()=>quiz.value?presentationItems(quiz.value.timeline):[]),current=computed(()=>items.value[index.value]??null)
const question=computed(()=>{const item=current.value;return item?.type==='question'?questions.value.find(q=>q.id===item.questionId):undefined})
const groups=computed(()=>resultGroups(rankTeams(results.value?.teams||[])))
async function sync(value:string|null){try{const state=JSON.parse(value||'null');if(state?.quizId!==quiz.value?.id){mode.value='quiz';index.value=-1;return}if(state.mode==='results'){const data=await api<Results>('/events/'+id+'/results');if(localStorage.getItem(key)!==value)return;results.value=data;mode.value='results';revealed.value=Math.max(0,Math.min(groups.value.length,Number.isInteger(state.revealed)?state.revealed:0))}else{mode.value='quiz';index.value=Number.isInteger(state.index)?Math.max(-1,Math.min(items.value.length,state.index)):-1}}catch{mode.value='quiz';index.value=-1}}
function onStorage(e:StorageEvent){if(e.key===key)sync(e.newValue)}
onMounted(async()=>{try{const event=await api<Event>('/events/'+id);if(!event.quiz_id)throw new Error('K akci není přiřazený kvíz.');[quiz.value,questions.value]=await Promise.all([api<Quiz>('/quizzes/'+event.quiz_id),api<Question[]>('/questions')]);sync(localStorage.getItem(key));window.addEventListener('storage',onStorage)}catch(e){error.value=(e as Error).message}finally{loading.value=false}})
onUnmounted(()=>window.removeEventListener('storage',onStorage))
</script>
<template><main class="projection-page"><p v-if="loading">Načítáme projekci…</p><p v-else-if="error" role="alert">{{error}}</p><ResultsSlide v-else-if="mode==='results'" :teams="results?.teams || []" :revealed="revealed" /><QuizSlide v-else :item="current" :question="question" :state="index<0?'waiting':index>=items.length?'finished':undefined"/><div class="projection-brand">ÚJEZDSKÁ KORUNA <span>✳</span></div></main></template>
