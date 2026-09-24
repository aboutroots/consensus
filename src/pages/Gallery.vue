<script setup lang="ts">
import { ref, toRef } from "vue";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import { useDecisionStats } from "@/composables/useDecisionStats";
import { usePhotoCards } from "@/composables/usePhotoCards";

const props = defineProps<{ collectionId: number }>();

const router = useRouter();
const zoom = ref<"sm" | "md" | "lg">("md");
const activeFilter = ref("All");

const cards = usePhotoCards(toRef(props, "collectionId"));
const stats = useDecisionStats(cards);

function openPhoto(photoId: number) {
  router.push({ name: "negatives-preview", params: { collectionId: props.collectionId, photoId } });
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
