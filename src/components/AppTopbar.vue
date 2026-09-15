<script setup lang="ts">
import TopbarBrand from "@/components/TopbarBrand.vue";
import TopbarBreadcrumb from "@/components/TopbarBreadcrumb.vue";

withDefaults(
  defineProps<{
    title?: string;
    badge?: string;
    breadcrumbIcon?: string;
    breadcrumbs?: string[];
  }>(),
  {
    title: "Consensus",
    badge: "Open Settings",
    breadcrumbs: () => [
      "Vacation Finland 2026",
      "Pass 1 — First Cull",
      "Micha",
    ],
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
  </header>
</template>
