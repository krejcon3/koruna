<script setup lang="ts">
import { onMounted,ref } from 'vue'
import { api,type Event } from '../api'
import { auth } from '../auth'
import EventCard from '../components/EventCard.vue'
const events=ref<Event[]>([]);const error=ref('');const loading=ref(true)
onMounted(async()=>{await auth.load();if(auth.user.value?.role!=='moderator'){error.value='Tato stránka je pouze pro moderátory.';loading.value=false;return}try{events.value=await api<Event[]>('/events')}catch(e){error.value=(e as Error).message}finally{loading.value=false}})
</script>
<template><main class="wrap manage-page"><div class="page-heading"><div><div class="eyebrow"><span class="spark">✳</span> PRO ORGANIZÁTORY</div><h1>Správa akcí<span class="orange">.</span></h1><p>Připravte další kvízový večer.</p></div><RouterLink v-if="auth.user.value?.role==='moderator'" class="button primary" to="/sprava/akce/nova">Vypsat novou akci</RouterLink></div><p v-if="loading">Načítáme akce…</p><p v-else-if="error" role="alert" class="form-error">{{error}}</p><div v-else-if="events.length" class="event-grid"><EventCard admin v-for="event in events" :key="event.id" :event="event" /></div><div v-else class="empty-events"><span class="empty-icon">✳</span><div><h3>Zatím tu žádná akce není</h3><p>Začněte vypsáním prvního kvízového večera.</p></div></div></main></template>
