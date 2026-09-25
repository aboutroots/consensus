<script setup lang="ts">
import { onBeforeUnmount, onMounted } from "vue";

defineProps<{
  /** Viewport position of the menu's top-left corner. */
  x: number;
  y: number;
}>();

const emit = defineEmits<{ close: [] }>();

function onKeydown(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.stopPropagation();
    emit("close");
  }
}

onMounted(() => window.addEventListener("keydown", onKeydown, true));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown, true));
</script>

<template>
  <div class="fixed inset-0 z-[60]" @mousedown.self="emit('close')" @contextmenu.prevent.self="emit('close')">
    <div
      class="fixed min-w-52 py-1 bg-viewer-pill border border-outline-variant rounded-lg shadow-2xl text-[16px] text-on-surface"
      :style="{ left: `${x}px`, top: `${y}px` }"
    >
      <slot />
    </div>
  </div>
</template>
