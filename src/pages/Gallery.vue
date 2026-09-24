<script setup lang="ts">
import { computed, nextTick, toRef, watch } from "vue";
import type { GalleryView } from "@/router/views";
import { previewLocation } from "@/router/views";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import { usePhotoCards } from "@/composables/usePhotoCards";
import { useViewSummary } from "@/composables/useViewSummary";
import { useUiStore } from "@/stores/ui";

const props = defineProps<{ view: GalleryView }>();

const router = useRouter();

const cards = usePhotoCards(toRef(props, "view"));
const summary = useViewSummary(toRef(props, "view"), cards);
const ui = useUiStore();

const visibleCards = computed(() => summary.apply(cards.value));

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
  const first = visibleCards.value[0];
  if (first) openPhoto(first.id);
}
</script>

<template>
  <div class="flex flex-col w-full">
    <GalleryControlStrip
      :reviewed="summary.reviewed.value"
      :total="summary.total.value"
      :chips="summary.chips.value"
      :segments="summary.segments.value"
      :tabs="summary.tabs.value"
      :active-filter="summary.activeLabel.value"
      :zoom="ui.zoom"
      @update:active-filter="summary.select"
      @update:zoom="ui.zoom = $event"
      @full-preview="openFullPreview"
    />

    <div class="w-full px-space-lg py-4 pb-16">
      <PhotoGrid :zoom="ui.zoom" :photos="visibleCards" @open="openPhoto" />
      <p v-if="cards.length && !visibleCards.length" class="py-16 text-center text-[12px] text-outline">
        No photos match {{ summary.activeLabel.value }}.
      </p>
    </div>
  </div>
</template>
