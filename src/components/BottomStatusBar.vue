<script setup lang="ts">
import { computed } from "vue";
import ShortcutHint from "@/components/ShortcutHint.vue";
import { useImagesStore } from "@/stores/images";

const images = useImagesStore();

const status = computed(() => {
  const progress = images.progress;
  return progress ? `Preparing previews ${progress.done} / ${progress.total}` : "Ready";
});
</script>

<template>
  <div
    class="fixed bottom-0 right-0 z-40 h-8 bg-panel/95 backdrop-blur-md border-t border-divider px-space-lg flex items-center justify-between left-72"
  >
    <div class="flex items-center gap-space-md min-w-0 text-[11px] text-on-surface-variant font-light">
      <div class="flex items-center gap-1.5">
        <span class="w-2 h-2 rounded-full" :class="images.progress ? 'bg-tertiary animate-pulse' : 'bg-primary-container/80'" />
        <span>{{ status }}</span>
      </div>
    </div>
    <div class="flex items-center gap-3 shrink-0 text-[11px] text-outline font-light">
      <div class="flex items-center gap-1">
        <span class="text-on-surface-variant">← / →</span><span>Step</span>
      </div>
      <span class="text-outline-variant">•</span>
      <ShortcutHint key-label="1" label="Keep" tone="kept" />
      <span class="text-outline-variant">•</span>
      <ShortcutHint key-label="2" label="Reject" tone="rejected" />
      <span class="text-outline-variant">•</span>
      <ShortcutHint key-label="0" label="Clear" tone="toggle" />
      <span class="text-outline-variant">•</span>
      <ShortcutHint key-label="Esc" label="Grid" tone="toggle" />
    </div>
  </div>
</template>
