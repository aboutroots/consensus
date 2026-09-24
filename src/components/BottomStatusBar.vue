<script setup lang="ts">
import ShortcutHint from "@/components/ShortcutHint.vue";

withDefaults(
  defineProps<{
    statusLabel?: string;
    statusDetail?: string;
    sessionNote?: string;
  }>(),
  {
    statusLabel: "Library indexed & ready",
    statusDetail: "(Finest resolution)",
    sessionNote: "Quiet session • no distractions",
  },
);
</script>

<template>
  <div
    class="fixed bottom-0 right-0 z-40 h-8 bg-panel/95 backdrop-blur-md border-t border-divider px-space-lg flex items-center justify-between left-72"
  >
    <div class="flex items-center gap-space-md min-w-0 text-[11px] text-on-surface-variant font-light">
      <div class="flex items-center gap-1.5">
        <span class="w-2 h-2 rounded-full bg-primary-container/80" />
        <span>{{ statusLabel }}</span>
        <span class="text-outline">{{ statusDetail }}</span>
      </div>
      <span class="text-outline-variant">•</span>
      <div class="flex items-center gap-1 text-on-surface-variant">
        <span class="material-symbols-outlined text-[13px] text-tertiary">spa</span>
        <span>{{ sessionNote }}</span>
      </div>
    </div>
    <div class="flex items-center gap-3 shrink-0 text-[11px] text-outline font-light">
      <div class="flex items-center gap-1">
        <span class="text-on-surface-variant">← / →</span><span>Browse</span>
      </div>
      <span class="text-outline-variant">•</span>
      <ShortcutHint key-label="1" label="Keep" tone="kept" />
      <span class="text-outline-variant">•</span>
      <ShortcutHint key-label="2" label="Reject" tone="rejected" />
      <span class="text-outline-variant">•</span>
      <ShortcutHint key-label="Space" label="Full preview" tone="toggle" />
    </div>
  </div>
</template>
