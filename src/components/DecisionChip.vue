<script setup lang="ts">
withDefaults(
  defineProps<{
    name: string;
    decision: string;
    tone?: "primary" | "secondary";
  }>(),
  { tone: "primary" },
);

const toneClasses: Record<string, { bg: string; border: string; text: string; dot: string; name: string }> = {
  primary: {
    bg: "bg-primary-chip-bg",
    border: "border-primary-container/40",
    text: "text-primary",
    dot: "bg-primary-container",
    name: "text-primary/90",
  },
  secondary: {
    bg: "bg-secondary-chip-bg",
    border: "border-secondary/40",
    text: "text-secondary",
    dot: "bg-secondary",
    name: "text-secondary/90",
  },
};
</script>

<template>
  <div
    class="flex items-center gap-1.5 px-2 py-0.5 rounded-full text-[11px] border"
    :class="[toneClasses[tone].bg, toneClasses[tone].border, toneClasses[tone].text]"
  >
    <span class="w-1.5 h-1.5 rounded-full" :class="toneClasses[tone].dot" />
    <span class="font-medium" :class="toneClasses[tone].name">{{ name }}:</span>
    <span class="font-semibold">{{ decision }}</span>
  </div>
</template>
