<script setup lang="ts">
defineProps<{
  /** Which way the arrow points: "up" hides/reveals something above, "down" something below. */
  direction: "up" | "down";
  title: string;
}>();

defineEmits<{ click: [] }>();
</script>

<template>
  <button
    class="flex items-center justify-center w-10 h-5 rounded-full bg-viewer-pill/90 border border-outline-delicate text-outline hover:text-on-surface hover:bg-surface-hover shadow-lg backdrop-blur-md transition-colors"
    :title="title"
    @click="$emit('click')"
  >
    <span class="material-symbols-outlined text-[19px] leading-none">{{ direction === "up" ? "expand_less" : "expand_more" }}</span>
  </button>
</template>
