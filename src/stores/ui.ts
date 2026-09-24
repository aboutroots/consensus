import { defineStore } from "pinia";
import { ref } from "vue";

/** Where the user is looking, beyond what the route encodes. */
export const useUiStore = defineStore("ui", () => {
  /** The Photo last shown in the single-photo viewer, so the gallery can bring it back into view. */
  const lastPhotoId = ref<number | null>(null);

  return { lastPhotoId };
});
