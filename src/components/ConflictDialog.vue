<script setup lang="ts">
import { ref } from "vue";
import { useExportsStore, type ConflictChoice } from "@/stores/exports";

const exports = useExportsStore();
const applyToRest = ref(false);

const choices: { value: ConflictChoice; label: string }[] = [
  { value: "overwrite", label: "Overwrite" },
  { value: "skip", label: "Skip" },
  { value: "keep-both", label: "Keep both" },
];

function answer(choice: ConflictChoice) {
  exports.conflict?.answer(choice, applyToRest.value);
  applyToRest.value = false;
}
</script>

<template>
  <div v-if="exports.conflict" class="fixed inset-0 z-[70] flex items-center justify-center bg-background/60">
    <div class="w-[26rem] p-4 space-y-3 bg-viewer-pill border border-outline-variant rounded-xl shadow-2xl text-[16px] text-on-surface">
      <p class="font-medium">A file with this name already exists</p>
      <p class="text-on-surface-variant break-all">{{ exports.conflict.path }}</p>
      <label class="flex items-center gap-2 text-on-surface-variant">
        <input v-model="applyToRest" type="checkbox" />
        Apply to all remaining clashes
      </label>
      <div class="flex justify-end gap-2">
        <button
          v-for="choice in choices"
          :key="choice.value"
          class="px-3 py-1 rounded-lg border border-outline-delicate bg-surface-container hover:bg-surface-hover"
          @click="answer(choice.value)"
        >
          {{ choice.label }}
        </button>
      </div>
    </div>
  </div>
</template>
