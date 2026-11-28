<script setup lang="ts">
import { computed, ref, watch, onBeforeUnmount } from 'vue'
import { ImagePlus } from '@lucide/vue'
const props=defineProps<{label:string; existing?:string; modelValue:File|null; remove:boolean}>()
const emit=defineEmits<{ 'update:modelValue':[File|null]; 'update:remove':[boolean]; error:[string] }>()
const preview=ref(''), input=ref<HTMLInputElement|null>(null)
watch(()=>props.modelValue,(file)=>{if(preview.value)URL.revokeObjectURL(preview.value);preview.value=file?URL.createObjectURL(file):''})
onBeforeUnmount(()=>{if(preview.value)URL.revokeObjectURL(preview.value)})
const image=computed(()=>preview.value || (!props.remove ? props.existing : ''))
function select(e:Event){const el=e.target as HTMLInputElement;const file=el.files?.[0];if(!file)return;if(!['image/jpeg','image/png','image/webp'].includes(file.type)||file.size>3*1024*1024){el.value='';emit('error','Použijte obrázek JPEG, PNG nebo WebP do 3 MB.');return}emit('update:modelValue',file);emit('update:remove',false)}
function clear(){emit('update:modelValue',null);emit('update:remove',!!props.existing);if(input.value)input.value.value=''}
</script>
<template><div class="question-image"><img v-if="image" :src="image" :alt="label" /><label class="image-picker"><ImagePlus :size="16"/> {{image?'Změnit obrázek':'Přidat obrázek'}}<input ref="input" type="file" accept="image/jpeg,image/png,image/webp" :aria-label="label" @change="select" /></label><button v-if="image" class="image-remove" type="button" @click="clear">odebrat</button></div></template>
