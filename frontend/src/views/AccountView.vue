<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { auth } from '../auth'
import { api,dateTime } from '../api'
import { formatScore } from '../results'
type MyResult={event_id:string;event_title:string;starts_at:string;team_name:string;score_half:number}
const router=useRouter(); const error=ref(''),myResults=ref<MyResult[]>([])
onMounted(async()=>{ if(!auth.loaded.value) await auth.load(); if(!auth.user.value) await router.replace('/prihlaseni'); else try{myResults.value=await api<MyResult[]>('/me/results')}catch{error.value='Výsledky se nepodařilo načíst.'} })
async function logout(){ try { await auth.logout(); await router.push('/') } catch { error.value='Odhlášení se nepodařilo. Zkuste to prosím znovu.' } }
</script>
<template><main v-if="auth.user.value" class="account-page wrap"><div class="eyebrow"><span class="spark">✳</span> MŮJ ÚČET</div><h1>Ahoj, {{ auth.user.value.display_name }}<span class="orange">.</span></h1><p>Váš kvízový účet je připravený.</p><div class="account-card"><h2>Údaje o účtu</h2><dl><dt>Jméno</dt><dd>{{ auth.user.value.display_name }}</dd><dt>E-mail</dt><dd>{{ auth.user.value.email }}</dd><dt>Oprávnění</dt><dd>{{ auth.user.value.role === 'moderator' ? 'Moderátor' : 'Účastník' }}</dd></dl><p v-if="auth.user.value.role === 'moderator'" class="moderator-note">Moderátorský účet · <RouterLink to="/sprava">Otevřít administraci</RouterLink></p><p v-if="error" class="form-error" role="alert">{{ error }}</p><button class="outline-button" @click="logout">Odhlásit se</button></div><section v-if="myResults.length" class="account-card"><h2>Odehrané kvízy</h2><div v-for="result in myResults" :key="result.event_id" class="ranking-row"><span><strong>{{result.event_title}}</strong><br>{{dateTime(result.starts_at)}} · {{result.team_name}} · {{formatScore(result.score_half)}} b</span><RouterLink :to="'/akce/'+result.event_id+'/kviz'">Otázky a odpovědi</RouterLink></div></section></main></template>
