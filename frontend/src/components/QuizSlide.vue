<script setup lang="ts">
import type { Question } from '../api'
import type { PresentationItem } from '../quizPresentation'
defineProps<{ item: PresentationItem | null; question?: Question; state?: 'waiting' | 'finished'; compact?: boolean }>()
const letters = ['A', 'B', 'C', 'D']
function imageUrl(id:string, slot:string){return `/api/questions/${id}/images/${slot}`}
</script>
<template>
  <div class="quiz-slide" :class="{'quiz-slide-compact':compact}">
    <template v-if="state==='waiting'"><div class="slide-kicker">ÚJEZDSKÁ KORUNA</div><h2>Kvíz za chvíli začíná<span class="orange">.</span></h2><p>Připravte si odpovědní archy.</p></template>
    <template v-else-if="state==='finished'"><div class="slide-kicker">ÚJEZDSKÁ KORUNA</div><h2>Děkujeme za hru<span class="orange">.</span></h2><p>Brzy se dozvíte výsledky.</p></template>
    <template v-else-if="item?.type==='pause'"><div class="slide-kicker">CHVÍLE NA ODDECH</div><h2>Přestávka<span class="orange">.</span></h2><p>{{item.minutes}} minut</p></template>
    <template v-else-if="item?.type==='question' && question"><div class="slide-kicker">OTÁZKA {{item.number}}<template v-if="item.group"> · {{item.group}}</template></div><h2 v-if="question.prompt">{{question.prompt}}</h2><img v-if="question.images.includes('prompt')" class="slide-question-image" :src="imageUrl(question.id,'prompt')" alt="Obrázek k otázce" /><div v-if="question.kind==='choice'" class="slide-answers"><div v-for="(answer,index) in question.answers" :key="index" class="slide-answer"><b>{{letters[index]}}</b><span>{{answer}}</span><img v-if="question.images.includes(letters[index]!.toLowerCase())" :src="imageUrl(question.id,letters[index]!.toLowerCase())" :alt="'Obrázek k odpovědi '+letters[index]" /></div></div><p v-else class="slide-text-answer">Odpověď doplňte na svůj arch.</p></template>
    <p v-else>Otázku se nepodařilo načíst.</p>
  </div>
</template>
