<script setup lang="ts">
import Select from 'primevue/select'
import { ChevronsUpDown } from '@lucide/vue'

defineProps<{ modelValue: string | null; options: { label: string; value: string }[]; id?: string; ariaLabel?: string; placeholder?: string; disabled?: boolean }>()
defineEmits<{ 'update:modelValue': [value: string] }>()
</script>

<template>
  <Select :input-id="id" :model-value="modelValue" :options="options" option-label="label" option-value="value" :aria-label="ariaLabel" :placeholder="placeholder" :disabled="disabled" append-to="self" :pt="{ root: { class: 'app-select' }, label: { class: 'app-select-label' }, dropdown: { class: 'app-select-dropdown' }, overlay: { class: 'app-select-overlay' }, list: { class: 'app-select-list' }, option: { class: 'app-select-option' } }" @update:model-value="$emit('update:modelValue', $event)">
    <template #dropdownicon><ChevronsUpDown :size="18" aria-hidden="true" /></template>
  </Select>
</template>
