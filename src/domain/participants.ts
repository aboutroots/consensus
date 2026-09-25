import type { Participant } from "@/api/passes";

/** Longest label taken from the start of a name before falling back to a number. */
const MAX_PREFIX = 3;

/**
 * Short, distinct labels for the Participants of one Pass: the shortest start of each name (up to
 * three letters) that no other Participant shares, e.g. "M", "E", or "Le"/"Li". Names that still
 * clash after three letters get their first letter and a number instead ("M1", "M2").
 */
export function participantInitials(participants: Participant[]): Map<number, string> {
  const names = participants.map((p) => p.name.trim());
  const prefix = (name: string, length: number) =>
    name.charAt(0).toUpperCase() + name.slice(1, length).toLowerCase();
  const labels = new Map<number, string>();
  const clashing: number[] = [];
  participants.forEach((participant, index) => {
    for (let length = 1; length <= MAX_PREFIX; length++) {
      const label = prefix(names[index], length);
      const shared = names.some((other, j) => j !== index && prefix(other, length) === label);
      if (!shared) {
        labels.set(participant.id, label);
        return;
      }
    }
    clashing.push(index);
  });
  const counters = new Map<string, number>();
  for (const index of clashing) {
    const letter = prefix(names[index], 1);
    const n = (counters.get(letter) ?? 0) + 1;
    counters.set(letter, n);
    labels.set(participants[index].id, `${letter}${n}`);
  }
  return labels;
}
