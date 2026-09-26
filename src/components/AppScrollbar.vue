<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from "vue";

/**
 * An always-visible vertical scrollbar for `target`, drawn in the page so it looks and behaves the
 * same in every webview (some, like WebKitGTK with overlay scrolling, hide the native one). Drag
 * the thumb to scroll, or click the track to move by a page. Hidden when nothing can scroll.
 */
const props = defineProps<{ target: HTMLElement | undefined }>();

/** Shortest the thumb may get, so it stays easy to grab in very long galleries. */
const MIN_THUMB = 32;

const track = ref<HTMLElement>();
const scrollTop = ref(0);
const scrollHeight = ref(0);
const clientHeight = ref(0);
const dragging = ref(false);

function measure() {
  const element = props.target;
  if (!element) return;
  scrollTop.value = element.scrollTop;
  scrollHeight.value = element.scrollHeight;
  clientHeight.value = element.clientHeight;
}

const scrollable = computed(() => scrollHeight.value > clientHeight.value + 1);
const thumbHeight = computed(() =>
  Math.max(MIN_THUMB, (clientHeight.value / Math.max(1, scrollHeight.value)) * clientHeight.value),
);
const thumbTop = computed(() => {
  const range = scrollHeight.value - clientHeight.value;
  return range > 0 ? (scrollTop.value / range) * (clientHeight.value - thumbHeight.value) : 0;
});

function startDrag(event: MouseEvent) {
  const element = props.target;
  if (!element) return;
  event.preventDefault();
  dragging.value = true;
  const startY = event.clientY;
  const startScroll = element.scrollTop;
  const pixelsPerTrackPixel =
    (scrollHeight.value - clientHeight.value) / Math.max(1, clientHeight.value - thumbHeight.value);
  const move = (moveEvent: MouseEvent) => {
    element.scrollTop = startScroll + (moveEvent.clientY - startY) * pixelsPerTrackPixel;
  };
  const stop = () => {
    dragging.value = false;
    window.removeEventListener("mousemove", move);
    window.removeEventListener("mouseup", stop);
  };
  window.addEventListener("mousemove", move);
  window.addEventListener("mouseup", stop);
}

/** A click on the empty track moves one page towards the click. */
function pageTowards(event: MouseEvent) {
  const element = props.target;
  if (!element || event.target !== track.value) return;
  const clickY = event.clientY - track.value!.getBoundingClientRect().top;
  const direction = clickY < thumbTop.value ? -1 : 1;
  element.scrollBy({ top: direction * element.clientHeight * 0.9 });
}

// Content height changes whenever the route, filter or grid size changes, so sizes are
// re-measured on scroll, on resize of the container or its current child, and on child swaps.
const resizeObserver = new ResizeObserver(measure);
const childObserver = new MutationObserver(() => observeChildren());

function observeChildren() {
  resizeObserver.disconnect();
  const element = props.target;
  if (!element) return;
  resizeObserver.observe(element);
  for (const child of Array.from(element.children)) resizeObserver.observe(child);
  measure();
}

watch(
  () => props.target,
  (element, previous) => {
    previous?.removeEventListener("scroll", measure);
    childObserver.disconnect();
    if (!element) return;
    element.addEventListener("scroll", measure, { passive: true });
    childObserver.observe(element, { childList: true });
    observeChildren();
  },
  { immediate: true },
);

onBeforeUnmount(() => {
  props.target?.removeEventListener("scroll", measure);
  resizeObserver.disconnect();
  childObserver.disconnect();
});
</script>

<template>
  <div
    v-show="scrollable"
    ref="track"
    class="group w-3 py-0.5 flex justify-center"
    @mousedown="pageTowards"
  >
    <div
      class="w-1.5 group-hover:w-2 rounded-full transition-[width,background-color] duration-100"
      :class="dragging ? 'bg-outline w-2' : 'bg-surface-container-highest hover:bg-outline'"
      :style="{ height: `${thumbHeight}px`, transform: `translateY(${thumbTop}px)` }"
      @mousedown.stop="startDrag"
    />
  </div>
</template>
