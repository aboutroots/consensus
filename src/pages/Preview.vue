<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, toRef, watch } from "vue";
import { useRouter } from "vue-router";
import type { Verdict } from "@/api/decisions";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import EdgeToggle from "@/components/EdgeToggle.vue";
import PhotoViewer from "@/components/PhotoViewer.vue";
import { usePhotoCards } from "@/composables/usePhotoCards";
import { useViewSummary } from "@/composables/useViewSummary";
import type { GalleryView } from "@/router/views";
import { galleryLocation, previewLocation } from "@/router/views";
import { useDecisionsStore } from "@/stores/decisions";
import { useImagesStore } from "@/stores/images";
import { useUiStore } from "@/stores/ui";

const props = defineProps<{ view: GalleryView; photoId: number }>();

/** How many cards the filmstrip shows around the current Photo. */
const FILMSTRIP_SIZE = 9;
/** Neighbours (relative positions) whose previews are fetched ahead of time. */
const PRELOAD_OFFSETS = [1, 2, -1];

const router = useRouter();
const images = useImagesStore();
const decisions = useDecisionsStore();
const ui = useUiStore();

const cards = usePhotoCards(toRef(props, "view"));
const summary = useViewSummary(toRef(props, "view"), cards);

/** The Photos the viewer steps through: the gallery's filter applied, keeping the shown Photo. */
const navigable = computed(() => summary.apply(cards.value, props.photoId));
const currentIndex = computed(() => navigable.value.findIndex((card) => card.id === props.photoId));
const current = computed(() => navigable.value[currentIndex.value]);
const canDecide = computed(() => props.view.kind === "participant");

const filmstrip = computed(() => {
  const start = Math.max(0, Math.min(currentIndex.value - 4, navigable.value.length - FILMSTRIP_SIZE));
  return navigable.value.slice(start, start + FILMSTRIP_SIZE);
});

watch(
  () => props.photoId,
  (id) => {
    ui.lastPhotoId = id;
    images.loadMetadata(id);
  },
  { immediate: true },
);

watch(currentIndex, (index) => {
  if (index === -1 && cards.value.length > 0) router.replace(galleryLocation(props.view));
});

/** The viewer needs images for the shown Photo, its neighbours and the filmstrip, in that order. */
watch(
  [() => props.photoId, filmstrip],
  () => {
    const neighbours = PRELOAD_OFFSETS.map((offset) => navigable.value[currentIndex.value + offset]?.id);
    const ids = [props.photoId, ...neighbours, ...filmstrip.value.map((card) => card.id)];
    images.want(ids.filter((id): id is number => id !== undefined));
  },
  { immediate: true },
);

watch([currentIndex, () => images.urls], () => {
  for (const offset of PRELOAD_OFFSETS) {
    const neighbour = navigable.value[currentIndex.value + offset];
    const url = neighbour && images.urls[neighbour.id]?.preview;
    if (url) new Image().src = url;
  }
});

function show(photoId: number) {
  router.replace(previewLocation(props.view, photoId));
}

function step(offset: number) {
  const next = navigable.value[currentIndex.value + offset];
  if (next) show(next.id);
}

function backToGallery() {
  router.push(galleryLocation(props.view));
}

/** Records the verdict for the current Photo, which stays shown until the user steps away. */
async function decide(verdict: Verdict | null) {
  if (props.view.kind !== "participant") return;
  await decisions.decide(props.view.passId, props.view.participantId, props.photoId, verdict);
}

/**
 * Changes a Participant's verdict from the Results markers. When the shown Photo then no longer
 * matches the Results filter, the viewer moves to the next matching Photo (or the previous one, or
 * back to the gallery when none is left).
 */
async function cycleVerdict(participantId: number) {
  if (props.view.kind !== "results") return;
  await decisions.cycle(props.view.passId, participantId, props.photoId);
  const shown = current.value;
  if (!shown || summary.apply([shown]).length > 0) return;
  const next = navigable.value[currentIndex.value + 1] ?? navigable.value[currentIndex.value - 1];
  if (next) show(next.id);
  else backToGallery();
}

function onKeydown(event: KeyboardEvent) {
  if (event.target instanceof HTMLInputElement) return;
  const actions: Record<string, () => void> = {
    ArrowLeft: () => step(-1),
    ArrowRight: () => step(1),
    " ": () => step(1),
    Escape: backToGallery,
    "1": () => decide("kept"),
    "2": () => decide("rejected"),
    "0": () => decide(null),
  };
  const action = actions[event.key];
  if (!action) return;
  event.preventDefault();
  action();
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <div class="relative flex flex-col w-full h-[calc(100vh-2.25rem-2rem)]">
    <EdgeToggle
      v-if="ui.viewerStripHidden"
      class="absolute top-1.5 left-1/2 -translate-x-1/2 z-40"
      direction="down"
      title="Show the stats bar"
      @click="ui.viewerStripHidden = false"
    />
    <GalleryControlStrip
      v-else
      :reviewed="summary.reviewed.value"
      :total="summary.total.value"
      :chips="summary.chips.value"
      :segments="summary.segments.value"
      :tabs="[]"
      active-filter=""
      :zoom="ui.zoom"
      in-viewer
      @update:zoom="ui.zoom = $event"
      @switch-view="backToGallery"
      @hide="ui.viewerStripHidden = true"
    />
    <PhotoViewer
      :image-src="images.urls[photoId]?.preview"
      :image-alt="current?.filename ?? ''"
      :metadata="images.metadata[photoId]"
      :can-decide="canDecide"
      :status="current?.status"
      :markers="current?.markers"
      :markers-editable="view.kind === 'results'"
      @cycle-verdict="cycleVerdict"
      :filmstrip-hidden="ui.filmstripHidden"
      :top-inset="ui.viewerStripHidden"
      @toggle-filmstrip="ui.filmstripHidden = !ui.filmstripHidden"
      :photos="filmstrip"
      :current-id="photoId"
      @keep="decide('kept')"
      @reject="decide('rejected')"
      @clear="decide(null)"
      @previous="step(-1)"
      @next="step(1)"
      @open="show"
    />
  </div>
</template>
