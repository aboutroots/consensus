<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, toRef, watch } from "vue";
import { useRouter } from "vue-router";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoViewer from "@/components/PhotoViewer.vue";
import { useDecisionStats } from "@/composables/useDecisionStats";
import { usePhotoCards } from "@/composables/usePhotoCards";
import { useImagesStore } from "@/stores/images";

const props = defineProps<{ collectionId: number; photoId: number }>();

/** How many cards the filmstrip shows around the current Photo. */
const FILMSTRIP_SIZE = 9;

const router = useRouter();
const images = useImagesStore();
const zoom = ref<"sm" | "md" | "lg">("md");

const cards = usePhotoCards(toRef(props, "collectionId"));
const stats = useDecisionStats(cards);

const currentIndex = computed(() => cards.value.findIndex((card) => card.id === props.photoId));
const current = computed(() => cards.value[currentIndex.value]);

const filmstrip = computed(() => {
  const start = Math.max(0, Math.min(currentIndex.value - 4, cards.value.length - FILMSTRIP_SIZE));
  return cards.value.slice(start, start + FILMSTRIP_SIZE);
});

watch(() => props.photoId, (id) => images.loadMetadata(id), { immediate: true });

const hints = [
  { keys: ["←", "→"], label: "Step" },
  { keys: ["1"], label: "Keep" },
  { keys: ["2"], label: "Reject" },
  { keys: ["Esc"], label: "Grid" },
];

function show(photoId: number) {
  router.replace({ name: "negatives-preview", params: { collectionId: props.collectionId, photoId } });
}

function step(offset: number) {
  const next = cards.value[currentIndex.value + offset];
  if (next) show(next.id);
}

function backToGallery() {
  router.push({ name: "negatives", params: { collectionId: props.collectionId } });
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "ArrowLeft") step(-1);
  else if (event.key === "ArrowRight") step(1);
  else if (event.key === "Escape") backToGallery();
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <div class="flex flex-col w-full h-[calc(100vh-2.25rem-2rem)]">
    <GalleryControlStrip
      :reviewed="stats.reviewed.value"
      :total="stats.total.value"
      :chips="stats.chips.value"
      :segments="stats.segments.value"
      :tabs="[]"
      active-filter=""
      :zoom="zoom"
      :show-filters="false"
      @update:zoom="zoom = $event"
      @full-preview="backToGallery"
    />
    <PhotoViewer
      :image-src="images.urls[photoId]?.preview"
      :image-alt="current?.filename ?? ''"
      :metadata="images.metadata[photoId]"
      :hints="hints"
      :photos="filmstrip"
      :current-id="photoId"
      @previous="step(-1)"
      @next="step(1)"
      @open="show"
    />
  </div>
</template>
