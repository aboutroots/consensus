<script setup lang="ts">
import DecisionButton from "@/components/DecisionButton.vue";
import type { DecisionState } from "@/domain/decision";

defineProps<{
  /** The shown Photo's state, highlighted on the matching button. */
  status?: DecisionState;
}>();

defineEmits<{
  keep: [];
  reject: [];
  clear: [];
}>();
</script>

<template>
  <div
    class="pointer-events-auto bg-viewer-pill/90 backdrop-blur-xl p-2 rounded-2xl border border-outline-delicate/70 shadow-2xl flex flex-col items-stretch gap-1.5"
  >
    <DecisionButton variant="keep" label="Keep" hotkey="1" title="Keep (1)" :active="status === 'kept'" @click="$emit('keep')" />
    <DecisionButton
      variant="reject"
      label="Reject"
      hotkey="2"
      title="Reject (2)"
      :active="status === 'rejected'"
      @click="$emit('reject')"
    />
    <button
      class="flex items-center justify-between gap-2 h-8 px-4 rounded-xl border border-outline-delicate bg-surface-container text-on-surface-variant hover:bg-surface-hover hover:text-on-surface transition-colors"
      title="Clear decision (0)"
      @click="$emit('clear')"
    >
      <span class="flex items-center gap-2">
        <span class="material-symbols-outlined text-[16px]">backspace</span>
        <span class="font-serif-display text-[18px]">Clear</span>
      </span>
      <kbd class="text-[12px] bg-surface-container-low px-1.5 py-0.5 rounded-md text-outline font-body">0</kbd>
    </button>
  </div>
</template>
