<script setup lang="ts">
defineProps<{
  modelValue: "sm" | "md" | "lg";
}>();

defineEmits<{
  "update:modelValue": [value: "sm" | "md" | "lg"];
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
  </div>
</template>
