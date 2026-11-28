<script setup lang="ts">
withDefaults(defineProps<{ label: string; to?: string; type?: 'button' | 'submit'; disabled?: boolean }>(), { type: 'button', disabled: false })
</script>
<template><RouterLink v-if="to" :to="to" class="outline-button icon-button" :aria-label="label" :title="label"><slot /></RouterLink><button v-else :type="type" class="outline-button icon-button" :disabled="disabled" :aria-label="label" :title="label"><slot /></button></template>
