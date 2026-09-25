import { acceptHMRUpdate, defineStore } from "pinia";
import { ref, watch, type Ref } from "vue";
import type { DecisionState } from "@/domain/decision";
import type { ResultsFilter } from "@/domain/results";

/** Which Photos the gallery and viewer show: all of them, or only those in one Decision state. */
export type PhotoFilter = "all" | DecisionState;

export type GridZoom = "sm" | "md" | "lg";

const STORAGE_KEY = "consensus.ui";

function readSaved(): Record<string, unknown> {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
  } catch {
    return {};
  }
}

/**
 * Where the user is looking, beyond what the route encodes, plus the last route itself. Everything
 * here is saved in the browser storage, so reopening the app returns to the same place; losing it
 * only means starting from the first Collection.
 */
export const useUiStore = defineStore("ui", () => {
  const saved = readSaved();
  const restore = <T>(key: string, fallback: T): Ref<T> => ref((saved[key] as T) ?? fallback) as Ref<T>;

  /** The Photo last shown in the single-photo viewer, so the gallery can bring it back into view. */
  const lastPhotoId = restore<number | null>("lastPhotoId", null);
  const filter = restore<PhotoFilter>("filter", "all");
  const zoom = restore<GridZoom>("zoom", "md");
  /** Which Photos the Results view shows. */
  const resultsFilter = restore<ResultsFilter>("resultsFilter", { kind: "all" });
  /** Full path of the last route inside a Collection, to reopen on start. */
  const lastRoute = restore<string | null>("lastRoute", null);
  const sidebarCollapsed = restore<boolean>("sidebarCollapsed", false);
  /** Viewer only: the stats strip above the photo is hidden. */
  const viewerStripHidden = restore<boolean>("viewerStripHidden", false);
  /** Viewer only: the filmstrip below the photo is hidden. */
  const filmstripHidden = restore<boolean>("filmstripHidden", false);

  watch(
    [lastPhotoId, filter, zoom, resultsFilter, lastRoute, sidebarCollapsed, viewerStripHidden, filmstripHidden],
    () => {
      const state = {
        lastPhotoId: lastPhotoId.value,
        filter: filter.value,
        zoom: zoom.value,
        resultsFilter: resultsFilter.value,
        lastRoute: lastRoute.value,
        sidebarCollapsed: sidebarCollapsed.value,
        viewerStripHidden: viewerStripHidden.value,
        filmstripHidden: filmstripHidden.value,
      };
      try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
      } catch {
        // Storage can be unavailable; the app then simply starts fresh next time.
      }
    },
    { deep: true },
  );

  return {
    lastPhotoId,
    filter,
    zoom,
    resultsFilter,
    lastRoute,
    sidebarCollapsed,
    viewerStripHidden,
    filmstripHidden,
  };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useUiStore, import.meta.hot));
