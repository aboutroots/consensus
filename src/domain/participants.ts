import type { Participant } from "@/api/passes";

/** Colour classes for Persons, in the order they joined the Pass; reused when a Pass has more. */
const PERSON_COLORS = [
  "bg-participant-1",
  "bg-participant-2",
  "bg-participant-3",
  "bg-participant-4",
  "bg-participant-5",
  "bg-participant-6",
];

/** The colour class marking a Participant among `participants` of the same Pass. */
export function participantColor(participant: Participant, participants: Participant[]): string {
  if (participant.isTogether) return "bg-participant-together";
  const index = participants.filter((p) => !p.isTogether).findIndex((p) => p.id === participant.id);
  return PERSON_COLORS[Math.max(0, index) % PERSON_COLORS.length];
}
