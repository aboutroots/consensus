<script setup lang="ts">
import { ref } from "vue";

withDefaults(
  defineProps<{
    title: string;
    statusLabel: string;
    statusTone?: "active" | "draft";
    expanded?: boolean;
  }>(),
  { statusTone: "draft", expanded: false },
);

const emit = defineEmits<{
  toggle: [];
  /** Emitted only after the user confirmed. */
  delete: [];
}>();

const confirmingDelete = ref(false);
</script>

<template>
  <div
    v-if="expanded"
    class="rounded-lg bg-surface-container-low border border-surface-container-high p-1.5 shadow-sm space-y-1"
  >
    <div class="group/header flex items-center justify-between text-on-surface px-1 py-0.5 cursor-pointer" @click="emit('toggle')">
      <div class="flex items-center gap-1.5 truncate">
        <span class="material-symbols-outlined text-[13px] text-primary-container">expand_more</span>
        <span class="material-symbols-outlined text-[14px] text-primary-container">tune</span>
        <span class="font-medium text-[13px] truncate">{{ title }}</span>
      </div>
      <div class="flex items-center gap-1 h-4">
        <button
          class="hidden group-hover/header:flex text-outline hover:text-secondary w-4 h-4 items-center justify-center"
          title="Delete pass"
          @click.stop="confirmingDelete = true"
        >
          <span class="material-symbols-outlined text-[12px] leading-none">delete</span>
        </button>
        <span
          class="text-[10px] text-primary-container bg-primary-container/15 px-1.5 py-0.5 rounded-full font-medium border border-primary-container/20"
        >{{ statusLabel }}</span>
      </div>
    </div>
    <div
      v-if="confirmingDelete"
      class="py-1 px-1.5 rounded-md bg-rejected-container/60 text-[12px] text-on-surface space-y-1"
    >
      <p>Delete “{{ title }}” with its people and decisions?</p>
      <div class="flex gap-2">
        <button class="text-secondary hover:underline" @click="confirmingDelete = false; emit('delete')">Delete</button>
        <button class="text-outline hover:text-on-surface" @click="confirmingDelete = false">Cancel</button>
      </div>
    </div>
    <div class="ml-3 pl-2 border-l border-outline-delicate space-y-0.5">
      <slot />
    </div>
  </div>
  <div
    v-else
    class="rounded-lg border border-panel-border p-1.5 hover:bg-surface-container-low cursor-pointer transition-colors"
    @click="emit('toggle')"
  >
    <div class="flex items-center justify-between text-on-surface-variant">
      <div class="flex items-center gap-1.5 truncate">
        <span class="material-symbols-outlined text-[13px] text-outline">chevron_right</span>
        <span class="material-symbols-outlined text-[14px] text-outline">tune</span>
        <span class="truncate font-normal text-[13px]">{{ title }}</span>
      </div>
      <span class="text-[11px] text-outline font-normal">{{ statusLabel }}</span>
    </div>
  </div>
</template>
