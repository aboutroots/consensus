<script setup lang="ts">
defineProps<{
  reviewed: number;
  total: number;
  chips: { label: string; count: number; textClass: string; dotClass: string }[];
}>();
</script>

<template>
  <div class="flex items-center gap-2 text-[13px]">
    <span class="text-on-surface font-medium">
      {{ reviewed.toLocaleString() }}
      <span class="font-normal text-on-surface-variant">of {{ total.toLocaleString() }} photos reviewed</span>
    </span>
    <template v-for="chip in chips" :key="chip.label">
      <span class="text-outline-variant">•</span>
      <span class="font-medium flex items-center gap-1.5" :class="chip.textClass">
        <span class="w-1.5 h-1.5 rounded-full" :class="chip.dotClass" />
        {{ chip.count }} {{ chip.label }}
      </span>
    </template>
  </div>
</template>
