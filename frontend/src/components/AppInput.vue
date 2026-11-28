<script setup lang="ts">
import InputText from 'primevue/inputtext'
defineProps<{ id: string; modelValue: string; type?: string; autocomplete?: string; placeholder?: string; minlength?: number; maxlength?: number; required?: boolean }>()
defineEmits<{ 'update:modelValue': [value: string] }>()
</script>
<template><InputText :id="id" :model-value="modelValue" :type="type" :autocomplete="autocomplete" :placeholder="placeholder" :minlength="minlength" :maxlength="maxlength" :required="required" :pt="{ root: { class: 'app-input' } }" @update:model-value="$emit('update:modelValue', String($event ?? ''))" /></template>
