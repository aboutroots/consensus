import { computed, watch, type Ref } from "vue";
import type { DecisionState } from "@/domain/decision";
import type { GalleryView } from "@/router/views";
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

/** Cards for the Photos a view shows, loading the list and requesting images as soon as it is known. */
export function usePhotoCards(view: Ref<GalleryView>) {
  const library = useLibraryStore();
  const images = useImagesStore();

  watch(
    view,
    async (current) => {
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
      status: "undecided",
    })),
  );
}
