<script setup lang="ts">
defineProps<{
  tabs: { label: string; count: number; countClass?: string }[];
  modelValue: string;
}>();

defineEmits<{
  "update:modelValue": [value: string];
}>();
</script>

<template>
  <div
    class="flex items-center min-w-0 overflow-x-auto bg-surface-container-low p-0.5 rounded-full border border-surface-container-high gap-1 [scrollbar-width:none]"
  >
    <button
      v-for="tab in tabs"
      :key="tab.label"
      class="shrink-0 whitespace-nowrap px-3 py-1 rounded-full text-[14px] transition-all"
      :class="
        modelValue === tab.label
          ? 'bg-chip text-on-surface font-medium shadow-sm'
          : 'text-on-surface-variant hover:bg-surface-hover hover:text-on-surface'
      "
      @click="$emit('update:modelValue', tab.label)"
    >
      {{ tab.label }}
      <span class="ml-1" :class="tab.countClass ?? 'text-outline font-normal'">{{ tab.count.toLocaleString() }}</span>
    </button>
  </div>
</template>
