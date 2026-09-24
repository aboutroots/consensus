<script setup lang="ts">
import DecisionButton from "@/components/DecisionButton.vue";
import NavButton from "@/components/NavButton.vue";

defineProps<{
  hints: { keys: string[]; label: string }[];
  /** Shows Keep, Reject and Clear; without it only navigation is offered. */
  canDecide: boolean;
}>();

defineEmits<{
  keep: [];
  reject: [];
  clear: [];
  previous: [];
  next: [];
}>();
</script>

<template>
  <div
    class="pointer-events-auto bg-viewer-pill/90 backdrop-blur-xl px-5 py-2 rounded-2xl border border-outline-delicate/70 shadow-2xl flex flex-col items-center gap-1.5"
  >
    <div class="flex items-center gap-3">
      <template v-if="canDecide">
        <DecisionButton variant="reject" label="Reject" hotkey="2" title="Reject (2)" @click="$emit('reject')" />
        <DecisionButton variant="keep" label="Keep" hotkey="1" title="Keep (1)" @click="$emit('keep')" />
        <NavButton icon="backspace" title="Clear decision (0)" @click="$emit('clear')" />
        <div class="h-6 w-[1px] bg-outline-variant mx-0.5" />
      </template>
      <div class="flex items-center gap-1">
        <NavButton icon="chevron_left" title="Previous photo (Left Arrow)" @click="$emit('previous')" />
        <NavButton icon="chevron_right" title="Next photo (Right Arrow)" @click="$emit('next')" />
      </div>
    </div>
    <div class="flex items-center gap-2 text-[11px] text-outline">
      <template v-for="(hint, index) in hints" :key="hint.label">
        <span v-if="index > 0">•</span>
        <span class="flex items-center gap-1">
          <kbd v-for="key in hint.keys" :key="key" class="bg-surface-container px-1 py-0.2 rounded text-on-surface-variant text-[10px]">{{ key }}</kbd>
          {{ hint.label }}
        </span>
      </template>
    </div>
  </div>
</template>
