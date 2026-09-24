import { ref, type Ref } from "vue";

/**
 * A Selection of Photos in a gallery, following desktop conventions: click selects one,
 * Ctrl/Cmd+click toggles one, Shift+click selects the range from the last clicked Photo.
 * `order` is the gallery's visible order, used for ranges and select-all.
 */
export function useSelection(order: Ref<number[]>) {
  const selected = ref(new Set<number>());
  let anchor: number | null = null;

  function click(photoId: number, event: MouseEvent) {
    if (event.shiftKey && anchor !== null) {
      const from = order.value.indexOf(anchor);
      const to = order.value.indexOf(photoId);
      if (from !== -1 && to !== -1) {
        const [start, end] = from < to ? [from, to] : [to, from];
        selected.value = new Set(order.value.slice(start, end + 1));
        return;
      }
    }
    if (event.ctrlKey || event.metaKey) {
      const next = new Set(selected.value);
      if (next.has(photoId)) next.delete(photoId);
      else next.add(photoId);
      selected.value = next;
    } else {
      selected.value = new Set([photoId]);
    }
    anchor = photoId;
  }

  /** Makes sure a right-clicked Photo is part of what a context menu acts on. */
  function includeForMenu(photoId: number) {
    if (!selected.value.has(photoId)) {
      selected.value = new Set([photoId]);
      anchor = photoId;
    }
  }

  function selectAll() {
    selected.value = new Set(order.value);
  }

  function clear() {
    selected.value = new Set();
    anchor = null;
  }

  /** Selected Photo ids in gallery order. */
  function ids(): number[] {
    return order.value.filter((id) => selected.value.has(id));
  }

  return { selected, click, includeForMenu, selectAll, clear, ids };
}
