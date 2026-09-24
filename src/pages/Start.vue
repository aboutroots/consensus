<script setup lang="ts">
import { watchEffect } from "vue";
import { useRouter } from "vue-router";
import { useOpenFolder } from "@/composables/useOpenFolder";
import { galleryLocation } from "@/router/views";
import { useLibraryStore } from "@/stores/library";

const library = useLibraryStore();
const router = useRouter();
const { openFolder, error } = useOpenFolder();

watchEffect(() => {
  const first = library.collections[0];
  if (first) router.replace(galleryLocation({ kind: "negatives", collectionId: first.id }));
});
</script>

<template>
  <div
    v-if="library.loaded && library.collections.length === 0"
    class="h-[calc(100vh-2.25rem-2rem)] flex flex-col items-center justify-center gap-3 text-on-surface-variant"
  >
    <button
      class="flex items-center gap-1.5 py-1.5 px-3 bg-surface-container-low hover:bg-surface-hover border border-outline-delicate rounded-lg text-on-surface text-[12px] transition-colors"
      @click="openFolder"
    >
      <span class="material-symbols-outlined text-[15px] text-primary-container">folder_open</span>
      Open a folder of RAW photos
    </button>
    <p v-if="error" class="text-[11px] text-secondary">{{ error }}</p>
  </div>
</template>
