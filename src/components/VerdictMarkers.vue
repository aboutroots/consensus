<script setup lang="ts">
import type { VerdictMarker } from "@/composables/usePhotoCards";

defineProps<{
  markers: VerdictMarker[];
  /** Adds each Participant's full name next to their chip. */
  labelled?: boolean;
  /** Makes each chip a button that asks to change that Participant's verdict. */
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
      class="flex items-center gap-1.5"
      :class="editable ? 'rounded-md hover:ring-2 hover:ring-on-surface/50 cursor-pointer' : ''"
      :title="`${marker.name}: ${marker.verdict ? verdictText[marker.verdict] : 'undecided'}${editable ? ' (click to change)' : ''}`"
      @click.stop="editable && $emit('cycle', marker.participantId)"
      @dblclick.stop
    >
      <span
        class="flex items-center justify-center min-w-5 h-5 px-1 rounded-md text-[12px] font-semibold leading-none"
        :class="
          marker.verdict === 'kept'
            ? 'bg-primary-container text-on-primary'
            : marker.verdict === 'rejected'
              ? 'bg-reject text-background'
              : 'border border-outline/70 text-outline'
        "
      >{{ marker.initials }}</span>
      <span v-if="labelled" class="text-[13px] text-on-surface-variant">{{ marker.name }}</span>
    </component>
  </div>
</template>
