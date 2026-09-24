import { invoke } from "@tauri-apps/api/core";

export type Verdict = "kept" | "rejected";

export interface Decision {
  participantId: number;
  photoId: number;
  verdict: Verdict;
}

/** Every Decision made in a Pass, by any Participant. */
export function passDecisions(passId: number): Promise<Decision[]> {
  return invoke("pass_decisions", { passId });
}

/** Records a Participant's verdict on a Photo; `null` clears it back to Undecided. */
export function setDecision(participantId: number, photoId: number, verdict: Verdict | null): Promise<void> {
  return invoke("set_decision", { participantId, photoId, verdict });
}
