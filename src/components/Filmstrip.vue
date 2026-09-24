<script setup lang="ts">
import type { DecisionState } from "@/domain/decision";
import PhotoCard from "@/components/PhotoCard.vue";

defineProps<{
  photos: {
    src: string;
    alt: string;
    filename: string;
    index: string;
    status: DecisionState;
  }[];
}>();
</script>

<template>
  <div
    class="pointer-events-auto w-full max-w-4xl bg-strip/85 backdrop-blur-md p-1.5 rounded-xl border border-outline-delicate/80 shadow-xl"
  >
    <div class="grid grid-cols-9 gap-1.5">
      <PhotoCard
        v-for="photo in photos"
        :key="photo.filename"
        :src="photo.src"
        :alt="photo.alt"
        :filename="photo.filename"
        :index="photo.index"
        :status="photo.status"
      />
    </div>
  </div>
</template>
