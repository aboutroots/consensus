import { acceptHMRUpdate, defineStore } from "pinia";
import { ref } from "vue";
import * as api from "@/api/decisions";
import type { Verdict } from "@/api/decisions";
import type { DecisionState } from "@/domain/decision";
import type { Verdicts } from "@/domain/results";
import type { GalleryView } from "@/router/views";
import { useLibraryStore } from "@/stores/library";

/** Verdicts keyed by Participant, then Photo. */
type VerdictsByParticipant = Record<number, Record<number, Verdict>>;

/**
 * Decisions of every loaded Pass, mirrored from the database.
 *
 * Holds everyone's Decisions, but views read them only through `verdictsIn`, which decides what
 * each view may see: a Person (Blind Mode) sees only their own Decisions; Together and Results see
 * every Participant's; Original Negatives has none.
 */
export const useDecisionsStore = defineStore("decisions", () => {
  const library = useLibraryStore();
  const byPass = ref<Record<number, VerdictsByParticipant>>({});

  async function load(passId: number) {
    if (byPass.value[passId]) return;
    const loaded: VerdictsByParticipant = {};
    for (const decision of await api.passDecisions(passId)) {
      (loaded[decision.participantId] ??= {})[decision.photoId] = decision.verdict;
    }
    byPass.value[passId] = loaded;
  }

  /** Records (or with `null`, clears) a verdict, updating the store before the database confirms. */
  async function decide(passId: number, participantId: number, photoId: number, verdict: Verdict | null) {
    const verdicts = ((byPass.value[passId] ??= {})[participantId] ??= {});
    const previous = verdicts[photoId];
    if (verdict) verdicts[photoId] = verdict;
    else delete verdicts[photoId];
    try {
      await api.setDecision(participantId, photoId, verdict);
    } catch (error) {
      if (previous) verdicts[photoId] = previous;
      else delete verdicts[photoId];
      throw error;
    }
  }

  /** The verdicts on a Photo that `view` is allowed to show, keyed by Participant id. */
  function verdictsIn(view: GalleryView, photoId: number): Verdicts {
    if (view.kind === "negatives") return {};
    const pass = byPass.value[view.passId] ?? {};
    if (view.kind === "participant" && !library.participantById(view.passId, view.participantId)?.isTogether) {
      const own = pass[view.participantId]?.[photoId];
      return own ? { [view.participantId]: own } : {};
    }
    const visible: Verdicts = {};
    for (const [participantId, verdicts] of Object.entries(pass)) {
      const verdict = verdicts[photoId];
      if (verdict) visible[Number(participantId)] = verdict;
    }
    return visible;
  }

  /** The viewing Participant's own Decision state on a Photo; always Undecided outside a Participant's view. */
  function stateIn(view: GalleryView, photoId: number): DecisionState {
    if (view.kind !== "participant") return "undecided";
    return verdictsIn(view, photoId)[view.participantId] ?? "undecided";
  }

  /** Moves a Participant's verdict on a Photo one step along Undecided, Kept, Rejected, Undecided. */
  async function cycle(passId: number, participantId: number, photoId: number) {
    const current = byPass.value[passId]?.[participantId]?.[photoId];
    const next: Verdict | null = current === undefined ? "kept" : current === "kept" ? "rejected" : null;
    await decide(passId, participantId, photoId, next);
  }

  /** Drops every verdict on the given Photos in a Pass, e.g. after they left the Pass. */
  function forgetPhotos(passId: number, photoIds: number[]) {
    for (const verdicts of Object.values(byPass.value[passId] ?? {})) {
      for (const photoId of photoIds) delete verdicts[photoId];
    }
  }

  /** How many Photos a Participant has decided on. Only meant for showing that Participant's own progress. */
  function decidedCount(passId: number, participantId: number): number {
    return Object.keys(byPass.value[passId]?.[participantId] ?? {}).length;
  }

  return { load, decide, cycle, forgetPhotos, verdictsIn, stateIn, decidedCount };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useDecisionsStore, import.meta.hot));
