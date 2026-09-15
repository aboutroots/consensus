<script setup lang="ts">
defineProps<{
  sessionName: string;
  poolLabel: string;
}>();
</script>

<template>
  <div
    class="pointer-events-auto flex items-center gap-2 bg-viewer-pill/80 backdrop-blur-md px-3 py-1.5 rounded-full border border-outline-delicate/60 shadow-lg"
  >
    <span class="w-2 h-2 rounded-full bg-primary-container" />
    <span class="font-serif-display italic text-[15px] text-on-surface font-normal tracking-wide">{{ sessionName }}</span>
    <span class="text-outline-variant text-xs">/</span>
    <span class="text-[11px] text-on-surface-variant tracking-wider uppercase font-medium">{{ poolLabel }}</span>
  </div>
</template>
