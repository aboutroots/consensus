import { computed, watch, type Ref } from "vue";
import type { DecisionState } from "@/domain/decision";
import type { GalleryView } from "@/router/views";
import { useDecisionsStore } from "@/stores/decisions";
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
 * Cards for the Photos a view shows, with Decision states as that view may show them. Loads the
 * list and the Pass Decisions, and requests images, as soon as the view is known.
 */
export function usePhotoCards(view: Ref<GalleryView>) {
  const library = useLibraryStore();
  const images = useImagesStore();
  const decisions = useDecisionsStore();

  watch(
    view,
    async (current) => {
      if (current.kind !== "negatives") decisions.load(current.passId);
      await library.loadPhotos(current);
      images.request(library.photosOf(current).map((photo) => photo.id));
    },
    { immediate: true, deep: true },
  );

  return computed<PhotoCardData[]>(() =>
    library.photosOf(view.value).map((photo, position) => ({
      id: photo.id,
      src: images.urls[photo.id]?.thumbnail,
      alt: photo.filename,
      filename: photo.filename,
      index: String(position + 1),
      status: decisions.stateIn(view.value, photo.id),
    })),
  );
}
