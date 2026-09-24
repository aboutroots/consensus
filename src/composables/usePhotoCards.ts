import { computed, watch, type Ref } from "vue";
import type { DecisionState } from "@/domain/decision";
import { useImagesStore } from "@/stores/images";
import { useLibraryStore } from "@/stores/library";

/** What a gallery or filmstrip card shows for one Photo. */
export interface PhotoCardData {
  id: number;
  src?: string;
  alt: string;
  filename: string;
  /** 1-based position within the list, as displayed. */
  index: string;
  status: DecisionState;
}

/**
 * Cards for the Original Negatives of a Collection, loading the Photo list and requesting their
 * images as soon as the Collection is known.
 */
export function usePhotoCards(collectionId: Ref<number>) {
  const library = useLibraryStore();
  const images = useImagesStore();

  watch(
    collectionId,
    async (id) => {
      await library.loadPhotos(id);
      images.request((library.photosByCollection[id] ?? []).map((photo) => photo.id));
    },
    { immediate: true },
  );

  return computed<PhotoCardData[]>(() =>
    (library.photosByCollection[collectionId.value] ?? []).map((photo, position) => ({
      id: photo.id,
      src: images.urls[photo.id]?.thumbnail,
      alt: photo.filename,
      filename: photo.filename,
      index: String(position + 1),
      status: "undecided",
    })),
  );
}
