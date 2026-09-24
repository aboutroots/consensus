<script setup lang="ts">
import { nextTick, ref, toRef, watch } from "vue";
import type { GalleryView } from "@/router/views";
import { previewLocation } from "@/router/views";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import { useDecisionStats } from "@/composables/useDecisionStats";
import { usePhotoCards } from "@/composables/usePhotoCards";
import { useUiStore } from "@/stores/ui";

const props = defineProps<{ view: GalleryView }>();

const router = useRouter();
const zoom = ref<"sm" | "md" | "lg">("md");
const activeFilter = ref("All");

const cards = usePhotoCards(toRef(props, "view"));
const stats = useDecisionStats(cards);
const ui = useUiStore();

/** Scrolls to and focuses the Photo last shown in the viewer, once its card is rendered. */
watch(
  () => cards.value.length,
  async () => {
    await nextTick();
    const card = document.querySelector<HTMLElement>(`[data-photo-id="${ui.lastPhotoId}"]`);
    card?.scrollIntoView({ block: "center" });
    card?.focus({ preventScroll: true });
  },
  { immediate: true },
);

function openPhoto(photoId: number) {
  router.push(previewLocation(props.view, photoId));
}

function openFullPreview() {
  const first = cards.value[0];
  if (first) openPhoto(first.id);
}
</script>

<template>
  <div class="flex flex-col w-full">
    <GalleryControlStrip
      :reviewed="stats.reviewed.value"
      :total="stats.total.value"
      :chips="stats.chips.value"
      :segments="stats.segments.value"
      :tabs="stats.tabs.value"
      :active-filter="activeFilter"
      :zoom="zoom"
      @update:active-filter="activeFilter = $event"
      @update:zoom="zoom = $event"
      @full-preview="openFullPreview"
    />

    <div class="w-full px-space-lg py-4 pb-16">
      <PhotoGrid :zoom="zoom" :photos="cards" @open="openPhoto" />
    </div>
  </div>
</template>
