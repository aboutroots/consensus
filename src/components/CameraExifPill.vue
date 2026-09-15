<script setup lang="ts">
defineProps<{
  camera: string;
  focalLength: string;
  aperture: string;
  shutter: string;
  iso: string;
}>();

defineEmits<{
  "toggle-details": [];
}>();
</script>

<template>
  <div
    class="pointer-events-auto flex items-center gap-2 bg-viewer-pill/80 backdrop-blur-md px-3.5 py-1.5 rounded-full border border-outline-delicate/60 shadow-lg text-[11px] text-on-surface-variant"
  >
    <div class="flex items-center gap-1 text-on-surface font-medium">
      <span class="material-symbols-outlined text-[13px] text-tertiary">photo_camera</span>
      <span class="tracking-tight">{{ camera }}</span>
    </div>
    <span class="text-outline-variant">•</span>
    <span>{{ focalLength }}</span>
    <span class="text-outline-variant">•</span>
    <span class="text-on-surface">{{ aperture }}</span>
    <span class="text-outline-variant">•</span>
    <span>{{ shutter }}</span>
    <span class="text-outline-variant">•</span>
    <span class="text-primary-container font-medium">{{ iso }}</span>
    <button
      class="ml-0.5 text-outline hover:text-on-surface transition-colors"
      title="Toggle EXIF Details"
      @click="$emit('toggle-details')"
    >
      <span class="material-symbols-outlined text-[13px]">bar_chart</span>
    </button>
  </div>
</template>
