import { computed, type Ref } from "vue";
import type { DecisionState } from "@/domain/decision";

/** Counts, progress segments and filter tabs describing the Decision states of `items`. */
export function useDecisionStats(items: Ref<{ status: DecisionState }[]>) {
  const counts = computed(() => {
    const byState: Record<DecisionState, number> = { kept: 0, rejected: 0, undecided: 0 };
    for (const item of items.value) byState[item.status]++;
    return byState;
  });

  const total = computed(() => items.value.length);
  const reviewed = computed(() => counts.value.kept + counts.value.rejected);

  const chips = computed(() => [
    { label: "kept", count: counts.value.kept, textClass: "text-primary", dotClass: "bg-primary-container" },
    { label: "rejected", count: counts.value.rejected, textClass: "text-secondary", dotClass: "bg-secondary/70" },
    { label: "undecided", count: counts.value.undecided, textClass: "text-on-surface-variant", dotClass: "bg-outline" },
  ]);

  const segments = computed(() => {
    const percent = (n: number) => (total.value ? (n / total.value) * 100 : 0);
    return [
      { percent: percent(counts.value.kept), colorClass: "bg-primary-container" },
      { percent: percent(counts.value.rejected), colorClass: "bg-secondary/70" },
      { percent: percent(counts.value.undecided), colorClass: "bg-track" },
    ];
  });

  const tabs = computed(() => [
    { label: "All", count: total.value },
    { label: "Kept", count: counts.value.kept, countClass: "text-primary-container font-medium ml-1" },
    { label: "Rejected", count: counts.value.rejected, countClass: "text-secondary ml-1" },
    { label: "Undecided", count: counts.value.undecided, countClass: "text-outline font-light ml-1" },
  ]);

  return { counts, total, reviewed, chips, segments, tabs };
}
