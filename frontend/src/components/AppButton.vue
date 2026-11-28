<script setup lang="ts">
import Button from 'primevue/button'
withDefaults(defineProps<{label:string; loading?:boolean; type?:'button'|'submit'|'reset'}>(),{ type:'button',loading:false })
</script>
<template><Button :type="type" :label="label" :loading="loading" :pt="{ root: { class: 'app-button' } }" /></template>
