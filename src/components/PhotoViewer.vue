<script setup lang="ts">
import { ref } from "vue";
import AssetInfoPill from "@/components/AssetInfoPill.vue";
import CameraExifPill from "@/components/CameraExifPill.vue";
import Filmstrip from "@/components/Filmstrip.vue";
import SessionPill from "@/components/SessionPill.vue";
import StatusRibbon from "@/components/StatusRibbon.vue";
import ViewerActionBar from "@/components/ViewerActionBar.vue";

const props = defineProps<{
  sessionName: string;
  poolLabel: string;
  filename: string;
  indexLabel: string;
  decisions: { name: string; decision: string; tone?: "primary" | "secondary" }[];
  imageSrc: string;
  imageAlt: string;
  camera: string;
  focalLength: string;
  aperture: string;
  shutter: string;
  iso: string;
  statusLabel: string;
  hints: { keys: string[]; label: string }[];
  thumbnails: {
    src: string;
    alt: string;
    number: number;
    state: "keep" | "maybe" | "reject" | "pending";
  }[];
  activeNumber: number;
}>();

defineEmits<{
  keep: [];
  reject: [];
  previous: [];
  next: [];
  select: [number: number];
}>();

const zoomed = ref(false);

function toggleZoom() {
  zoomed.value = !zoomed.value;
}
</script>

<template>
  <section
    class="relative w-full h-[calc(100vh-2.25rem)] overflow-hidden select-none bg-main flex flex-col justify-between"
  >
    <header class="relative z-30 w-full px-5 pt-4 flex items-start justify-between pointer-events-none">
      <SessionPill :session-name="sessionName" :pool-label="poolLabel" />
      <AssetInfoPill
        :filename="filename"
        :index-label="indexLabel"
        :decisions="decisions"
        :zoom-label="zoomed ? '1:1' : 'Fit'"
        :zoom-icon="zoomed ? 'zoom_in' : 'fit_screen'"
        @toggle-zoom="toggleZoom"
      />
      <CameraExifPill :camera="camera" :focal-length="focalLength" :aperture="aperture" :shutter="shutter" :iso="iso" />
    </header>

    <div class="absolute inset-0 z-0 flex items-center justify-center overflow-hidden bg-main">
      <div class="relative w-full h-full flex items-center justify-center transition-transform duration-200 ease-out cursor-crosshair">
        <img
          :src="imageSrc"
          :alt="imageAlt"
          class="max-w-full max-h-full object-contain pointer-events-none transition-all duration-300 rounded-sm shadow-2xl shadow-black/60"
        />
        <div class="absolute inset-0 pointer-events-none bg-[radial-gradient(circle_at_center,transparent_65%,rgba(21,20,23,0.65)_100%)]" />
        <StatusRibbon :label="statusLabel" />
      </div>
    </div>

    <footer class="relative z-30 w-full flex flex-col items-center gap-2 pb-3 px-5 pointer-events-none">
      <ViewerActionBar
        :hints="hints"
        @keep="$emit('keep')"
        @reject="$emit('reject')"
        @previous="$emit('previous')"
        @next="$emit('next')"
      />
      <Filmstrip :thumbnails="thumbnails" :active-number="activeNumber" @select="(n: number) => $emit('select', n)" />
    </footer>
  </section>
</template>
