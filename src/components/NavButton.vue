<script setup lang="ts">
defineProps<{
  icon: string;
  title: string;
}>();

defineEmits<{
  click: [];
}>();
</script>

<template>
  <button
    class="w-8 h-8 flex items-center justify-center bg-surface-container hover:bg-surface-hover text-on-surface-variant hover:text-on-surface rounded-lg transition-colors border border-outline-delicate"
    :title="title"
    @click="$emit('click')"
  >
    <span class="material-symbols-outlined text-[17px]">{{ icon }}</span>
  </button>
</template>
