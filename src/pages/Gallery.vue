<script setup lang="ts">
import { ref, toRef } from "vue";
import type { GalleryView } from "@/router/views";
import { previewLocation } from "@/router/views";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import { useDecisionStats } from "@/composables/useDecisionStats";
import { usePhotoCards } from "@/composables/usePhotoCards";

const props = defineProps<{ view: GalleryView }>();

const router = useRouter();
const zoom = ref<"sm" | "md" | "lg">("md");
const activeFilter = ref("All");

const cards = usePhotoCards(toRef(props, "view"));
const stats = useDecisionStats(cards);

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
