<script setup lang="ts">
defineProps<{
  modelValue: "sm" | "md" | "lg";
  /** In the single-photo viewer the grid sizes are hidden and the button leads back to the gallery. */
  inViewer?: boolean;
}>();

defineEmits<{
  "update:modelValue": [value: "sm" | "md" | "lg"];
  "switch-view": [];
}>();

const sizes: { value: "sm" | "md" | "lg"; label: string }[] = [
  { value: "sm", label: "S" },
  { value: "md", label: "M" },
  { value: "lg", label: "L" },
];
</script>

<template>
  <div class="flex items-center bg-surface-container-low p-0.5 rounded-full border border-surface-container-high">
    <template v-if="!inViewer">
      <button
        v-for="size in sizes"
        :key="size.value"
        class="w-6 h-5 rounded-full text-[14px] transition-colors"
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
    </template>
    <button
      class="flex items-center gap-1 h-5 px-2 rounded-full text-[14px] text-on-surface-variant hover:bg-surface-hover hover:text-on-surface transition-colors"
      :title="inViewer ? 'Back to the gallery (Esc)' : 'Open the single-photo viewer'"
      @click="$emit('switch-view')"
    >
      <span class="material-symbols-outlined text-[16px]">{{ inViewer ? "grid_view" : "fit_screen" }}</span>
      {{ inViewer ? "Gallery" : "Full Preview" }}
    </button>
  </div>
</template>
