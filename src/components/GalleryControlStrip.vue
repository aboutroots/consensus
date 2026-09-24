<script setup lang="ts">
import FilterTabs from "@/components/FilterTabs.vue";
import ProgressBar from "@/components/ProgressBar.vue";
import StatsSummary from "@/components/StatsSummary.vue";
import ZoomToggle from "@/components/ZoomToggle.vue";

withDefaults(
  defineProps<{
    reviewed: number;
    total: number;
    chips: { label: string; count: number; textClass: string; dotClass: string }[];
    segments: { percent: number; colorClass: string }[];
    tabs: { label: string; count: number; countClass?: string }[];
    activeFilter: string;
    zoom: "sm" | "md" | "lg";
    /** Hides the filter tabs and the sort/filter icon buttons (e.g. on the single-photo preview page). */
    showFilters?: boolean;
  }>(),
  { showFilters: true },
);

defineEmits<{
  "update:activeFilter": [value: string];
  "update:zoom": [value: "sm" | "md" | "lg"];
  "full-preview": [];
}>();
</script>

<template>
  <div
    class="sticky top-9 z-30 w-full bg-panel-strip/95 backdrop-blur-md px-space-lg py-2.5 flex flex-col gap-2 border-b border-divider"
  >
    <div class="flex items-center justify-between gap-space-md">
      <StatsSummary :reviewed="reviewed" :total="total" :chips="chips" />
    </div>

    <ProgressBar :segments="segments" />

    <div class="flex items-center justify-between gap-space-md pt-0.5">
      <FilterTabs
        v-if="showFilters"
        :model-value="activeFilter"
        :tabs="tabs"
        @update:model-value="$emit('update:activeFilter', $event)"
      />
      <div v-else />
      <div class="flex items-center gap-2.5 shrink-0">
        <ZoomToggle :model-value="zoom" @update:model-value="$emit('update:zoom', $event)" @full-preview="$emit('full-preview')" />
        <div v-if="showFilters" class="flex items-center gap-1 text-outline pl-1">
          <button
            class="w-7 h-7 flex items-center justify-center rounded-full hover:bg-surface-container hover:text-on-surface transition-colors"
            title="Adjust sort"
          >
            <span class="material-symbols-outlined text-[16px]">tune</span>
          </button>
          <button
            class="w-7 h-7 flex items-center justify-center rounded-full hover:bg-surface-container hover:text-on-surface transition-colors"
            title="Filter attributes"
          >
            <span class="material-symbols-outlined text-[16px]">sort</span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
