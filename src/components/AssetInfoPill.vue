<script setup lang="ts">
import ConsensusBadge from "@/components/ConsensusBadge.vue";
import DecisionChip from "@/components/DecisionChip.vue";

withDefaults(
  defineProps<{
    filename: string;
    indexLabel: string;
    decisions: { name: string; decision: string; tone?: "primary" | "secondary" }[];
    isConsensus?: boolean;
    zoomLabel: string;
    zoomIcon: string;
  }>(),
  { isConsensus: true },
);

defineEmits<{
  "toggle-zoom": [];
}>();
</script>

<template>
  <div class="pointer-events-auto flex flex-col items-center gap-1">
    <div
      class="bg-viewer-pill/90 backdrop-blur-md px-4 py-1.5 rounded-full border border-outline-variant/80 shadow-xl flex items-center gap-3"
    >
      <div class="flex items-center gap-1.5 text-[13px] text-on-surface">
        <span class="font-serif-display italic font-medium text-on-surface tracking-wide text-[14px]">{{ filename }}</span>
        <span class="text-outline text-[11px] ml-0.5 font-body">{{ indexLabel }}</span>
      </div>
      <div class="h-3 w-[1px] bg-outline-variant" />
      <div class="flex items-center gap-1.5">
        <DecisionChip
          v-for="d in decisions"
          :key="d.name"
          :name="d.name"
          :decision="d.decision"
          :tone="d.tone"
        />
        <ConsensusBadge v-if="isConsensus" />
      </div>
      <div class="h-3 w-[1px] bg-outline-variant" />
      <button
        class="flex items-center gap-1 text-[11px] text-on-surface-variant hover:text-on-surface transition-colors cursor-pointer"
        title="Press Z to Toggle 100% Pixel Peep"
        @click="$emit('toggle-zoom')"
      >
        <span class="material-symbols-outlined text-[13px] text-primary-container">{{ zoomIcon }}</span>
        <span class="text-[11px]">{{ zoomLabel }}</span>
        <span class="bg-surface-hover px-1 py-0.2 rounded text-[9px] text-outline font-body">Z</span>
      </button>
    </div>
  </div>
</template>
