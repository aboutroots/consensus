<script setup lang="ts">
defineProps<{
  modelValue: "sm" | "md" | "lg";
}>();

defineEmits<{
  "update:modelValue": [value: "sm" | "md" | "lg"];
  "full-preview": [];
}>();

const sizes: { value: "sm" | "md" | "lg"; label: string }[] = [
  { value: "sm", label: "S" },
  { value: "md", label: "M" },
  { value: "lg", label: "L" },
];
</script>

<template>
  <div class="flex items-center bg-surface-container-low p-0.5 rounded-full border border-surface-container-high">
    <button
      v-for="size in sizes"
      :key="size.value"
      class="w-6 h-5 rounded-full text-[11px] transition-colors"
      :class="
        modelValue === size.value
          ? 'bg-chip text-on-surface font-medium'
          : 'text-on-surface-variant hover:text-on-surface'
      "
      @click="$emit('update:modelValue', size.value)"
    >
      {{ size.label }}
    </button>
    <div class="h-3.5 w-[1px] bg-outline-variant mx-0.5" />
    <button
      class="flex items-center gap-1 h-5 px-2 rounded-full text-[11px] text-on-surface-variant hover:bg-surface-hover hover:text-on-surface transition-colors"
      title="Open full-screen preview"
      @click="$emit('full-preview')"
    >
      <span class="material-symbols-outlined text-[13px]">fit_screen</span>
      Full Preview
    </button>
  </div>
</template>
