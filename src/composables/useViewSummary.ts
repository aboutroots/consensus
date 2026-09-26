import { computed, type Ref } from "vue";
import { useDecisionStats } from "@/composables/useDecisionStats";
import { filterCards, type PhotoCardData } from "@/composables/usePhotoCards";
import { activeParticipantIds, matchesResultsFilter, type ResultsFilter } from "@/domain/results";
import type { GalleryView } from "@/router/views";
import { useLibraryStore } from "@/stores/library";
import { useUiStore, type PhotoFilter } from "@/stores/ui";

interface Tab {
  label: string;
  count: number;
  countClass?: string;
  /** Heading the option is listed under when filters are shown as a dropdown. */
  group?: string;
}

/**
 * Everything the control strip shows for a view (summary chips, progress, filter tabs), and the
 * view's active filter as a function over cards.
 *
 * Participant and Original Negatives views filter by the viewer's own Decision state; Results
 * filters by how Participants' verdicts relate (everyone kept, disagreements, ...).
 */
export function useViewSummary(view: Ref<GalleryView>, cards: Ref<PhotoCardData[]>) {
  const ui = useUiStore();
  const library = useLibraryStore();
  const own = useDecisionStats(cards);

  const activeIds = computed(() => activeParticipantIds(cards.value.map((card) => card.verdicts)));
  const countWhere = (filter: ResultsFilter) =>
    cards.value.filter((card) => matchesResultsFilter(filter, card.verdicts, activeIds.value)).length;

  const resultsTabs = computed(() => {
    const participants = view.value.kind === "results" ? (library.passById(view.value.passId)?.participants ?? []) : [];
    const filters: { label: string; filter: ResultsFilter; countClass?: string; group?: string }[] = [
      { label: "All", filter: { kind: "all" }, group: "Everyone" },
      { label: "Everyone kept", filter: { kind: "everyone-kept" }, countClass: "text-primary-container font-medium", group: "Everyone" },
      { label: "Kept by anyone", filter: { kind: "anyone-kept" }, countClass: "text-primary-container", group: "Everyone" },
      { label: "Not rejected by anyone", filter: { kind: "not-rejected-by-anyone" }, countClass: "text-primary-container", group: "Everyone" },
      { label: "Disagreements", filter: { kind: "disagreements" }, countClass: "text-secondary", group: "Everyone" },
      ...participants.map((p) => ({
        label: `Only ${p.name}`,
        filter: { kind: "only", participantId: p.id } as ResultsFilter,
        group: "Kept only by",
      })),
      ...participants.map((p) => ({
        label: `Not rejected by ${p.name}`,
        filter: { kind: "not-rejected-by", participantId: p.id } as ResultsFilter,
        group: "Not rejected by",
      })),
    ];
    return filters.map((entry) => ({ ...entry, count: countWhere(entry.filter) }));
  });

  const isResults = computed(() => view.value.kind === "results");

  const tabs = computed<Tab[]>(() => (isResults.value ? resultsTabs.value : own.tabs.value));

  const activeLabel = computed(() => {
    if (!isResults.value) return ui.filter.charAt(0).toUpperCase() + ui.filter.slice(1);
    const active = JSON.stringify(ui.resultsFilter);
    return resultsTabs.value.find((tab) => JSON.stringify(tab.filter) === active)?.label ?? "All";
  });

  function select(label: string) {
    if (!isResults.value) {
      ui.filter = label.toLowerCase() as PhotoFilter;
      return;
    }
    const tab = resultsTabs.value.find((candidate) => candidate.label === label);
    if (tab) ui.resultsFilter = tab.filter;
  }

  /** The cards the active filter lets through, always keeping the card with `keepId`. */
  function apply(list: PhotoCardData[], keepId?: number): PhotoCardData[] {
    if (!isResults.value) return filterCards(list, ui.filter, keepId);
    return list.filter(
      (card) => card.id === keepId || matchesResultsFilter(ui.resultsFilter, card.verdicts, activeIds.value),
    );
  }

  const reviewed = computed(() =>
    isResults.value
      ? cards.value.filter((card) => Object.keys(card.verdicts).length > 0).length
      : own.reviewed.value,
  );

  const chips = computed(() => {
    if (!isResults.value) return own.chips.value;
    const everyone = countWhere({ kind: "everyone-kept" });
    const anyone = countWhere({ kind: "anyone-kept" });
    const disagreements = countWhere({ kind: "disagreements" });
    return [
      { label: "everyone kept", count: everyone, textClass: "text-primary", dotClass: "bg-primary-container" },
      { label: "kept by anyone", count: anyone, textClass: "text-primary-container", dotClass: "bg-primary-container/50" },
      { label: "disagreements", count: disagreements, textClass: "text-secondary", dotClass: "bg-secondary/70" },
    ];
  });

  const segments = computed(() => {
    if (!isResults.value) return own.segments.value;
    const total = cards.value.length || 1;
    const everyone = countWhere({ kind: "everyone-kept" });
    const anyone = countWhere({ kind: "anyone-kept" });
    return [
      { percent: (everyone / total) * 100, colorClass: "bg-primary-container" },
      { percent: ((anyone - everyone) / total) * 100, colorClass: "bg-primary-container/40" },
      { percent: ((total - anyone) / total) * 100, colorClass: "bg-track" },
    ];
  });

  /** Results has too many filters for tabs, so they are offered as a dropdown. */
  const filterStyle = computed<"tabs" | "dropdown">(() => (isResults.value ? "dropdown" : "tabs"));

  return { tabs, activeLabel, select, apply, reviewed, total: own.total, chips, segments, filterStyle };
}
