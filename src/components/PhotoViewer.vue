<script setup lang="ts">
import type { PhotoMetadata } from "@/api/images";
import type { PhotoCardData, VerdictMarker } from "@/composables/usePhotoCards";
import type { DecisionState } from "@/domain/decision";
import VerdictMarkers from "@/components/VerdictMarkers.vue";
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import PhotoInfoPill from "@/components/PhotoInfoPill.vue";
import CameraExifPill from "@/components/CameraExifPill.vue";
import Filmstrip from "@/components/Filmstrip.vue";
import StatusRibbon from "@/components/StatusRibbon.vue";
import EdgeToggle from "@/components/EdgeToggle.vue";
import NavButton from "@/components/NavButton.vue";
import ViewerActionBar from "@/components/ViewerActionBar.vue";

const props = defineProps<{
  imageSrc?: string;
  imageAlt: string;
  metadata?: PhotoMetadata;
  /** The viewing Participant's state on the shown Photo; drives the label over the image and the buttons. */
  status?: DecisionState;
  /** Other Participants' verdicts on the shown Photo, with names; hidden when empty. */
  markers?: VerdictMarker[];
  /** Lets a click on a marker ask to change that Participant's verdict. */
  markersEditable?: boolean;
  /** Hides the filmstrip, leaving a small arrow to bring it back. */
  filmstripHidden?: boolean;
  /** Leaves room at the top edge for a control placed over the viewer (e.g. a "show bar" arrow). */
  topInset?: boolean;
  canDecide: boolean;
  currentId: number;
  photos: PhotoCardData[];
}>();

defineEmits<{
  keep: [];
  reject: [];
  clear: [];
  previous: [];
  next: [];
  open: [photoId: number];
  "cycle-verdict": [participantId: number];
  "toggle-filmstrip": [];
}>();

/** Largest magnification relative to the fitted image. */
const MAX_SCALE = 8;
/** Scale change per wheel notch. */
const WHEEL_STEP = 1.15;

const stage = ref<HTMLElement>();
/** Magnification relative to the fitted image; 1 means Fit. */
const scale = ref(1);
/** Translation of the scaled image, in stage pixels. */
const offset = ref({ x: 0, y: 0 });
const dragging = ref(false);

const transform = computed(
  () => `translate(${offset.value.x}px, ${offset.value.y}px) scale(${scale.value})`,
);

/** Sets the magnification while keeping the image point under stage position `point` in place. */
function zoomTo(next: number, point: { x: number; y: number }) {
  const clamped = Math.min(MAX_SCALE, Math.max(1, next));
  if (clamped === 1) {
    offset.value = { x: 0, y: 0 };
  } else {
    const ratio = clamped / scale.value;
    offset.value = {
      x: point.x - (point.x - offset.value.x) * ratio,
      y: point.y - (point.y - offset.value.y) * ratio,
    };
  }
  scale.value = clamped;
}

function stagePoint(event: MouseEvent) {
  const rect = stage.value!.getBoundingClientRect();
  return { x: event.clientX - rect.left, y: event.clientY - rect.top };
}

function onWheel(event: WheelEvent) {
  event.preventDefault();
  zoomTo(event.deltaY < 0 ? scale.value * WHEEL_STEP : scale.value / WHEEL_STEP, stagePoint(event));
}

/** Toggles between Fit and 2x around the stage centre. */
function toggleZoom() {
  const rect = stage.value!.getBoundingClientRect();
  zoomTo(scale.value === 1 ? 2 : 1, { x: rect.width / 2, y: rect.height / 2 });
}

function startDrag(event: MouseEvent) {
  if (scale.value === 1 || event.button !== 0) return;
  dragging.value = true;
  const start = { x: event.clientX - offset.value.x, y: event.clientY - offset.value.y };
  const move = (moveEvent: MouseEvent) => {
    offset.value = { x: moveEvent.clientX - start.x, y: moveEvent.clientY - start.y };
  };
  const stop = () => {
    dragging.value = false;
    window.removeEventListener("mousemove", move);
    window.removeEventListener("mouseup", stop);
  };
  window.addEventListener("mousemove", move);
  window.addEventListener("mouseup", stop);
}

function onKeydown(event: KeyboardEvent) {
  if (event.key.toLowerCase() === "z" && !(event.target instanceof HTMLInputElement)) toggleZoom();
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <section class="relative w-full flex-1 min-h-0 select-none bg-main flex flex-col">
    <div class="relative flex-1 min-h-0 overflow-hidden">
      <div
        ref="stage"
        class="absolute inset-0 z-0 overflow-hidden bg-main"
        :class="scale === 1 ? '' : dragging ? 'cursor-grabbing' : 'cursor-grab'"
        @wheel="onWheel"
        @mousedown="startDrag"
        @dblclick="toggleZoom"
      >
        <div
          class="w-full h-full flex items-center justify-center origin-top-left"
          :class="dragging ? '' : 'transition-transform duration-100 ease-out'"
          :style="{ transform }"
        >
          <img
            v-if="imageSrc"
            :src="imageSrc"
            :alt="imageAlt"
            class="max-w-full max-h-full object-contain pointer-events-none rounded-sm shadow-2xl shadow-black/60"
          />
        </div>
        <div class="absolute inset-0 pointer-events-none bg-[radial-gradient(circle_at_center,transparent_65%,rgba(21,20,23,0.65)_100%)]" />
        <StatusRibbon v-if="status && status !== 'undecided'" :verdict="status" />
      </div>

      <header
        class="absolute top-0 inset-x-0 z-30 px-5 flex items-start justify-between pointer-events-none"
        :class="topInset ? 'pt-9' : 'pt-4'"
      >
        <div class="flex items-center gap-1.5 pointer-events-auto">
          <PhotoInfoPill
            :zoom-label="scale === 1 ? 'Fit' : `${scale.toFixed(1)}×`"
            :zoom-icon="scale === 1 ? 'fit_screen' : 'zoom_in'"
            @toggle-zoom="toggleZoom"
          />
          <NavButton icon="chevron_left" title="Previous photo (←)" @click="$emit('previous')" />
          <NavButton icon="chevron_right" title="Next photo (→)" @click="$emit('next')" />
        </div>
        <div
          v-if="markers?.length"
          class="pointer-events-auto bg-viewer-pill/85 backdrop-blur-md px-3 py-1.5 rounded-full border border-outline-delicate/60 shadow-lg"
        >
          <VerdictMarkers
            :markers="markers"
            labelled
            :editable="markersEditable"
            @cycle="$emit('cycle-verdict', $event)"
          />
        </div>
        <CameraExifPill
          :camera="metadata?.camera"
          :lens="metadata?.lens"
          :focal-length="metadata?.focalLength"
          :aperture="metadata?.aperture"
          :shutter="metadata?.shutter"
          :iso="metadata?.iso"
        />
      </header>

      <div v-if="canDecide" class="absolute bottom-3 left-5 z-30 pointer-events-none">
        <ViewerActionBar
          :status="status"
          @keep="$emit('keep')"
          @reject="$emit('reject')"
          @clear="$emit('clear')"
        />
      </div>
    </div>

    <footer v-if="!filmstripHidden" class="relative shrink-0 flex justify-center px-5 py-1.5 border-t border-divider bg-panel-strip">
      <EdgeToggle
        class="absolute -top-2.5 left-1/2 -translate-x-1/2"
        direction="down"
        title="Hide the filmstrip"
        @click="$emit('toggle-filmstrip')"
      />
      <Filmstrip :photos="photos" :current-id="currentId" @open="$emit('open', $event)" />
    </footer>
    <EdgeToggle
      v-else
      class="absolute bottom-1.5 left-1/2 -translate-x-1/2 z-30"
      direction="up"
      title="Show the filmstrip"
      @click="$emit('toggle-filmstrip')"
    />
  </section>
</template>
