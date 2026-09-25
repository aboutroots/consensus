import { computed, watch, type Ref } from "vue";
import type { Verdict } from "@/api/decisions";
import type { DecisionState } from "@/domain/decision";
import { participantInitials } from "@/domain/participants";
import type { Verdicts } from "@/domain/results";
import type { GalleryView } from "@/router/views";
import type { PhotoFilter } from "@/stores/ui";
import { useDecisionsStore } from "@/stores/decisions";
import { useImagesStore } from "@/stores/images";
import { useLibraryStore } from "@/stores/library";

/** One Participant's verdict shown on a card, labelled with their initials. */
export interface VerdictMarker {
  participantId: number;
  name: string;
  initials: string;
  verdict?: Verdict;
}

/** What a gallery or filmstrip card shows for one Photo. */
export interface PhotoCardData {
  id: number;
  src?: string;
  alt: string;
  filename: string;
  /** 1-based position within the list, as displayed. */
  index: string;
  status: DecisionState;
  /** Every verdict on this Photo the view may show, keyed by Participant id. */
  verdicts: Verdicts;
  /** Other Participants' verdicts, shown in Together and Results only. */
  markers: VerdictMarker[];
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

  /** Participants whose markers the view shows: every Person in Together, everyone in Results. */
  const markedParticipants = computed(() => {
    const current = view.value;
    if (current.kind === "negatives") return [];
    const participants = library.passById(current.passId)?.participants ?? [];
    if (current.kind === "results") return participants;
    const viewer = participants.find((p) => p.id === current.participantId);
    return viewer?.isTogether ? participants.filter((p) => !p.isTogether) : [];
  });

  const initials = computed(() => {
    const current = view.value;
    return participantInitials(current.kind === "negatives" ? [] : (library.passById(current.passId)?.participants ?? []));
  });

  return computed<PhotoCardData[]>(() =>
    library.photosOf(view.value).map((photo, position) => {
      const verdicts = decisions.verdictsIn(view.value, photo.id);
      const participants = markedParticipants.value;
      return {
        id: photo.id,
        src: images.urls[photo.id]?.thumbnail,
        alt: photo.filename,
        filename: photo.filename,
        index: String(position + 1),
        status: decisions.stateIn(view.value, photo.id),
        verdicts,
        markers: participants.map((participant) => ({
          participantId: participant.id,
          name: participant.name,
          initials: initials.value.get(participant.id) ?? "?",
          verdict: verdicts[participant.id],
        })),
      };
    }),
  );
}

/**
 * The cards matching `filter`. The card with `keepId`, if any, stays in the list even when it no
 * longer matches, so deciding on the shown Photo does not pull it out from under the viewer.
 */
export function filterCards(cards: PhotoCardData[], filter: PhotoFilter, keepId?: number): PhotoCardData[] {
  if (filter === "all") return cards;
  return cards.filter((card) => card.status === filter || card.id === keepId);
}
