import { defineStore } from "pinia";
import { ref } from "vue";
import * as api from "@/api/collections";
import type { Collection, Photo } from "@/api/collections";

/** The Collections on this machine and the Photos of each, mirrored from the database. */
export const useLibraryStore = defineStore("library", () => {
  const collections = ref<Collection[]>([]);
  const photosByCollection = ref<Record<number, Photo[]>>({});
  const loaded = ref(false);

  async function loadCollections() {
    collections.value = await api.listCollections();
    loaded.value = true;
  }

  async function createCollectionFromFolder(folder: string): Promise<Collection> {
    const collection = await api.createCollectionFromFolder(folder);
    collections.value.push(collection);
    return collection;
  }

  /** Loads a Collection's Original Negatives once; later calls reuse the cached list. */
  async function loadPhotos(collectionId: number) {
    if (!photosByCollection.value[collectionId]) {
      photosByCollection.value[collectionId] = await api.collectionPhotos(collectionId);
    }
  }

  function collectionById(id: number): Collection | undefined {
    return collections.value.find((collection) => collection.id === id);
  }

  return {
    collections,
    photosByCollection,
    loaded,
    loadCollections,
    createCollectionFromFolder,
    loadPhotos,
    collectionById,
  };
});
