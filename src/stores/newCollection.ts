import { acceptHMRUpdate, defineStore } from "pinia";
import { open } from "@tauri-apps/plugin-dialog";
import { ref } from "vue";
import * as api from "@/api/collections";
import type { Collection, FolderSummary } from "@/api/collections";
import { useLibraryStore } from "@/stores/library";

/**
 * Starting a Collection: the user picks any photo (so the RAW files are visible while browsing),
 * the folder it is in is summarised, and nothing is created until that summary is confirmed.
 */
export const useNewCollectionStore = defineStore("newCollection", () => {
  const library = useLibraryStore();
  /** The folder waiting for confirmation, if any. */
  const candidate = ref<FolderSummary | null>(null);
  const error = ref<string | null>(null);

  async function pick() {
    error.value = null;
    const extensions = await api.rawExtensions();
    const picked = await open({
      title: "Pick any photo in the folder to add",
      multiple: false,
      directory: false,
      filters: [
        // File dialogs on Linux match case-sensitively, and cameras often write upper-case names.
        { name: "RAW photos", extensions: [...extensions, ...extensions.map((ext) => ext.toUpperCase())] },
        { name: "All files", extensions: ["*"] },
      ],
    });
    if (typeof picked !== "string") return;
    try {
      candidate.value = await api.inspectFolder(picked);
    } catch (e) {
      error.value = String(e);
    }
  }

  /** Creates the Collection from the confirmed folder; returns it, or null if that failed. */
  async function confirm(): Promise<Collection | null> {
    if (!candidate.value) return null;
    try {
      const collection = await library.createCollectionFromFolder(candidate.value.folder);
      candidate.value = null;
      return collection;
    } catch (e) {
      error.value = String(e);
      return null;
    }
  }

  function cancel() {
    candidate.value = null;
    error.value = null;
  }

  return { candidate, error, pick, confirm, cancel };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useNewCollectionStore, import.meta.hot));
