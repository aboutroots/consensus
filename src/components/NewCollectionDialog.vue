<script setup lang="ts">
import { useRouter } from "vue-router";
import { galleryLocation } from "@/router/views";
import { useNewCollectionStore } from "@/stores/newCollection";

const newCollection = useNewCollectionStore();
const router = useRouter();

async function create() {
  const collection = await newCollection.confirm();
  if (collection) router.push(galleryLocation({ kind: "negatives", collectionId: collection.id }));
}
</script>

<template>
  <div
    v-if="newCollection.candidate"
    class="fixed inset-0 z-[70] flex items-center justify-center bg-background/60"
  >
    <div class="w-[32rem] p-5 space-y-3 bg-viewer-pill border border-outline-variant rounded-xl shadow-2xl text-[16px] text-on-surface">
      <p class="font-medium text-[18px]">New collection “{{ newCollection.candidate.name }}”</p>
      <p class="text-[14px] text-on-surface-variant break-all">{{ newCollection.candidate.folder }}</p>
      <p v-if="newCollection.candidate.rawCount">
        {{ newCollection.candidate.rawCount.toLocaleString() }} RAW photo{{ newCollection.candidate.rawCount === 1 ? "" : "s" }}
        in this folder (subfolders are not included).
      </p>
      <p v-else class="text-secondary">This folder has no RAW photos. Pick a photo in the folder you want to add.</p>
      <p v-if="newCollection.error" class="text-[14px] text-secondary">{{ newCollection.error }}</p>
      <div class="flex justify-end gap-2 pt-1">
        <button
          class="px-3 py-1.5 rounded-lg border border-outline-delicate bg-surface-container hover:bg-surface-hover"
          @click="newCollection.cancel"
        >
          Cancel
        </button>
        <button
          class="px-3 py-1.5 rounded-lg border border-primary/50 bg-primary-container text-on-primary font-medium hover:bg-primary disabled:opacity-40"
          :disabled="!newCollection.candidate.rawCount"
          @click="create"
        >
          Create collection
        </button>
      </div>
    </div>
  </div>
</template>
