import { open } from "@tauri-apps/plugin-dialog";
import { ref } from "vue";
import { useRouter } from "vue-router";
import { galleryLocation } from "@/router/views";
import { useLibraryStore } from "@/stores/library";

/** Picks a folder, turns it into a Collection, and shows its Original Negatives. */
export function useOpenFolder() {
  const library = useLibraryStore();
  const router = useRouter();
  const error = ref<string | null>(null);

  async function openFolder() {
    error.value = null;
    const folder = await open({ directory: true, title: "Choose a folder of RAW photos" });
    if (typeof folder !== "string") return;
    try {
      const collection = await library.createCollectionFromFolder(folder);
      await router.push(galleryLocation({ kind: "negatives", collectionId: collection.id }));
    } catch (e) {
      error.value = String(e);
    }
  }

  return { openFolder, error };
}
