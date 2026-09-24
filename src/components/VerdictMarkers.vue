<script setup lang="ts">
import type { VerdictMarker } from "@/composables/usePhotoCards";

defineProps<{
  markers: VerdictMarker[];
  /** Adds each Participant's name next to their mark. */
  labelled?: boolean;
}>();

const verdictText = { kept: "kept", rejected: "rejected" } as const;
</script>

<template>
  <div class="flex items-center gap-1.5">
    <span
      v-for="marker in markers"
      :key="marker.participantId"
      class="flex items-center gap-1"
      :title="`${marker.name}: ${marker.verdict ? verdictText[marker.verdict] : 'undecided'}`"
    >
      <span
        class="flex items-center justify-center w-3 h-3 rounded-full"
        :class="[
          marker.colorClass,
          marker.verdict === 'kept' ? '' : marker.verdict === 'rejected' ? 'opacity-45' : 'opacity-20',
        ]"
      >
        <span class="material-symbols-outlined text-[9px] font-bold text-background">
          {{ marker.verdict === "kept" ? "check" : marker.verdict === "rejected" ? "close" : "" }}
        </span>
      </span>
      <span v-if="labelled" class="text-[11px] text-on-surface-variant">{{ marker.name }}</span>
    </span>
  </div>
</template>
