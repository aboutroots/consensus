<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  camera?: string | null;
  lens?: string | null;
  focalLength?: string | null;
  aperture?: string | null;
  shutter?: string | null;
  iso?: string | null;
}>();

/** Settings after the camera name, in reading order; missing ones are left out. */
const settings = computed(() =>
  [props.lens, props.focalLength, props.aperture, props.shutter, props.iso].filter(Boolean),
);
</script>

<template>
  <div
    v-if="camera || settings.length"
    class="pointer-events-auto flex items-center gap-2 bg-viewer-pill/80 backdrop-blur-md px-3.5 py-1.5 rounded-full border border-outline-delicate/60 shadow-lg text-[14px] text-on-surface-variant"
  >
    <div v-if="camera" class="flex items-center gap-1 text-on-surface font-medium">
      <span class="material-symbols-outlined text-[16px] text-tertiary">photo_camera</span>
      <span class="tracking-tight">{{ camera }}</span>
    </div>
    <template v-for="(setting, index) in settings" :key="index">
      <span v-if="camera || index > 0" class="text-outline-variant">•</span>
      <span>{{ setting }}</span>
    </template>
  </div>
</template>
