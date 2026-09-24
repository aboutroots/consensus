<script setup lang="ts">
import type { DecisionState } from "@/domain/decision";
import { computed, ref, watch } from "vue";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import { useLibraryStore } from "@/stores/library";

const props = defineProps<{ collectionId: number }>();

const library = useLibraryStore();
const router = useRouter();
const zoom = ref<"sm" | "md" | "lg">("md");
const activeFilter = ref("All");

watch(() => props.collectionId, (id) => library.loadPhotos(id), { immediate: true });

function openFullPreview() {
  router.push("/preview");
}

const photos = computed(() =>
  (library.photosByCollection[props.collectionId] ?? []).map((photo, position) => ({
    id: photo.id,
    alt: photo.filename,
    filename: photo.filename,
    index: String(position + 1),
    status: "undecided" as DecisionState,
  })),
);

const counts = computed(() => {
  const byState: Record<DecisionState, number> = { kept: 0, rejected: 0, undecided: 0 };
  for (const photo of photos.value) byState[photo.status]++;
  return byState;
});

const total = computed(() => photos.value.length);

const chips = computed(() => [
  { label: "kept", count: counts.value.kept, textClass: "text-primary", dotClass: "bg-primary-container" },
  { label: "rejected", count: counts.value.rejected, textClass: "text-secondary", dotClass: "bg-secondary/70" },
  { label: "undecided", count: counts.value.undecided, textClass: "text-on-surface-variant", dotClass: "bg-outline" },
]);

const progressSegments = computed(() => {
  const percent = (n: number) => (total.value ? (n / total.value) * 100 : 0);
  return [
    { percent: percent(counts.value.kept), colorClass: "bg-primary-container" },
    { percent: percent(counts.value.rejected), colorClass: "bg-secondary/70" },
    { percent: percent(counts.value.undecided), colorClass: "bg-track" },
  ];
});

const filterTabs = computed(() => [
  { label: "All", count: total.value },
  { label: "Kept", count: counts.value.kept, countClass: "text-primary-container font-medium ml-1" },
  { label: "Rejected", count: counts.value.rejected, countClass: "text-secondary ml-1" },
  { label: "Undecided", count: counts.value.undecided, countClass: "text-outline font-light ml-1" },
]);
</script>

<template>
  <div class="flex flex-col w-full">
    <GalleryControlStrip
      :reviewed="counts.kept + counts.rejected"
      :total="total"
      :chips="chips"
      :segments="progressSegments"
      :tabs="filterTabs"
      :active-filter="activeFilter"
      :zoom="zoom"
      @update:active-filter="activeFilter = $event"
      @update:zoom="zoom = $event"
      @full-preview="openFullPreview"
    />

    <div class="w-full px-space-lg py-4 pb-16">
      <PhotoGrid :zoom="zoom" :photos="photos" />
    </div>
  </div>
</template>
