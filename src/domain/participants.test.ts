import { describe, expect, it } from "vitest";
import type { Participant } from "@/api/passes";
import { participantInitials } from "@/domain/participants";

const pass = (...names: string[]): Participant[] =>
  names.map((name, index) => ({ id: index + 1, passId: 1, name, isTogether: false }));

/** Labels in the order the names were given. */
function labels(...names: string[]) {
  const participants = pass(...names);
  const initials = participantInitials(participants);
  return participants.map((participant) => initials.get(participant.id));
}

describe("participantInitials", () => {
  it("uses one capital letter when first letters differ", () => {
    expect(labels("micha", "Edytka", "Together")).toEqual(["M", "E", "T"]);
  });

  it("lengthens only the labels that would clash", () => {
    expect(labels("Leon", "Lidia", "Edytka")).toEqual(["Le", "Li", "E"]);
  });

  it("numbers names that still clash after three letters", () => {
    expect(labels("Micha", "Michał", "Leon")).toEqual(["M1", "M2", "L"]);
  });

  it("always gives distinct labels", () => {
    const result = labels("Anna", "Anka", "Ann", "Bob");
    expect(new Set(result).size).toBe(result.length);
  });
});
