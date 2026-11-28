<script setup lang="ts">
import { Image as ImageIcon, ListChecks } from '@lucide/vue'
import type { Question } from '../api'
defineProps<{ question:Question; link?:boolean }>()
</script>
<template><component :is="link ? 'RouterLink' : 'div'" v-bind="link ? {to:'/sprava/otazky/'+question.id+'/upravit'} : {}" class="question-tile" :class="{'question-used':question.use_count>0}"><div class="question-tile-top"><span class="question-kind">{{question.kind==='choice'?'A / B / C / D':'DOPLŇOVACÍ'}}</span><ImageIcon v-if="question.images.length" :size="17" aria-label="Obsahuje obrázek" /></div><h3>{{question.prompt || 'Obrázková otázka'}}</h3><div v-if="question.tags.length" class="question-tags"><span v-for="tag in question.tags" :key="tag">{{tag}}</span></div><div class="question-stats"><ListChecks :size="15"/> {{question.quiz_count}} kvízů <span>·</span> {{question.use_count ? 'Naposledy '+new Date(question.last_used!).toLocaleDateString('cs-CZ') : 'Použití na akcích se zatím nesleduje'}}</div></component></template>
