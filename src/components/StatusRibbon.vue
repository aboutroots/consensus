<script setup lang="ts">
import type { Verdict } from "@/api/decisions";

defineProps<{ verdict: Verdict }>();

const looks = {
  kept: {
    label: "Kept",
    icon: "check_circle",
    classes: "bg-consensus-bg/90 text-consensus-text border-consensus-border",
    iconClass: "text-primary-container",
  },
  rejected: {
    label: "Rejected",
    icon: "cancel",
    classes: "bg-rejected-container/95 text-reject-text-hover border-reject-border-hover",
    iconClass: "text-reject",
  },
} as const;
</script>

<template>
  <div
    class="absolute top-16 right-8 px-3.5 py-1 rounded-full border shadow-xl flex items-center gap-1.5 text-[13px] font-medium tracking-wide transition-all duration-150"
    :class="looks[verdict].classes"
  >
    <span class="material-symbols-outlined text-[15px]" :class="looks[verdict].iconClass">{{ looks[verdict].icon }}</span>
    <span class="font-serif-display italic text-[14px]">{{ looks[verdict].label }}</span>
  </div>
</template>
