<script setup lang="ts">
withDefaults(
  defineProps<{
    title: string;
    statusLabel: string;
    statusTone?: "active" | "draft";
    expanded?: boolean;
  }>(),
  { statusTone: "draft", expanded: false },
);

defineEmits<{ toggle: [] }>();
</script>

<template>
  <div
    v-if="expanded"
    class="rounded-lg bg-surface-container-low border border-surface-container-high p-1.5 shadow-sm space-y-1"
  >
    <div class="flex items-center justify-between text-on-surface px-1 py-0.5 cursor-pointer" @click="$emit('toggle')">
      <div class="flex items-center gap-1.5 truncate">
        <span class="material-symbols-outlined text-[13px] text-primary-container">expand_more</span>
        <span class="material-symbols-outlined text-[14px] text-primary-container">tune</span>
        <span class="font-medium text-[12px] truncate">{{ title }}</span>
      </div>
      <span
        class="text-[9px] text-primary-container bg-primary-container/15 px-1.5 py-0.5 rounded-full font-medium border border-primary-container/20"
      >{{ statusLabel }}</span>
    </div>
    <div class="ml-3 pl-2 border-l border-outline-delicate space-y-0.5">
      <slot />
    </div>
  </div>
  <div
    v-else
    class="rounded-lg border border-panel-border p-1.5 hover:bg-surface-container-low cursor-pointer transition-colors"
    @click="$emit('toggle')"
  >
    <div class="flex items-center justify-between text-on-surface-variant">
      <div class="flex items-center gap-1.5 truncate">
        <span class="material-symbols-outlined text-[13px] text-outline">chevron_right</span>
        <span class="material-symbols-outlined text-[14px] text-outline">tune</span>
        <span class="truncate font-light text-[12px]">{{ title }}</span>
      </div>
      <span class="text-[10px] text-outline font-light">{{ statusLabel }}</span>
    </div>
  </div>
</template>
