<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, toRef, watch } from "vue";
import { useRouter } from "vue-router";
import ContextMenu from "@/components/ContextMenu.vue";
import GalleryControlStrip from "@/components/GalleryControlStrip.vue";
import PhotoGrid from "@/components/PhotoGrid.vue";
import SelectionActionBar from "@/components/SelectionActionBar.vue";
import { usePhotoCards } from "@/composables/usePhotoCards";
import { useSelection } from "@/composables/useSelection";
import { useViewSummary } from "@/composables/useViewSummary";
import type { GalleryView } from "@/router/views";
import { galleryLocation, previewLocation } from "@/router/views";
import { open as pickFolder } from "@tauri-apps/plugin-dialog";
import type { ExportFormat } from "@/api/exports";
import { useDecisionsStore } from "@/stores/decisions";
import { useExportsStore } from "@/stores/exports";
import { useLibraryStore } from "@/stores/library";
import { useUiStore } from "@/stores/ui";

const props = defineProps<{ view: GalleryView }>();

const router = useRouter();
const library = useLibraryStore();
const ui = useUiStore();
const exports = useExportsStore();
const decisions = useDecisionsStore();

const cards = usePhotoCards(toRef(props, "view"));
const summary = useViewSummary(toRef(props, "view"), cards);

const visibleCards = computed(() => summary.apply(cards.value));
const selection = useSelection(computed(() => visibleCards.value.map((card) => card.id)));

watch(() => props.view, selection.clear, { deep: true });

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

const menu = ref<{ x: number; y: number } | null>(null);
const naming = ref(false);
const passName = ref("");
const menuError = ref<string | null>(null);
const nameInput = ref<HTMLInputElement>();

function openMenu(photoId: number, event: MouseEvent) {
  selection.includeForMenu(photoId);
  menu.value = { x: event.clientX, y: event.clientY };
  naming.value = false;
  menuError.value = null;
}

function closeMenu() {
  menu.value = null;
  naming.value = false;
}

async function startNaming() {
  const collection = library.collectionOf(props.view);
  passName.value = collection ? `Pass ${library.passesOf(collection.id).length + 1}` : "";
  naming.value = true;
  await nextTick();
  nameInput.value?.select();
}

/** Changes a Participant's verdict from the Results markers. */
function cycleVerdict(photoId: number, participantId: number) {
  if (props.view.kind === "results") decisions.cycle(props.view.passId, participantId, photoId);
}

/** Opens the pass-naming form just above the action bar button that asked for it. */
function nameFromBar(event: MouseEvent) {
  const button = (event.currentTarget as HTMLElement).getBoundingClientRect();
  menu.value = { x: button.left, y: button.top - 110 };
  menuError.value = null;
  startNaming();
}

/**
 * Creates a Pass holding exactly the selected Photos, in gallery order, and opens it. A Pass made
 * from within a Pass starts with the same Persons.
 */
async function createPassFromSelection() {
  const collection = library.collectionOf(props.view);
  if (!collection) return;
  try {
    const pass = await library.createPass(collection.id, {
      photoIds: selection.ids(),
      name: passName.value,
      personsFrom: props.view.kind === "negatives" ? undefined : props.view.passId,
    });
    closeMenu();
    const together = pass.participants.find((participant) => participant.isTogether);
    if (together) router.push(galleryLocation({ kind: "participant", passId: pass.id, participantId: together.id }));
  } catch (error) {
    menuError.value = String(error);
  }
}

/** Asks for a destination folder and exports the selected Photos there, in gallery order. */
async function exportSelection(format: ExportFormat) {
  const photoIds = selection.ids();
  closeMenu();
  const folder = await pickFolder({ directory: true, title: "Export to folder" });
  if (typeof folder === "string") await exports.start(photoIds, folder, format);
}

/** Accumulated Ctrl+wheel distance needed to change the grid size by one step (~1.5 notches). */
const ZOOM_WHEEL_THRESHOLD = 150;
/** Pause after a size change during which further wheel movement is ignored. */
const ZOOM_WHEEL_COOLDOWN_MS = 250;
const GRID_SIZES = ["sm", "md", "lg"] as const;

let wheelDistance = 0;
let wheelBlockedUntil = 0;

/** Ctrl+wheel (or a touchpad pinch) steps the grid size; plain wheel keeps scrolling. */
function onWheel(event: WheelEvent) {
  if (!event.ctrlKey) return;
  event.preventDefault();
  if (event.timeStamp < wheelBlockedUntil) return;
  wheelDistance += event.deltaY;
  if (Math.abs(wheelDistance) < ZOOM_WHEEL_THRESHOLD) return;
  const index = GRID_SIZES.indexOf(ui.zoom) + (wheelDistance < 0 ? 1 : -1);
  ui.zoom = GRID_SIZES[Math.max(0, Math.min(GRID_SIZES.length - 1, index))];
  wheelDistance = 0;
  wheelBlockedUntil = event.timeStamp + ZOOM_WHEEL_COOLDOWN_MS;
}

function onKeydown(event: KeyboardEvent) {
  if (event.target instanceof HTMLInputElement || menu.value) return;
  if (event.key === "a" && (event.ctrlKey || event.metaKey)) {
    event.preventDefault();
    selection.selectAll();
  } else if (event.key === "Escape") {
    selection.clear();
  }
}

onMounted(() => {
  window.addEventListener("keydown", onKeydown);
  window.addEventListener("wheel", onWheel, { passive: false });
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeydown);
  window.removeEventListener("wheel", onWheel);
});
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
      @switch-view="openFullPreview"
    />

    <div class="w-full px-space-lg py-4" :class="view.kind === 'results' ? 'pb-28' : 'pb-16'">
      <PhotoGrid
        :zoom="ui.zoom"
        :photos="visibleCards"
        :selected="selection.selected.value"
        :markers-editable="view.kind === 'results'"
        @cycle-verdict="cycleVerdict"
        @open="openPhoto"
        @select="selection.click"
        @menu="openMenu"
      />
      <p v-if="cards.length && !visibleCards.length" class="py-16 text-center text-[13px] text-outline">
        No photos match {{ summary.activeLabel.value }}.
      </p>
    </div>

    <div
      v-if="view.kind === 'results'"
      class="fixed bottom-11 z-40 flex justify-center pointer-events-none"
      :class="ui.sidebarCollapsed ? 'left-0 right-0' : 'left-72 right-0'"
    >
      <SelectionActionBar
        class="pointer-events-auto"
        :selected-count="selection.selected.value.size"
        @select-all="selection.selectAll"
        @create-pass="nameFromBar"
        @export="exportSelection"
      />
    </div>

    <ContextMenu v-if="menu" :x="menu.x" :y="menu.y" @close="closeMenu">
      <form v-if="naming" class="px-3 py-2 space-y-1.5" @submit.prevent="createPassFromSelection">
        <p class="text-[12px] text-on-surface-variant">
          New pass with {{ selection.selected.value.size }} photo{{ selection.selected.value.size === 1 ? "" : "s" }}
        </p>
        <input
          ref="nameInput"
          v-model="passName"
          class="w-full bg-surface-container border border-outline-delicate rounded px-1.5 py-0.5 text-[13px] text-on-surface outline-none focus:border-primary-container/60"
        />
        <p v-if="menuError" class="text-[11px] text-secondary">{{ menuError }}</p>
      </form>
      <template v-else>
        <button class="w-full flex items-center gap-2 px-3 py-1.5 hover:bg-surface-hover text-left" @click="startNaming">
          <span class="material-symbols-outlined text-[15px] text-primary-container">add_circle</span>
          Create new pass… ({{ selection.selected.value.size }})
        </button>
        <div class="h-[1px] bg-divider my-1" />
        <button class="w-full flex items-center gap-2 px-3 py-1.5 hover:bg-surface-hover text-left" @click="exportSelection('raw')">
          <span class="material-symbols-outlined text-[15px] text-tertiary">file_copy</span>
          Export RAW files…
        </button>
        <button class="w-full flex items-center gap-2 px-3 py-1.5 hover:bg-surface-hover text-left" @click="exportSelection('jpg')">
          <span class="material-symbols-outlined text-[15px] text-tertiary">image</span>
          Export JPGs (max 5 MB)…
        </button>
      </template>
    </ContextMenu>
  </div>
</template>
