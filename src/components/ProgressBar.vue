<script setup lang="ts">
defineProps<{
  segments: { percent: number; colorClass: string }[];
}>();
</script>

<template>
  <div class="w-full h-1 bg-surface-container rounded-full overflow-hidden flex">
    <div
      v-for="(segment, index) in segments"
      :key="index"
      class="h-full transition-all duration-300"
      :class="segment.colorClass"
      :style="{ width: `${segment.percent}%` }"
    />
  </div>
</template>
