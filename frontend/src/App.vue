<script setup lang="ts">
import { onMounted } from 'vue'
import AppHeader from './components/AppHeader.vue'
import AppFooter from './components/AppFooter.vue'
import AdminLayout from './components/AdminLayout.vue'
import { useRoute } from 'vue-router'
const route = useRoute()
import { auth } from './auth'
onMounted(() => auth.load())
</script>
<template><RouterView v-if="route.meta.projection"/><AdminLayout v-else-if="route.meta.admin"><RouterView/></AdminLayout><template v-else><div class="prototype">ÚJEZDSKÁ KORUNA <span>·</span> připravujeme pro vás</div><AppHeader/><RouterView/><AppFooter/></template></template>
