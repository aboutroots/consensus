<script setup lang="ts">
import ShortcutHint from "@/components/ShortcutHint.vue";
import TopbarBrand from "@/components/TopbarBrand.vue";
import TopbarBreadcrumb from "@/components/TopbarBreadcrumb.vue";
import WindowControls from "@/components/WindowControls.vue";

withDefaults(
  defineProps<{
    title?: string;
    badge?: string;
    breadcrumbIcon?: string;
    breadcrumbs?: string[];
  }>(),
  {
    title: "Shortlist",
    badge: "Atelier",
    breadcrumbIcon: "photo_album",
    breadcrumbs: () => ["Vacation Finland 2026", "Pass 1 — First Cull", "Micha"],
  },
);
</script>

<template>
  <header
    class="fixed top-0 left-0 right-0 z-50 h-9 bg-chrome border-b border-outline-delicate flex items-center justify-between px-space-lg"
  >
    <div class="flex items-center gap-space-md min-w-0">
      <TopbarBrand :title="title" :badge="badge" />
      <div class="h-3 w-[1px] bg-outline-variant" />
      <TopbarBreadcrumb :icon="breadcrumbIcon" :crumbs="breadcrumbs" />
    </div>
    <div class="flex items-center gap-space-lg">
      <div class="flex items-center gap-2 text-[11px] text-on-surface-variant font-light">
        <ShortcutHint key-label="1" label="Keep" />
        <span class="text-outline-variant">•</span>
        <ShortcutHint key-label="2" label="Pass" />
        <span class="text-outline-variant">•</span>
        <ShortcutHint key-label="Space" label="Toggle" />
      </div>
      <div class="h-3 w-[1px] bg-outline-variant" />
      <WindowControls />
    </div>
  </header>
</template>
