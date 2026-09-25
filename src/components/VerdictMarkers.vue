<script setup lang="ts">
import type { VerdictMarker } from "@/composables/usePhotoCards";

defineProps<{
  markers: VerdictMarker[];
  /** Adds each Participant's name next to their mark. */
  labelled?: boolean;
  /** Makes each mark a button that asks to change that Participant's verdict. */
  editable?: boolean;
}>();

defineEmits<{ cycle: [participantId: number] }>();

const verdictText = { kept: "kept", rejected: "rejected" } as const;
</script>

<template>
  <div class="flex items-center gap-1">
    <component
      :is="editable ? 'button' : 'span'"
      v-for="marker in markers"
      :key="marker.participantId"
      class="flex items-center gap-1"
      :class="editable ? 'rounded-full hover:ring-2 hover:ring-on-surface/40 cursor-pointer' : ''"
      :title="`${marker.name}: ${marker.verdict ? verdictText[marker.verdict] : 'undecided'}${editable ? ' (click to change)' : ''}`"
      @click.stop="editable && $emit('cycle', marker.participantId)"
      @dblclick.stop
    >
      <span
        class="flex items-center justify-center w-3.5 h-3.5 rounded-full"
        :class="[
          marker.colorClass,
          marker.verdict === 'kept' ? '' : marker.verdict === 'rejected' ? 'opacity-45' : 'opacity-20',
        ]"
      >
        <span class="material-symbols-outlined text-[11px] font-bold text-background">
          {{ marker.verdict === "kept" ? "check" : marker.verdict === "rejected" ? "close" : "" }}
        </span>
      </span>
      <span v-if="labelled" class="text-[14px] text-on-surface-variant">{{ marker.name }}</span>
    </component>
  </div>
</template>
