<script setup lang="ts">
import { computed, reactive, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import CollectionItem from "@/components/CollectionItem.vue";
import SidebarPass from "@/components/SidebarPass.vue";
import { useNewCollectionStore } from "@/stores/newCollection";
import { galleryLocation, viewFromRoute } from "@/router/views";
import { useLibraryStore } from "@/stores/library";
import { useUiStore } from "@/stores/ui";

const library = useLibraryStore();
const ui = useUiStore();
const route = useRoute();
const router = useRouter();
const newCollection = useNewCollectionStore();

const view = computed(() => viewFromRoute(route));
const activeCollectionId = computed(() => (view.value ? library.collectionOf(view.value)?.id : undefined));
const activePassId = computed(() => (view.value && view.value.kind !== "negatives" ? view.value.passId : undefined));

/** Passes the user expanded or collapsed by hand; the active Pass is expanded unless collapsed here. */
const toggled = reactive(new Map<number, boolean>());
/** Collections the user expanded or collapsed by hand; same rule as for Passes. */
const toggledCollections = reactive(new Map<number, boolean>());

function isCollectionExpanded(collectionId: number) {
  return toggledCollections.get(collectionId) ?? collectionId === activeCollectionId.value;
}

/** Deletes a Collection; if it was on screen, the start page picks what to show next. */
async function deleteCollection(collectionId: number) {
  const wasShown = collectionId === activeCollectionId.value;
  await library.deleteCollection(collectionId);
  if (wasShown) router.push({ name: "start" });
}

function isExpanded(passId: number) {
  return toggled.get(passId) ?? passId === activePassId.value;
}

function showNegatives(collectionId: number) {
  router.push(galleryLocation({ kind: "negatives", collectionId }));
}

/** The Collection whose "+ Add Pass" is asking how to start the new Pass, if any. */
const choosingStartFor = ref<number | null>(null);

/** Creates a Pass that starts empty or with all Original Negatives, and opens it. */
async function addPass(collectionId: number, startWith: "nothing" | "negatives") {
  choosingStartFor.value = null;
  const pass = await library.createPass(collectionId, startWith === "nothing" ? { photoIds: [] } : {});
  const together = pass.participants.find((participant) => participant.isTogether);
  if (together) router.push(galleryLocation({ kind: "participant", passId: pass.id, participantId: together.id }));
}
</script>

<template>
  <aside
    class="fixed left-0 top-9 bottom-0 bg-panel border-r border-outline-delicate flex flex-col z-40 w-80"
  >
    <div
      class="h-8 px-space-md flex items-center justify-between border-b border-panel-border text-on-surface-variant"
    >
      <div class="flex items-center gap-1.5">
        <span class="material-symbols-outlined text-[17px] text-primary-container">folder_supervised</span>
        <span class="text-[14px] uppercase tracking-widest text-outline font-medium">Collections</span>
      </div>
      <button
        class="flex items-center text-outline hover:text-on-surface transition-colors"
        title="Hide the sidebar"
        @click="ui.sidebarCollapsed = true"
      >
        <span class="material-symbols-outlined text-[19px]">left_panel_close</span>
      </button>
    </div>

    <div class="flex-1 overflow-y-auto p-2 text-[16px] space-y-3">
      <CollectionItem
        v-for="collection in library.collections"
        :key="collection.id"
        :name="collection.name"
        :count="collection.photoCount"
        :expanded="isCollectionExpanded(collection.id)"
        @toggle="toggledCollections.set(collection.id, !isCollectionExpanded(collection.id))"
        @select="showNegatives(collection.id)"
        @rename="library.renameCollection(collection.id, $event)"
        @delete="deleteCollection(collection.id)"
      >
        <div
          class="flex items-center justify-between py-1 px-2 rounded-md cursor-pointer transition-colors hover:bg-surface-container-low hover:text-on-surface"
          :class="view?.kind === 'negatives' ? 'bg-selected text-on-surface' : 'text-on-surface-variant'"
          @click="showNegatives(collection.id)"
        >
          <div class="flex items-center gap-1.5 truncate">
            <span class="material-symbols-outlined text-[17px] text-outline">photo_library</span>
            <span class="truncate font-normal">Original Negatives</span>
          </div>
          <span class="text-[14px] text-outline font-normal">{{ collection.photoCount.toLocaleString() }}</span>
        </div>
        <div class="space-y-1.5">
          <SidebarPass
            v-for="pass in library.passesOf(collection.id)"
            :key="pass.id"
            :pass="pass"
            :expanded="isExpanded(pass.id)"
            @toggle="toggled.set(pass.id, !isExpanded(pass.id))"
          />
        </div>
        <div
          v-if="choosingStartFor === collection.id"
          class="rounded-lg border border-dashed border-primary-container/40 p-1.5 space-y-1 text-[14px]"
        >
          <p class="px-1 text-[13px] text-outline">Start the new pass with…</p>
          <button
            class="w-full flex items-center gap-2 px-2 py-1 rounded-md hover:bg-surface-hover text-left text-on-surface"
            @click="addPass(collection.id, 'nothing')"
          >
            <span class="material-symbols-outlined text-[16px] text-outline">check_box_outline_blank</span>
            No photos (add them later)
          </button>
          <button
            class="w-full flex items-center gap-2 px-2 py-1 rounded-md hover:bg-surface-hover text-left text-on-surface"
            @click="addPass(collection.id, 'negatives')"
          >
            <span class="material-symbols-outlined text-[16px] text-primary-container">photo_library</span>
            All {{ collection.photoCount.toLocaleString() }} Original Negatives
          </button>
          <button class="w-full px-2 py-0.5 text-left text-[13px] text-outline hover:text-on-surface" @click="choosingStartFor = null">
            Cancel
          </button>
        </div>
        <button
          v-else
          class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-lowest hover:bg-surface-container border border-dashed border-outline-delicate hover:border-primary-container/40 rounded-lg text-on-surface-variant hover:text-on-surface text-[14px] transition-colors"
          @click="choosingStartFor = collection.id"
        >
          <span class="material-symbols-outlined text-[16px] text-primary-container">add_circle</span>
          <span>+ Add Pass</span>
        </button>
      </CollectionItem>
    </div>
    <div class="p-2 border-t border-panel-border bg-panel flex flex-col gap-1.5">
      <button
        class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-low hover:bg-surface-hover border border-outline-delicate rounded-lg text-on-surface text-[14px] transition-colors"
        @click="newCollection.pick"
      >
        <span class="material-symbols-outlined text-[17px] text-primary-container">add</span>
        <span class="font-medium">+ New Collection</span>
      </button>
      <p v-if="newCollection.error && !newCollection.candidate" class="px-2 text-[13px] text-secondary">{{ newCollection.error }}</p>
    </div>
  </aside>
</template>
