<script setup lang="ts">
withDefaults(
  defineProps<{
    title: string;
    badge?: string;
  }>(),
  { badge: undefined },
);
</script>

<template>
  <div class="flex items-center gap-1.5">
    <span class="material-symbols-outlined text-[17px] text-primary font-normal">filter_vintage</span>
    <span class="font-serif-display text-[16px] italic text-on-surface tracking-normal font-normal">{{ title }}</span>
    <span
      v-if="badge"
      class="font-label text-[11px] uppercase tracking-widest text-primary-container ml-1 px-1.5 py-0.5 rounded-full bg-primary-container/10 border border-primary-container/20"
    >{{ badge }}</span>
  </div>
</template>
