<script setup lang="ts">
import FilterDropdown from "@/components/FilterDropdown.vue";
import FilterTabs from "@/components/FilterTabs.vue";
import ProgressBar from "@/components/ProgressBar.vue";
import StatsSummary from "@/components/StatsSummary.vue";
import EdgeToggle from "@/components/EdgeToggle.vue";
import ZoomToggle from "@/components/ZoomToggle.vue";

withDefaults(
  defineProps<{
    reviewed: number;
    total: number;
    chips: { label: string; count: number; textClass: string; dotClass: string }[];
    segments: { percent: number; colorClass: string }[];
    tabs: { label: string; count: number; countClass?: string; group?: string }[];
    /** Shows the filters as tabs, or as a dropdown when there are too many for one row. */
    filterStyle?: "tabs" | "dropdown";
    activeFilter: string;
    zoom: "sm" | "md" | "lg";
    /** Strip shown above the single-photo viewer: no filter tabs, no grid sizes, a "Gallery" button. */
    inViewer?: boolean;
  }>(),
  { inViewer: false, filterStyle: "tabs" },
);

defineEmits<{
  "update:activeFilter": [value: string];
  "update:zoom": [value: "sm" | "md" | "lg"];
  "switch-view": [];
  /** Viewer only: asks to hide the strip. */
  hide: [];
}>();
</script>

<template>
  <div
    class="sticky top-0 z-30 w-full bg-panel-strip px-space-lg py-2.5 flex flex-col gap-2 border-b border-divider"
  >
    <div class="flex items-center justify-between gap-space-md">
      <StatsSummary :reviewed="reviewed" :total="total" :chips="chips" />
    </div>

    <ProgressBar :segments="segments" />

    <div class="flex items-center justify-between gap-space-md pt-0.5 min-w-0">
      <FilterDropdown
        v-if="!inViewer && filterStyle === 'dropdown'"
        :model-value="activeFilter"
        :options="tabs"
        @update:model-value="$emit('update:activeFilter', $event)"
      />
      <FilterTabs
        v-else-if="!inViewer"
        :model-value="activeFilter"
        :tabs="tabs"
        @update:model-value="$emit('update:activeFilter', $event)"
      />
      <div v-else />
      <div class="flex items-center gap-2.5 shrink-0">
        <ZoomToggle
          :model-value="zoom"
          :in-viewer="inViewer"
          @update:model-value="$emit('update:zoom', $event)"
          @switch-view="$emit('switch-view')"
        />
        <EdgeToggle v-if="inViewer" direction="up" title="Hide this bar" @click="$emit('hide')" />
      </div>
    </div>
  </div>
</template>
