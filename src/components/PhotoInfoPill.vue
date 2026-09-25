<script setup lang="ts">
defineProps<{
  zoomLabel: string;
  zoomIcon: string;
}>();

defineEmits<{
  "toggle-zoom": [];
}>();
</script>

<template>
  <button
    class="pointer-events-auto flex items-center gap-1 bg-viewer-pill/90 backdrop-blur-md px-3 py-1.5 rounded-full border border-outline-variant/80 shadow-xl text-[12px] text-on-surface-variant hover:text-on-surface transition-colors cursor-pointer"
    title="Toggle Fit / 2× (Z). Scroll to zoom, drag to pan."
    @click="$emit('toggle-zoom')"
  >
    <span class="material-symbols-outlined text-[13px] text-primary-container">{{ zoomIcon }}</span>
    <span class="text-[12px]">{{ zoomLabel }}</span>
    <span class="bg-surface-hover px-1 py-0.2 rounded text-[10px] text-outline font-body">Z</span>
  </button>
</template>
