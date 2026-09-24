import { acceptHMRUpdate, defineStore } from "pinia";
import { ref } from "vue";
import * as api from "@/api/decisions";
import type { Verdict } from "@/api/decisions";
import type { DecisionState } from "@/domain/decision";
import type { GalleryView } from "@/router/views";

/** Verdicts keyed by Participant, then Photo. */
type VerdictsByParticipant = Record<number, Record<number, Verdict>>;

/**
 * Decisions of every loaded Pass, mirrored from the database.
 *
 * Holds everyone's Decisions, but `stateIn` is the only way views read them, and it decides what
 * each view may see: a Participant's view sees only that Participant's own Decisions.
 */
export const useDecisionsStore = defineStore("decisions", () => {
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

  /** The Decision state of a Photo as the given view is allowed to show it. */
  function stateIn(view: GalleryView, photoId: number): DecisionState {
    if (view.kind !== "participant") return "undecided";
    return byPass.value[view.passId]?.[view.participantId]?.[photoId] ?? "undecided";
  }

  /** How many Photos a Participant has decided on. Only meant for showing that Participant's own progress. */
  function decidedCount(passId: number, participantId: number): number {
    return Object.keys(byPass.value[passId]?.[participantId] ?? {}).length;
  }

  return { load, decide, stateIn, decidedCount };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useDecisionsStore, import.meta.hot));
