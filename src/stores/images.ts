import { acceptHMRUpdate, defineStore } from "pinia";
import { computed, ref } from "vue";
import * as api from "@/api/images";
import type { PhotoImageUrls, PhotoMetadata } from "@/api/images";

/** Thumbnail and preview URLs of Photos, requested once per Photo and remembered for the session. */
export const useImagesStore = defineStore("images", () => {
  const urls = ref<Record<number, PhotoImageUrls>>({});
  const failed = ref<Record<number, string>>({});
  const metadata = ref<Record<number, PhotoMetadata>>({});
  const requested = new Set<number>();
  const pending = ref(0);
  const batchSize = ref(0);

  /** Starts generating images for `photoIds`, in order; Photos already requested are skipped. */
  function request(photoIds: number[]) {
    const fresh = photoIds.filter((id) => !requested.has(id));
    if (pending.value === 0) batchSize.value = 0;
    batchSize.value += fresh.length;
    pending.value += fresh.length;
    for (const id of fresh) {
      requested.add(id);
      api
        .photoImages(id)
        .then((result) => (urls.value[id] = result))
        .catch((error) => (failed.value[id] = String(error)))
        .finally(() => pending.value--);
    }
  }

  async function loadMetadata(photoId: number) {
    if (metadata.value[photoId]) return;
    metadata.value[photoId] = await api.photoMetadata(photoId);
  }

  /** Progress of the current generation batch, or null when nothing is being generated. */
  const progress = computed(() =>
    pending.value > 0 ? { done: batchSize.value - pending.value, total: batchSize.value } : null,
  );

  return { urls, failed, metadata, request, loadMetadata, progress };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useImagesStore, import.meta.hot));
