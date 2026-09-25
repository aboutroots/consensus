<script setup lang="ts">
import { computed, reactive } from "vue";
import { useRoute, useRouter } from "vue-router";
import CollectionItem from "@/components/CollectionItem.vue";
import SidebarPass from "@/components/SidebarPass.vue";
import { useOpenFolder } from "@/composables/useOpenFolder";
import { galleryLocation, viewFromRoute } from "@/router/views";
import { useLibraryStore } from "@/stores/library";
import { useUiStore } from "@/stores/ui";

const library = useLibraryStore();
const ui = useUiStore();
const route = useRoute();
const router = useRouter();
const { openFolder, error } = useOpenFolder();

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

async function addPass(collectionId: number) {
  const pass = await library.createPass(collectionId);
  const together = pass.participants.find((participant) => participant.isTogether);
  if (together) router.push(galleryLocation({ kind: "participant", passId: pass.id, participantId: together.id }));
}
</script>

<template>
  <aside
    class="fixed left-0 top-9 bottom-0 bg-panel border-r border-outline-delicate flex flex-col z-40 w-72"
  >
    <div
      class="h-8 px-space-md flex items-center justify-between border-b border-panel-border text-on-surface-variant"
    >
      <div class="flex items-center gap-1.5">
        <span class="material-symbols-outlined text-[14px] text-primary-container">folder_supervised</span>
        <span class="text-[12px] uppercase tracking-widest text-outline font-medium">Collections</span>
      </div>
      <button
        class="flex items-center text-outline hover:text-on-surface transition-colors"
        title="Hide the sidebar"
        @click="ui.sidebarCollapsed = true"
      >
        <span class="material-symbols-outlined text-[16px]">left_panel_close</span>
      </button>
    </div>

    <div class="flex-1 overflow-y-auto p-2 text-[13px] space-y-3">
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
          :class="view?.kind === 'negatives' ? 'bg-surface-container-low text-on-surface' : 'text-on-surface-variant'"
          @click="showNegatives(collection.id)"
        >
          <div class="flex items-center gap-1.5 truncate">
            <span class="material-symbols-outlined text-[14px] text-outline">photo_library</span>
            <span class="truncate font-normal">Original Negatives</span>
          </div>
          <span class="text-[12px] text-outline font-normal">{{ collection.photoCount.toLocaleString() }}</span>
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
        <button
          class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-lowest hover:bg-surface-container border border-dashed border-outline-delicate hover:border-primary-container/40 rounded-lg text-on-surface-variant hover:text-on-surface text-[12px] transition-colors"
          @click="addPass(collection.id)"
        >
          <span class="material-symbols-outlined text-[13px] text-primary-container">add_circle</span>
          <span>+ Add Pass</span>
        </button>
      </CollectionItem>
    </div>
    <div class="p-2 border-t border-panel-border bg-panel flex flex-col gap-1.5">
      <button
        class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-low hover:bg-surface-hover border border-outline-delicate rounded-lg text-on-surface text-[12px] transition-colors"
        @click="openFolder"
      >
        <span class="material-symbols-outlined text-[14px] text-primary-container">add</span>
        <span class="font-medium">+ New Collection</span>
      </button>
      <p v-if="error" class="px-2 text-[11px] text-secondary">{{ error }}</p>
    </div>
  </aside>
</template>
