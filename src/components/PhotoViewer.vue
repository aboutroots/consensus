<script setup lang="ts">
import type { PhotoMetadata } from "@/api/images";
import type { PhotoCardData, VerdictMarker } from "@/composables/usePhotoCards";
import VerdictMarkers from "@/components/VerdictMarkers.vue";
import { ref } from "vue";
import PhotoInfoPill from "@/components/PhotoInfoPill.vue";
import CameraExifPill from "@/components/CameraExifPill.vue";
import Filmstrip from "@/components/Filmstrip.vue";
import StatusRibbon from "@/components/StatusRibbon.vue";
import ViewerActionBar from "@/components/ViewerActionBar.vue";

defineProps<{
  imageSrc?: string;
  imageAlt: string;
  metadata?: PhotoMetadata;
  /** Short decision label shown over the image; hidden when absent. */
  statusLabel?: string;
  /** Other Participants' verdicts on the shown Photo, with names; hidden when empty. */
  markers?: VerdictMarker[];
  hints: { keys: string[]; label: string }[];
  canDecide: boolean;
  currentId: number;
  photos: PhotoCardData[];
}>();

defineEmits<{
  keep: [];
  reject: [];
  clear: [];
  previous: [];
  next: [];
  open: [photoId: number];
}>();

const zoomed = ref(false);

function toggleZoom() {
  zoomed.value = !zoomed.value;
}
</script>

<template>
  <section
    class="relative w-full flex-1 min-h-0 overflow-hidden select-none bg-main flex flex-col justify-between"
  >
    <header class="relative z-30 w-full px-5 pt-4 flex items-start justify-between pointer-events-none">
      <PhotoInfoPill
        :zoom-label="zoomed ? '1:1' : 'Fit'"
        :zoom-icon="zoomed ? 'zoom_in' : 'fit_screen'"
        @toggle-zoom="toggleZoom"
      />
      <div
        v-if="markers?.length"
        class="pointer-events-auto bg-viewer-pill/85 backdrop-blur-md px-3 py-1.5 rounded-full border border-outline-delicate/60 shadow-lg"
      >
        <VerdictMarkers :markers="markers" labelled />
      </div>
      <CameraExifPill
        :camera="metadata?.camera"
        :lens="metadata?.lens"
        :focal-length="metadata?.focalLength"
        :aperture="metadata?.aperture"
        :shutter="metadata?.shutter"
        :iso="metadata?.iso"
      />
    </header>

    <div class="absolute inset-0 z-0 flex items-center justify-center overflow-hidden bg-main">
      <div class="relative w-full h-full flex items-center justify-center transition-transform duration-200 ease-out cursor-crosshair">
        <img
          v-if="imageSrc"
          :src="imageSrc"
          :alt="imageAlt"
          class="max-w-full max-h-full object-contain pointer-events-none transition-all duration-300 rounded-sm shadow-2xl shadow-black/60"
        />
        <div class="absolute inset-0 pointer-events-none bg-[radial-gradient(circle_at_center,transparent_65%,rgba(21,20,23,0.65)_100%)]" />
        <StatusRibbon v-if="statusLabel" :label="statusLabel" />
      </div>
    </div>

    <footer class="relative z-30 w-full flex flex-col items-center gap-2 pb-3 px-5 pointer-events-none">
      <ViewerActionBar
        :hints="hints"
        :can-decide="canDecide"
        @keep="$emit('keep')"
        @reject="$emit('reject')"
        @clear="$emit('clear')"
        @previous="$emit('previous')"
        @next="$emit('next')"
      />
      <Filmstrip :photos="photos" :current-id="currentId" @open="$emit('open', $event)" />
    </footer>
  </section>
</template>
