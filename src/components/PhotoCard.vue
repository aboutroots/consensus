<script setup lang="ts">
import type { VerdictMarker } from "@/composables/usePhotoCards";
import type { DecisionState } from "@/domain/decision";
import VerdictMarkers from "@/components/VerdictMarkers.vue";
defineProps<{
  /** Thumbnail URL; a neutral placeholder is shown while it is missing. */
  src?: string;
  alt: string;
  filename: string;
  index: string;
  status: DecisionState;
  /** Marks the card as the Photo currently shown elsewhere (e.g. in the viewer). */
  current?: boolean;
  /** Part of the gallery's Selection; unrelated to any Decision. */
  selected?: boolean;
  /** Other Participants' verdicts, drawn in the top-right corner. */
  markers?: VerdictMarker[];
  /** Lets a click on a marker ask to change that Participant's verdict. */
  markersEditable?: boolean;
}>();

defineEmits<{ "cycle-verdict": [participantId: number] }>();
</script>

<template>
  <div
    class="group relative aspect-[3/2] bg-surface-container rounded-lg overflow-hidden cursor-pointer transition-all"
    :class="{
      'outline-2 outline-offset-2 outline-on-surface': current,
      'outline-2 outline-offset-2 outline-tertiary': selected,
      'ring-2 ring-primary-container/80 shadow-md': status === 'kept',
      'bg-surface-container-low opacity-40 hover:opacity-75': status === 'rejected',
      'border border-outline-delicate hover:border-primary-container/50 shadow-sm': status === 'undecided',
    }"
  >
    <div v-if="!src" class="w-full h-full flex items-center justify-center text-outline-variant">
      <span class="material-symbols-outlined text-[24px]">image</span>
    </div>
    <img
      v-else
      :src="src"
      :alt="alt"
      class="w-full h-full object-cover transition-transform duration-300"
      :class="status === 'rejected' ? 'grayscale contrast-90' : 'group-hover:scale-105'"
    />

    <div class="absolute top-1.5 inset-x-1.5 flex items-center justify-between gap-1">
      <span
        v-if="status === 'kept'"
        class="shrink-0 px-2 py-0.5 rounded-full bg-kept-container/90 border border-primary-container/40 backdrop-blur-md text-primary text-[14px] font-medium flex items-center gap-1 shadow-sm"
      >
        <span class="material-symbols-outlined text-[14px]">check</span>{{ index }}
      </span>
      <span
        v-else-if="status === 'rejected'"
        class="shrink-0 px-2 py-0.5 rounded-full bg-rejected-container/90 border border-secondary/20 text-secondary text-[13px] flex items-center gap-1 backdrop-blur-sm font-normal"
      >
        <span class="material-symbols-outlined text-[13px]">close</span>{{ index }}
      </span>
      <span
        v-else
        class="shrink-0 px-2 py-0.5 rounded-full bg-background/80 backdrop-blur-md text-[13px] text-on-surface-variant font-normal"
      >{{ index }}</span>
      <div
        v-if="markers?.length"
        class="min-w-0 overflow-hidden shrink px-1.5 py-1 rounded-full bg-background/75 backdrop-blur-md"
      >
        <VerdictMarkers :markers="markers" :editable="markersEditable" @cycle="$emit('cycle-verdict', $event)" />
      </div>
    </div>

    <div v-if="selected" class="absolute inset-0 bg-tertiary/15 pointer-events-none" />


    <div
      class="absolute bottom-0 inset-x-0 p-2"
      :class="
        status === 'rejected'
          ? 'bg-panel/85 !p-1.5'
          : 'bg-gradient-to-t from-background/95 via-background/60 to-transparent'
      "
    >
      <span
        class="truncate block"
        :class="status === 'rejected' ? 'text-[13px] text-outline' : 'text-[14px] text-on-surface font-normal'"
      >{{ filename }}</span>
    </div>
  </div>
</template>
