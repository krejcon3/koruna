<script setup lang="ts">
import { computed,onMounted,onUnmounted,ref } from 'vue'
import { useRoute } from 'vue-router'
import { ChevronLeft,ChevronRight,ExternalLink,Pause,Play,RotateCcw } from '@lucide/vue'
import { api,type Event,type Quiz,type Question } from '../api'
import { presentationItems } from '../quizPresentation'
import QuizSlide from '../components/QuizSlide.vue'

const id=String(useRoute().params.id), event=ref<Event|null>(null), quiz=ref<Quiz|null>(null), questions=ref<Question[]>([]), error=ref(''), loading=ref(true)
const index=ref(-1), seconds=ref(30), remaining=ref(30), deadline=ref<number|null>(null), now=ref(Date.now()), storageError=ref(''),transitioning=ref(false)
const key=`koruna:presentation:${id}`
const items=computed(()=>quiz.value?presentationItems(quiz.value.timeline):[])
const current=computed(()=>items.value[index.value]??null), next=computed(()=>items.value[index.value+1]??null)
const currentQuestion=computed(()=>{const item=current.value;return item?.type==='question'?questions.value.find(q=>q.id===item.questionId):undefined})
const nextQuestion=computed(()=>{const item=next.value;return item?.type==='question'?questions.value.find(q=>q.id===item.questionId):undefined})
const clock=computed(()=>{const n=deadline.value===null?remaining.value:Math.max(0,Math.ceil((deadline.value-now.value)/1000));return `${Math.floor(n/60)}:${String(n%60).padStart(2,'0')}`})
function publish(){try{localStorage.setItem(key,JSON.stringify({index:index.value,quizId:quiz.value?.id}));storageError.value=''}catch{storageError.value='Nelze synchronizovat projekci. Povolte úložiště prohlížeče.'}}
function resetTimer(){deadline.value=null;remaining.value=current.value?.type==='pause'?current.value.minutes*60:Math.max(1,Number(seconds.value)||30)}
function setIndex(value:number){index.value=Math.max(event.value?.quiz_state==='running'?0:-1,Math.min(items.value.length,value));resetTimer();if(current.value)toggleTimer();publish()}
async function startQuiz(){transitioning.value=true;error.value='';try{event.value=await api<Event>('/events/'+id+'/quiz/start',{method:'POST'});setIndex(0)}catch(e){storageError.value=(e as Error).message}finally{transitioning.value=false}}
async function finishQuiz(){transitioning.value=true;error.value='';try{event.value=await api<Event>('/events/'+id+'/quiz/finish',{method:'POST'});setIndex(items.value.length)}catch(e){storageError.value=(e as Error).message}finally{transitioning.value=false}}
function toggleTimer(){if(deadline.value!==null){remaining.value=Math.max(0,Math.ceil((deadline.value-Date.now())/1000));deadline.value=null}else if(remaining.value>0){now.value=Date.now();deadline.value=now.value+remaining.value*1000}}
function openProjection(){publish();const w=window.open(`/sprava/akce/${encodeURIComponent(id)}/projekce`,'_blank');if(!w)storageError.value='Prohlížeč zablokoval nové okno. Povolte vyskakovací okna nebo otevřete projekci odkazem.'}
let ticker:ReturnType<typeof setInterval>|undefined
onMounted(async()=>{try{event.value=await api<Event>('/events/'+id);if(!event.value.quiz_id)throw new Error('K akci zatím není přiřazený kvíz.');[quiz.value,questions.value]=await Promise.all([api<Quiz>('/quizzes/'+event.value.quiz_id),api<Question[]>('/questions')]);try{const saved=JSON.parse(localStorage.getItem(key)||'null');if(saved?.quizId===quiz.value.id && Number.isInteger(saved.index))index.value=Math.max(-1,Math.min(items.value.length,saved.index))}catch{}if(event.value.quiz_state==='ready')index.value=-1;else if(event.value.quiz_state==='running' && (index.value<0 || index.value>=items.value.length))index.value=0;else if(event.value.quiz_state==='finished' || event.value.quiz_state==='closed')index.value=items.value.length;resetTimer();ticker=setInterval(()=>{now.value=Date.now();if(deadline.value!==null && now.value>=deadline.value){deadline.value=null;remaining.value=0}},250)}catch(e){error.value=(e as Error).message}finally{loading.value=false}})
onUnmounted(()=>{if(ticker)clearInterval(ticker)})
</script>
<template>
<main class="wrap manage-page presenter-page">
  <RouterLink class="back-link" :to="'/sprava/akce/'+id">← Zpět na akci</RouterLink>
  <p v-if="loading">Načítáme kvíz…</p><p v-else-if="error" class="form-error" role="alert">{{error}}</p>
  <template v-else><div class="presenter-heading"><div><div class="eyebrow"><span class="spark">✳</span> MODERÁTORSKÝ POHLED</div><h1>{{event?.title}}<span class="orange">.</span></h1><p>{{quiz?.title}}</p></div><button class="outline-button" type="button" @click="openProjection"><ExternalLink :size="18"/> Otevřít projekci</button></div>
  <p v-if="storageError" class="form-error" role="alert">{{storageError}} <a :href="'/sprava/akce/'+id+'/projekce'" target="_blank" rel="noopener">Otevřít projekci</a></p>
  <div v-if="!items.length" class="form-card"><h2>Program je zatím prázdný</h2><p>Nejdřív do kvízu přidejte otázky nebo přestávku.</p><RouterLink :to="'/sprava/kvizy/'+quiz?.id">Upravit kvíz</RouterLink></div>
  <div v-else class="presenter-grid"><section class="presenter-main"><div class="presenter-section-label">NYNÍ NA PROJEKTORU</div><QuizSlide :item="current" :question="currentQuestion" :state="index<0?'waiting':index>=items.length?'finished':undefined" compact/>

  <div class="presenter-controls"><button type="button" class="outline-button" :disabled="event?.quiz_state!=='running' || index<=0 || transitioning" @click="setIndex(index-1)"><ChevronLeft :size="18"/> Předchozí</button><span>{{event?.quiz_state==='ready'?'Před začátkem':event?.quiz_state==='finished' || event?.quiz_state==='closed'?'Kvíz ukončen':`${index+1} / ${items.length}`}}</span><button v-if="event?.quiz_state==='ready'" type="button" class="button primary admin-primary" :disabled="transitioning" @click="startQuiz">Zahájit kvíz <ChevronRight :size="18"/></button><button v-else-if="event?.quiz_state==='running' && index<items.length-1" type="button" class="button primary admin-primary" :disabled="transitioning" @click="setIndex(index+1)">Další <ChevronRight :size="18"/></button><button v-else-if="event?.quiz_state==='running'" type="button" class="button primary admin-primary" :disabled="transitioning" @click="finishQuiz">Ukončit kvíz <ChevronRight :size="18"/></button></div><RouterLink v-if="event?.quiz_state==='finished' || event?.quiz_state==='closed'" class="presenter-results-link" :to="'/sprava/akce/'+id+'/vysledky'">Pokračovat na výsledky →</RouterLink></section>
  <aside class="presenter-side"><section class="form-card presenter-timer"><div class="presenter-section-label">ČAS PRO MODERÁTORA</div><div class="timer-display" :class="{'timer-ended':remaining===0 && deadline===null}">{{clock}}</div><label for="question-time">Čas na otázku (sekundy)</label><input id="question-time" v-model.number="seconds" type="number" min="1" max="3600" @change="seconds=Math.max(1,Math.min(3600,Number(seconds)||30));if(current?.type!=='pause')resetTimer()"/><div class="timer-actions"><button type="button" class="button primary admin-primary" :disabled="remaining===0 && deadline===null" @click="toggleTimer"><Pause v-if="deadline!==null" :size="17"/><Play v-else :size="17"/> {{deadline!==null?'Pozastavit':'Spustit'}}</button><button class="outline-button" type="button" @click="resetTimer"><RotateCcw :size="17"/> Reset</button></div><p>Po vypršení se otázka nepřepne automaticky.</p></section><section class="form-card presenter-next"><div class="presenter-section-label">NÁSLEDUJE</div><template v-if="next"><strong>{{next.type==='pause'?'Přestávka':`Otázka ${next.number}`}}</strong><p>{{next.type==='pause'?`${next.minutes} minut`:nextQuestion?.prompt || 'Obrázková otázka'}}</p></template><p v-else>Žádná další položka.</p></section></aside></div></template>
</main>
</template>
