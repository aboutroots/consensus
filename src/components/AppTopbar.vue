<script setup lang="ts">
import TopbarBrand from "@/components/TopbarBrand.vue";
import TopbarBreadcrumb from "@/components/TopbarBreadcrumb.vue";
import { useUiStore } from "@/stores/ui";

withDefaults(
  defineProps<{
    title?: string;
    badge?: string;
    breadcrumbIcon?: string;
    breadcrumbs?: string[];
  }>(),
  {
    title: "Consensus",
    badge: undefined,
    breadcrumbs: () => [],
  },
);

const ui = useUiStore();
</script>

<template>
  <header
    class="fixed top-0 left-0 right-0 z-50 h-9 bg-chrome border-b border-outline-delicate flex items-center justify-between px-space-lg"
  >
    <div class="flex items-center gap-space-md min-w-0">
      <button
        v-if="ui.sidebarCollapsed"
        class="flex items-center text-outline hover:text-on-surface transition-colors"
        title="Show the sidebar"
        @click="ui.sidebarCollapsed = false"
      >
        <span class="material-symbols-outlined text-[19px]">left_panel_open</span>
      </button>
      <TopbarBrand :title="title" :badge="badge" />
      <div class="h-3 w-[1px] bg-outline-variant" />
      <TopbarBreadcrumb :icon="breadcrumbIcon" :crumbs="breadcrumbs" />
    </div>
  </header>
</template>
