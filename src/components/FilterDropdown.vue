<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from "vue";

const props = defineProps<{
  /** Options in display order; consecutive options sharing a `group` are listed under its heading. */
  options: { label: string; count: number; countClass?: string; group?: string }[];
  modelValue: string;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: string];
}>();

const open = ref(false);
const root = ref<HTMLElement>();
const current = computed(() => props.options.find((option) => option.label === props.modelValue));

function choose(label: string) {
  emit("update:modelValue", label);
  open.value = false;
}

function closeOnOutsideClick(event: MouseEvent) {
  if (!root.value?.contains(event.target as Node)) open.value = false;
}

function closeOnEscape(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.stopPropagation();
    open.value = false;
  }
}

watch(open, (isOpen) => {
  if (isOpen) {
    window.addEventListener("mousedown", closeOnOutsideClick);
    window.addEventListener("keydown", closeOnEscape, true);
  } else {
    window.removeEventListener("mousedown", closeOnOutsideClick);
    window.removeEventListener("keydown", closeOnEscape, true);
  }
});
onBeforeUnmount(() => (open.value = false));
</script>

<template>
  <div ref="root" class="relative">
    <button
      class="flex items-center gap-2 bg-surface-container-low hover:bg-surface-hover pl-3.5 pr-2 py-1 rounded-full border border-surface-container-high text-[14px] text-on-surface transition-colors"
      @click="open = !open"
    >
      <span class="font-medium whitespace-nowrap">{{ current?.label ?? modelValue }}</span>
      <span v-if="current" :class="current.countClass ?? 'text-outline'">{{ current.count.toLocaleString() }}</span>
      <span class="material-symbols-outlined text-[19px] text-outline">{{ open ? "expand_less" : "expand_more" }}</span>
    </button>
    <div
      v-if="open"
      class="absolute left-0 top-full mt-1 z-50 min-w-64 max-h-[60vh] overflow-y-auto py-1 bg-viewer-pill border border-outline-variant rounded-lg shadow-2xl text-[14px]"
    >
      <template v-for="(option, index) in options" :key="option.label">
        <p
          v-if="option.group && option.group !== options[index - 1]?.group"
          class="px-3 pt-2 pb-1 text-[12px] uppercase tracking-wider text-outline"
        >{{ option.group }}</p>
        <button
          class="w-full flex items-center justify-between gap-4 px-3 py-1.5 text-left hover:bg-surface-hover"
          :class="option.label === modelValue ? 'text-on-surface font-medium bg-selected' : 'text-on-surface-variant'"
          @click="choose(option.label)"
        >
          <span class="whitespace-nowrap">{{ option.label }}</span>
          <span :class="option.countClass ?? 'text-outline'">{{ option.count.toLocaleString() }}</span>
        </button>
      </template>
    </div>
  </div>
</template>
