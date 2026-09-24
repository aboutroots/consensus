<script setup lang="ts">
import { computed, nextTick, toRef, watch } from "vue";
import type { GalleryView } from "@/router/views";
import { previewLocation } from "@/router/views";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import { useDecisionStats } from "@/composables/useDecisionStats";
import { filterCards, usePhotoCards } from "@/composables/usePhotoCards";
import { useUiStore } from "@/stores/ui";

const props = defineProps<{ view: GalleryView }>();

const router = useRouter();

const cards = usePhotoCards(toRef(props, "view"));
const stats = useDecisionStats(cards);
const ui = useUiStore();

const visibleCards = computed(() => filterCards(cards.value, ui.filter));
const activeTab = computed(() => ui.filter.charAt(0).toUpperCase() + ui.filter.slice(1));

function selectTab(label: string) {
  ui.filter = label.toLowerCase() as typeof ui.filter;
}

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
      :reviewed="stats.reviewed.value"
      :total="stats.total.value"
      :chips="stats.chips.value"
      :segments="stats.segments.value"
      :tabs="stats.tabs.value"
      :active-filter="activeTab"
      :zoom="ui.zoom"
      @update:active-filter="selectTab"
      @update:zoom="ui.zoom = $event"
      @full-preview="openFullPreview"
    />

    <div class="w-full px-space-lg py-4 pb-16">
      <PhotoGrid :zoom="ui.zoom" :photos="visibleCards" @open="openPhoto" />
      <p v-if="cards.length && !visibleCards.length" class="py-16 text-center text-[12px] text-outline">
        No {{ ui.filter }} photos here.
      </p>
    </div>
  </div>
</template>
