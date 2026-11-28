<script setup lang="ts">
import Dialog from 'primevue/dialog'
import AppButton from './AppButton.vue'

defineProps<{ visible: boolean; title: string; message: string; confirmLabel: string; busy?: boolean; error?: string }>()
const emit = defineEmits<{ 'update:visible': [value: boolean]; confirm: [] }>()
function close() { emit('update:visible', false) }
</script>

<template>
  <Dialog :visible="visible" modal :header="title" :closable="!busy" :close-on-escape="!busy" :dismissable-mask="false" :draggable="false" :pt="{ mask: { class: 'confirm-dialog-mask' }, root: { class: 'confirm-dialog' }, header: { class: 'confirm-dialog-header' }, title: { class: 'confirm-dialog-title' }, content: { class: 'confirm-dialog-content' }, footer: { class: 'confirm-dialog-footer' } }" @update:visible="!busy && emit('update:visible', $event)">
    <p>{{ message }}</p>
    <p v-if="error" class="form-error confirm-dialog-error" role="alert">{{ error }}</p>
    <template #footer>
      <button type="button" class="outline-button" :disabled="busy" @click="close">Zpět</button>
      <AppButton :label="confirmLabel" :loading="busy" @click="emit('confirm')" />
    </template>
  </Dialog>
</template>
