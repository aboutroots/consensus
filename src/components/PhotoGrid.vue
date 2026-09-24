<script setup lang="ts">
import type { DecisionState } from "@/domain/decision";
import { computed } from "vue";
import PhotoCard from "@/components/PhotoCard.vue";

const props = defineProps<{
  zoom: "sm" | "md" | "lg";
  photos: {
    id: number;
    src?: string;
    alt: string;
    filename: string;
    index: string;
    status: DecisionState;
  }[];
}>();

defineEmits<{ open: [photoId: number] }>();

const gridClasses: Record<typeof props.zoom, string> = {
  sm: "grid-cols-3 md:grid-cols-6 lg:grid-cols-8 xl:grid-cols-10 2xl:grid-cols-12 gap-2",
  md: "grid-cols-2 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 2xl:grid-cols-8 gap-2.5",
  lg: "grid-cols-1 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-3",
};

const gridClass = computed(() => gridClasses[props.zoom]);
</script>

<template>
  <div class="grid" :class="gridClass">
    <PhotoCard
      v-for="photo in photos"
      :key="photo.id"
      :src="photo.src"
      :alt="photo.alt"
      :filename="photo.filename"
      :index="photo.index"
      :status="photo.status"
      :data-photo-id="photo.id"
      tabindex="0"
      class="focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary-container"
      @dblclick="$emit('open', photo.id)"
      @keydown.enter="$emit('open', photo.id)"
    />
  </div>
</template>
