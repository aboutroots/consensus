import { describe, expect, it } from "vitest";
import { activeParticipantIds, matchesResultsFilter, type ResultsFilter, type Verdicts } from "@/domain/results";

const MICHA = 1;
const EDYTKA = 2;
const TOGETHER = 3;

/** 200 Photos: Micha keeps 0–99, Edytka keeps 70–169, both reject the rest they looked at. */
function scenario(): Verdicts[] {
  return Array.from({ length: 200 }, (_, photo) => ({
    [MICHA]: photo < 100 ? "kept" : "rejected",
    [EDYTKA]: photo >= 70 && photo < 170 ? "kept" : "rejected",
  }));
}

function count(filter: ResultsFilter, photos: Verdicts[]) {
  const active = activeParticipantIds(photos);
  return photos.filter((verdicts) => matchesResultsFilter(filter, verdicts, active)).length;
}

describe("matchesResultsFilter", () => {
  it("counts the union and the overlap of two Persons' picks", () => {
    const photos = scenario();
    expect(count({ kind: "anyone-kept" }, photos)).toBe(170);
    expect(count({ kind: "everyone-kept" }, photos)).toBe(30);
  });

  it("finds Photos kept by exactly one Participant", () => {
    const photos = scenario();
    expect(count({ kind: "only", participantId: MICHA }, photos)).toBe(70);
    expect(count({ kind: "only", participantId: EDYTKA }, photos)).toBe(70);
  });

  it("treats kept-vs-rejected as a disagreement but not kept-vs-undecided", () => {
    expect(matchesResultsFilter({ kind: "disagreements" }, { [MICHA]: "kept", [EDYTKA]: "rejected" }, [MICHA, EDYTKA])).toBe(true);
    expect(matchesResultsFilter({ kind: "disagreements" }, { [MICHA]: "kept" }, [MICHA, EDYTKA])).toBe(false);
  });

  it("keeps a Participant's kept and undecided Photos for 'not rejected by'", () => {
    const active = [MICHA, EDYTKA];
    const notRejectedByMicha = { kind: "not-rejected-by", participantId: MICHA } as const;
    expect(matchesResultsFilter(notRejectedByMicha, { [MICHA]: "kept" }, active)).toBe(true);
    expect(matchesResultsFilter(notRejectedByMicha, { [EDYTKA]: "rejected" }, active)).toBe(true);
    expect(matchesResultsFilter(notRejectedByMicha, { [MICHA]: "rejected" }, active)).toBe(false);
  });

  it("counts Photos nobody rejected", () => {
    // Micha rejects 100–199, Edytka rejects 0–69 and 170–199: only 70–99 survive both.
    expect(count({ kind: "not-rejected-by-anyone" }, scenario())).toBe(30);
  });

  it("ignores a Participant who has not decided anything", () => {
    const photos = scenario();
    expect(activeParticipantIds(photos)).not.toContain(TOGETHER);
    expect(count({ kind: "everyone-kept" }, photos)).toBe(30);
  });
});
