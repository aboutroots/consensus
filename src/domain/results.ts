import type { Verdict } from "@/api/decisions";

/** Verdicts on one Photo, keyed by Participant id; Undecided Participants are absent. */
export type Verdicts = Record<number, Verdict>;

/** A way of narrowing Results down to the Photos worth looking at. */
export type ResultsFilter =
  | { kind: "all" }
  | { kind: "everyone-kept" }
  | { kind: "anyone-kept" }
  | { kind: "disagreements" }
  | { kind: "only"; participantId: number }
  | { kind: "not-rejected-by"; participantId: number }
  | { kind: "not-rejected-by-anyone" };

/**
 * Whether a Photo with `verdicts` passes `filter`.
 *
 * `activeIds` are the Participants who decided on at least one Photo of the Pass; Participants who
 * have not started are ignored, so an unused Together does not block "Everyone kept".
 * - everyone-kept: every active Participant kept it.
 * - anyone-kept: at least one Participant kept it.
 * - disagreements: someone kept it and someone rejected it.
 * - only: that Participant kept it and no other Participant did.
 * - not-rejected-by: that Participant kept it or has not decided on it.
 * - not-rejected-by-anyone: no active Participant rejected it.
 */
export function matchesResultsFilter(filter: ResultsFilter, verdicts: Verdicts, activeIds: number[]): boolean {
  const kept = activeIds.filter((id) => verdicts[id] === "kept");
  switch (filter.kind) {
    case "all":
      return true;
    case "everyone-kept":
      return activeIds.length > 0 && kept.length === activeIds.length;
    case "anyone-kept":
      return kept.length > 0;
    case "disagreements":
      return kept.length > 0 && activeIds.some((id) => verdicts[id] === "rejected");
    case "only":
      return kept.length === 1 && kept[0] === filter.participantId;
    case "not-rejected-by":
      return verdicts[filter.participantId] !== "rejected";
    case "not-rejected-by-anyone":
      return !activeIds.some((id) => verdicts[id] === "rejected");
  }
}

/** Participants who decided on at least one of the given Photos' verdicts. */
export function activeParticipantIds(allVerdicts: Verdicts[]): number[] {
  const ids = new Set<number>();
  for (const verdicts of allVerdicts) for (const id of Object.keys(verdicts)) ids.add(Number(id));
  return [...ids];
}
