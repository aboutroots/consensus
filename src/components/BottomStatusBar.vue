<script setup lang="ts">
import { computed } from "vue";
import ShortcutHint from "@/components/ShortcutHint.vue";
import { useExportsStore } from "@/stores/exports";
import { useImagesStore } from "@/stores/images";
import { useUiStore } from "@/stores/ui";

const images = useImagesStore();
const exports = useExportsStore();
const ui = useUiStore();

const busy = computed(() => Boolean(images.progress || (exports.run && !exports.run.finished)));

const status = computed(() => {
  const run = exports.run;
  if (run && !run.finished) return `Exporting ${run.done} / ${run.total}`;
  const progress = images.progress;
  if (progress) return `Preparing previews ${progress.done} / ${progress.total}`;
  if (run) {
    const failed = run.failed.length ? `, ${run.failed.length} failed: ${run.failed[0]}` : "";
    return `Exported ${run.written} to ${run.folder}${run.skipped ? `, skipped ${run.skipped}` : ""}${failed}`;
  }
  return "Ready";
});
</script>

<template>
  <div
    class="fixed bottom-0 right-0 z-40 h-8 bg-panel/95 backdrop-blur-md border-t border-divider px-space-lg flex items-center justify-between"
    :class="ui.sidebarCollapsed ? 'left-0' : 'left-80'"
  >
    <div class="flex items-center gap-space-md min-w-0 text-[14px] text-on-surface-variant font-normal">
      <div class="flex items-center gap-1.5">
        <span class="w-2 h-2 rounded-full" :class="busy ? 'bg-tertiary animate-pulse' : 'bg-primary-container/80'" />
        <span>{{ status }}</span>
      </div>
    </div>
    <div class="flex items-center gap-3 shrink-0 text-[14px] text-outline font-normal">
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
