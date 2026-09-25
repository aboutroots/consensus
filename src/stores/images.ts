import { acceptHMRUpdate, defineStore } from "pinia";
import { computed, ref } from "vue";
import * as api from "@/api/images";
import type { PhotoImageUrls, PhotoMetadata } from "@/api/images";

/** How many Photos have their images generated at the same time. */
const MAX_IN_FLIGHT = 4;

/**
 * Thumbnail and preview URLs of Photos, generated on demand and remembered for the session.
 *
 * Callers say which Photos they need now (`want`) and which they no longer need (`unwant`). The
 * most recently wanted Photos are generated first, and Photos unwanted before their turn are
 * dropped, so whatever is on screen right now wins over what was scrolled past.
 */
export const useImagesStore = defineStore("images", () => {
  const urls = ref<Record<number, PhotoImageUrls>>({});
  const failed = ref<Record<number, string>>({});
  const metadata = ref<Record<number, PhotoMetadata>>({});
  /** Photos waiting for generation, most urgent first. */
  const queue = ref<number[]>([]);
  const inFlight = ref(new Set<number>());
  /** Photos finished (or failed) since the queue was last empty, for progress reporting. */
  const finishedInBatch = ref(0);

  function isSettled(photoId: number) {
    return photoId in urls.value || photoId in failed.value || inFlight.value.has(photoId);
  }

  /** Puts Photos at the front of the queue, keeping their given order. */
  function want(photoIds: number[]) {
    const fresh = photoIds.filter((id) => !isSettled(id));
    if (!fresh.length) return;
    if (!queue.value.length && !inFlight.value.size) finishedInBatch.value = 0;
    const freshSet = new Set(fresh);
    queue.value = [...fresh, ...queue.value.filter((id) => !freshSet.has(id))];
    pump();
  }

  /** Drops Photos from the queue unless their generation already started. */
  function unwant(photoIds: number[]) {
    const dropped = new Set(photoIds);
    queue.value = queue.value.filter((id) => !dropped.has(id));
  }

  function pump() {
    while (inFlight.value.size < MAX_IN_FLIGHT && queue.value.length) {
      const [id, ...rest] = queue.value;
      queue.value = rest;
      inFlight.value.add(id);
      api
        .photoImages(id)
        .then((result) => (urls.value[id] = result))
        .catch((error) => (failed.value[id] = String(error)))
        .finally(() => {
          inFlight.value.delete(id);
          finishedInBatch.value++;
          pump();
        });
    }
  }

  async function loadMetadata(photoId: number) {
    if (metadata.value[photoId]) return;
    metadata.value[photoId] = await api.photoMetadata(photoId);
  }

  /** Progress of the current burst of generation, or null when nothing is waiting or running. */
  const progress = computed(() => {
    const remaining = queue.value.length + inFlight.value.size;
    return remaining > 0 ? { done: finishedInBatch.value, total: finishedInBatch.value + remaining } : null;
  });

  return { urls, failed, metadata, want, unwant, loadMetadata, progress };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useImagesStore, import.meta.hot));
