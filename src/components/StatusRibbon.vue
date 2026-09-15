<script setup lang="ts">
withDefaults(
  defineProps<{
    label: string;
    icon?: string;
  }>(),
  { icon: "check_circle" },
);
</script>

<template>
  <div
    class="absolute top-16 right-8 bg-consensus-bg/90 text-consensus-text border border-consensus-border px-3.5 py-1 rounded-full shadow-xl flex items-center gap-1.5 text-[13px] font-medium tracking-wide transition-all duration-150"
  >
    <span class="material-symbols-outlined text-[15px] text-primary-container">{{ icon }}</span>
    <span class="font-serif-display italic text-[14px]">{{ label }}</span>
  </div>
</template>
