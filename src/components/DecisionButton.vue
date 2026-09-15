<script setup lang="ts">
withDefaults(
  defineProps<{
    label: string;
    hotkey: string;
    variant?: "keep" | "reject";
    title?: string;
  }>(),
  { variant: "keep", title: undefined },
);

defineEmits<{
  click: [];
}>();
</script>

<template>
  <button
    v-if="variant === 'keep'"
    class="group relative flex items-center gap-2 h-9 px-5 bg-primary-container hover:bg-primary rounded-xl shadow-md shadow-primary-container/15 transition-all active:scale-95 font-medium border border-primary/50"
    :title="title"
    @click="$emit('click')"
  >
    <div class="w-4 h-4 rounded-full bg-on-primary flex items-center justify-center">
      <span class="material-symbols-outlined text-[12px] text-primary-container">check</span>
    </div>
    <span class="font-serif-display text-[15px] tracking-normal text-on-primary font-medium">{{ label }}</span>
    <kbd class="text-[10px] bg-on-primary/20 px-1.5 py-0.5 rounded-md text-on-primary font-body font-semibold">{{ hotkey }}</kbd>
  </button>
  <button
    v-else
    class="group relative flex items-center gap-2 h-9 px-4 bg-reject-bg hover:bg-reject-bg-hover text-on-surface-variant hover:text-reject-text-hover border border-reject-border hover:border-reject-border-hover rounded-xl transition-all active:scale-95 shadow-sm"
    :title="title"
    @click="$emit('click')"
  >
    <div class="w-4 h-4 rounded-full bg-secondary-container flex items-center justify-center group-hover:bg-reject transition-colors">
      <span class="material-symbols-outlined text-[12px] text-on-secondary-container group-hover:text-secondary-container">close</span>
    </div>
    <span class="font-serif-display text-[15px] tracking-normal font-normal">{{ label }}</span>
    <kbd class="text-[10px] bg-surface-container-low px-1.5 py-0.5 rounded-md text-outline group-hover:text-on-surface transition-colors font-body">{{ hotkey }}</kbd>
  </button>
</template>
