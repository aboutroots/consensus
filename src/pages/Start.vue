<script setup lang="ts">
import { watchEffect } from "vue";
import { useRouter } from "vue-router";
import { useNewCollectionStore } from "@/stores/newCollection";
import { galleryLocation, viewFromRoute, type GalleryView } from "@/router/views";
import { useLibraryStore } from "@/stores/library";
import { useUiStore } from "@/stores/ui";

const library = useLibraryStore();
const ui = useUiStore();
const router = useRouter();
const newCollection = useNewCollectionStore();

/** Whether everything a view refers to still exists. */
function exists(view: GalleryView): boolean {
  if (view.kind === "negatives") return Boolean(library.collectionById(view.collectionId));
  if (view.kind === "results") return Boolean(library.passById(view.passId));
  return Boolean(library.participantById(view.passId, view.participantId));
}

/** Reopens the last session's route when it still leads somewhere, else the first Collection. */
watchEffect(() => {
  if (!library.loaded) return;
  const saved = ui.lastRoute ? router.resolve(ui.lastRoute) : null;
  const savedView = saved ? viewFromRoute(saved) : null;
  if (saved && savedView && exists(savedView)) {
    router.replace(saved.fullPath);
    return;
  }
  const first = library.collections[0];
  if (first) router.replace(galleryLocation({ kind: "negatives", collectionId: first.id }));
});
</script>

<template>
  <div
    v-if="library.loaded && library.collections.length === 0"
    class="h-full flex flex-col items-center justify-center gap-3 text-on-surface-variant"
  >
    <button
      class="flex items-center gap-1.5 py-1.5 px-3 bg-surface-container-low hover:bg-surface-hover border border-outline-delicate rounded-lg text-on-surface text-[16px] transition-colors"
      @click="newCollection.pick"
    >
      <span class="material-symbols-outlined text-[18px] text-primary-container">folder_open</span>
      Open a folder of RAW photos
    </button>
    <p v-if="newCollection.error && !newCollection.candidate" class="text-[14px] text-secondary">{{ newCollection.error }}</p>
  </div>
</template>
