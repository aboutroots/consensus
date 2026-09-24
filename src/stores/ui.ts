import { acceptHMRUpdate, defineStore } from "pinia";
import { ref } from "vue";
import type { DecisionState } from "@/domain/decision";
import type { ResultsFilter } from "@/domain/results";

/** Which Photos the gallery and viewer show: all of them, or only those in one Decision state. */
export type PhotoFilter = "all" | DecisionState;

export type GridZoom = "sm" | "md" | "lg";

/** Where the user is looking, beyond what the route encodes. */
export const useUiStore = defineStore("ui", () => {
  /** The Photo last shown in the single-photo viewer, so the gallery can bring it back into view. */
  const lastPhotoId = ref<number | null>(null);
  const filter = ref<PhotoFilter>("all");
  const zoom = ref<GridZoom>("md");
  /** Which Photos the Results view shows. */
  const resultsFilter = ref<ResultsFilter>({ kind: "all" });

  return { lastPhotoId, filter, zoom, resultsFilter };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useUiStore, import.meta.hot));
