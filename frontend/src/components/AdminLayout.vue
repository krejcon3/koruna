<script setup lang="ts">
import { CalendarDays, CircleHelp, ListChecks, Crown, ExternalLink, LayoutDashboard, LogOut, Menu, UserRound, X } from '@lucide/vue'
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { auth } from '../auth'
const router = useRouter()
const menuOpen = ref(false)
const error = ref('')
async function logout() { try { await auth.logout(); await router.push('/') } catch { error.value = 'Odhlášení se nepodařilo. Zkuste to znovu.' } }
</script>
<template>
  <div class="admin-shell">
    <header class="admin-mobile-bar"><RouterLink class="admin-brand" to="/sprava"><span class="brand-mark"><Crown :size="24" /></span><span>újezdská koruna<small>SPRÁVA KVÍZU</small></span></RouterLink><button class="admin-menu-toggle" type="button" :aria-expanded="menuOpen" aria-controls="admin-navigation" :aria-label="menuOpen ? 'Zavřít nabídku' : 'Otevřít nabídku'" @click="menuOpen=!menuOpen"><X v-if="menuOpen"/><Menu v-else/></button></header>
    <aside id="admin-navigation" class="admin-sidebar" :class="{'is-open':menuOpen}">
      <RouterLink class="admin-brand desktop-brand" to="/sprava" @click="menuOpen=false"><span class="brand-mark"><Crown :size="24" /></span><span>újezdská koruna<small>SPRÁVA KVÍZU</small></span></RouterLink>
      <div class="admin-sidebar-label">HLAVNÍ NABÍDKA</div>
      <nav aria-label="Administrace" class="admin-nav"><RouterLink to="/sprava" exact-active-class="admin-active" @click="menuOpen=false"><LayoutDashboard :size="19"/> Přehled</RouterLink><RouterLink to="/sprava/akce" active-class="admin-active" @click="menuOpen=false"><CalendarDays :size="19"/> Akce a týmy</RouterLink><RouterLink to="/sprava/otazky" active-class="admin-active" @click="menuOpen=false"><CircleHelp :size="19"/> Zásobník otázek</RouterLink><RouterLink to="/sprava/kvizy" active-class="admin-active" @click="menuOpen=false"><ListChecks :size="19"/> Kvízy</RouterLink></nav>
      <div class="admin-sidebar-bottom"><RouterLink to="/"><ExternalLink :size="18"/> Zobrazit veřejný web</RouterLink><RouterLink to="/ucet"><UserRound :size="18"/> Můj účet</RouterLink><button type="button" @click="logout"><LogOut :size="18"/> Odhlásit se</button><p v-if="error" role="alert">{{error}}</p></div>
    </aside>
    <div class="admin-body"><header class="admin-topbar"><span>MODERÁTORSKÝ PROSTOR</span><div><span class="admin-avatar">{{auth.user.value?.display_name.charAt(0).toUpperCase()}}</span><span class="admin-user"><strong>{{auth.user.value?.display_name}}</strong><small>Moderátor</small></span></div></header><slot /></div>
  </div>
</template>
