<script setup lang="ts">
withDefaults(
  defineProps<{
    keyLabel: string;
    label: string;
    /** Visual treatment: bordered rectangle (chrome bars) or a colored pill (status bar). */
    tone?: "neutral" | "kept" | "rejected" | "toggle";
  }>(),
  { tone: "neutral" },
);

const pillClasses: Record<string, string> = {
  kept: "bg-kept-chip text-primary font-medium rounded-full",
  rejected: "bg-rejected-container text-secondary rounded-full",
  toggle: "bg-surface-hover text-on-surface rounded-full",
};
</script>

<template>
  <div class="flex items-center gap-1.5">
    <kbd
      v-if="tone === 'neutral'"
      class="px-1.5 py-0.5 rounded bg-surface-container border border-outline-delicate text-on-surface-variant text-[14px] font-normal"
    >{{ keyLabel }}</kbd>
    <span
      v-else
      :class="['px-1.5 py-0.5 text-[14px]', pillClasses[tone]]"
    >{{ keyLabel }}</span>
    <span class="text-on-surface-variant text-[14px] font-normal">{{ label }}</span>
  </div>
</template>
