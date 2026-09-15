<script setup lang="ts">
import FilmstripThumbnail from "@/components/FilmstripThumbnail.vue";

defineProps<{
  thumbnails: {
    src: string;
    alt: string;
    number: number;
    state: "keep" | "maybe" | "reject" | "pending";
  }[];
  activeNumber: number;
}>();

defineEmits<{
  select: [number: number];
}>();
</script>

<template>
  <div
    class="pointer-events-auto w-full max-w-4xl bg-strip/85 backdrop-blur-md p-1.5 rounded-xl border border-outline-delicate/80 shadow-xl"
  >
    <div class="grid grid-cols-9 gap-1.5 items-center h-16">
      <FilmstripThumbnail
        v-for="thumb in thumbnails"
        :key="thumb.number"
        :src="thumb.src"
        :alt="thumb.alt"
        :number="thumb.number"
        :state="thumb.state"
        :active="thumb.number === activeNumber"
        @select="$emit('select', thumb.number)"
      />
    </div>
  </div>
</template>
