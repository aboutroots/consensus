<script setup lang="ts">
import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import CollectionItem from "@/components/CollectionItem.vue";
import { useOpenFolder } from "@/composables/useOpenFolder";
import { useLibraryStore } from "@/stores/library";

const library = useLibraryStore();
const route = useRoute();
const router = useRouter();
const { openFolder, error } = useOpenFolder();

const activeCollectionId = computed(() => Number(route.params.collectionId) || null);

function showNegatives(collectionId: number) {
  router.push({ name: "negatives", params: { collectionId } });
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
        <span class="text-[11px] uppercase tracking-widest text-outline font-medium">Collections</span>
      </div>
      <button class="flex items-center text-outline hover:text-on-surface transition-colors" title="Collapse all">
        <span class="material-symbols-outlined text-[14px]">unfold_less</span>
      </button>
    </div>

    <div class="flex-1 overflow-y-auto p-2 text-[12px] space-y-3">
      <CollectionItem
        v-for="collection in library.collections"
        :key="collection.id"
        :name="collection.name"
        :count="collection.photoCount"
        :expanded="collection.id === activeCollectionId"
        @select="showNegatives(collection.id)"
      >
        <div
          class="flex items-center justify-between py-1 px-2 rounded-md cursor-pointer transition-colors hover:bg-surface-container-low hover:text-on-surface"
          :class="route.name === 'negatives' || route.name === 'negatives-preview' ? 'bg-surface-container-low text-on-surface' : 'text-on-surface-variant'"
          @click="showNegatives(collection.id)"
        >
          <div class="flex items-center gap-1.5 truncate">
            <span class="material-symbols-outlined text-[14px] text-outline">photo_library</span>
            <span class="truncate font-light">Original Negatives</span>
          </div>
          <span class="text-[11px] text-outline font-light">{{ collection.photoCount.toLocaleString() }}</span>
        </div>
        <button
          class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-lowest hover:bg-surface-container border border-dashed border-outline-delicate hover:border-primary-container/40 rounded-lg text-on-surface-variant hover:text-on-surface text-[11px] transition-colors"
        >
          <span class="material-symbols-outlined text-[13px] text-primary-container">add_circle</span>
          <span>+ Add Pass</span>
        </button>
      </CollectionItem>
    </div>
    <div class="p-2 border-t border-panel-border bg-panel flex flex-col gap-1.5">
      <button
        class="w-full flex items-center justify-center gap-1.5 py-1.5 px-2 bg-surface-container-low hover:bg-surface-hover border border-outline-delicate rounded-lg text-on-surface text-[11px] transition-colors"
        @click="openFolder"
      >
        <span class="material-symbols-outlined text-[14px] text-primary-container">add</span>
        <span class="font-medium">+ New Collection</span>
      </button>
      <p v-if="error" class="px-2 text-[10px] text-secondary">{{ error }}</p>
    </div>
  </aside>
</template>
