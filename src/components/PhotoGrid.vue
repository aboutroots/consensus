<script setup lang="ts">
import type { PhotoCardData } from "@/composables/usePhotoCards";
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useImagesStore } from "@/stores/images";
import PhotoCard from "@/components/PhotoCard.vue";

const props = defineProps<{
  zoom: "sm" | "md" | "lg";
  photos: PhotoCardData[];
  /** Photo ids in the Selection. */
  selected?: Set<number>;
  /** Lets clicks on markers change Participants' verdicts. */
  markersEditable?: boolean;
}>();

defineEmits<{
  open: [photoId: number];
  select: [photoId: number, event: MouseEvent];
  menu: [photoId: number, event: MouseEvent];
  "cycle-verdict": [photoId: number, participantId: number];
}>();

const gridClasses: Record<typeof props.zoom, string> = {
  sm: "grid-cols-3 md:grid-cols-6 lg:grid-cols-8 xl:grid-cols-10 2xl:grid-cols-12 gap-2",
  md: "grid-cols-2 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-8 gap-2.5",
  lg: "grid-cols-1 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-3",
};

const gridClass = computed(() => gridClasses[props.zoom]);

/** How far outside the viewport a card may be and still get its thumbnail generated. */
const PREFETCH_MARGIN = "800px 0px";

const images = useImagesStore();
const grid = ref<HTMLElement>();
let observer: IntersectionObserver | undefined;

/** Asks for thumbnails of cards near the viewport and gives up on those that moved away. */
function onIntersection(entries: IntersectionObserverEntry[]) {
  const idOf = (entry: IntersectionObserverEntry) => Number((entry.target as HTMLElement).dataset.photoId);
  images.want(entries.filter((entry) => entry.isIntersecting).map(idOf));
  images.unwant(entries.filter((entry) => !entry.isIntersecting).map(idOf));
}

async function observeCards() {
  await nextTick();
  observer?.disconnect();
  grid.value?.querySelectorAll("[data-photo-id]").forEach((card) => observer?.observe(card));
}

onMounted(() => {
  observer = new IntersectionObserver(onIntersection, { rootMargin: PREFETCH_MARGIN });
  observeCards();
});
watch(() => props.photos.map((photo) => photo.id).join(), observeCards);
onBeforeUnmount(() => observer?.disconnect());
</script>

<template>
  <div ref="grid" class="grid" :class="gridClass">
    <PhotoCard
      v-for="photo in photos"
      :key="photo.id"
      :src="photo.src"
      :alt="photo.alt"
      :filename="photo.filename"
      :index="photo.index"
      :status="photo.status"
      :markers="photo.markers"
      :selected="selected?.has(photo.id)"
      :markers-editable="markersEditable"
      @cycle-verdict="$emit('cycle-verdict', photo.id, $event)"
      :data-photo-id="photo.id"
      tabindex="0"
      class="focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary-container"
      @click="$emit('select', photo.id, $event)"
      @dblclick="$emit('open', photo.id)"
      @contextmenu.prevent="$emit('menu', photo.id, $event)"
      @keydown.enter="$emit('open', photo.id)"
    />
  </div>
</template>
