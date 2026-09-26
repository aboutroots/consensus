<script setup lang="ts">
import type { ExportFormat } from "@/api/exports";

defineProps<{
  /** How many Photos are selected; actions other than Select all need at least one. */
  selectedCount: number;
}>();

defineEmits<{
  "select-all": [];
  "create-pass": [event: MouseEvent];
  "add-to-pass": [event: MouseEvent];
  export: [format: ExportFormat];
}>();
</script>

<template>
  <div
    class="flex items-center gap-1 px-1.5 py-1 bg-viewer-pill border border-outline-variant rounded-xl shadow-2xl text-[16px] text-on-surface"
  >
    <button class="flex items-center gap-1.5 px-2.5 py-1 rounded-lg hover:bg-surface-hover" @click="$emit('select-all')">
      <span class="material-symbols-outlined text-[18px] text-outline">select_all</span>
      Select all
    </button>
    <span class="px-1.5 text-[14px] text-outline">{{ selectedCount }} selected</span>
    <div class="h-5 w-[1px] bg-outline-variant mx-0.5" />
    <button
      class="flex items-center gap-1.5 px-2.5 py-1 rounded-lg hover:bg-surface-hover disabled:opacity-40 disabled:hover:bg-transparent"
      :disabled="!selectedCount"
      @click="$emit('create-pass', $event)"
    >
      <span class="material-symbols-outlined text-[18px] text-primary-container">add_circle</span>
      Create pass
    </button>
    <button
      class="flex items-center gap-1.5 px-2.5 py-1 rounded-lg hover:bg-surface-hover disabled:opacity-40 disabled:hover:bg-transparent"
      :disabled="!selectedCount"
      @click="$emit('add-to-pass', $event)"
    >
      <span class="material-symbols-outlined text-[18px] text-primary-container">playlist_add</span>
      Add to pass
    </button>
    <button
      class="flex items-center gap-1.5 px-2.5 py-1 rounded-lg hover:bg-surface-hover disabled:opacity-40 disabled:hover:bg-transparent"
      :disabled="!selectedCount"
      @click="$emit('export', 'raw')"
    >
      <span class="material-symbols-outlined text-[18px] text-tertiary">file_copy</span>
      Export RAW
    </button>
    <button
      class="flex items-center gap-1.5 px-2.5 py-1 rounded-lg hover:bg-surface-hover disabled:opacity-40 disabled:hover:bg-transparent"
      :disabled="!selectedCount"
      @click="$emit('export', 'jpg')"
    >
      <span class="material-symbols-outlined text-[18px] text-tertiary">image</span>
      Export JPG
    </button>
  </div>
</template>
