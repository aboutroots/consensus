<script setup lang="ts">
import type { PhotoCardData } from "@/composables/usePhotoCards";
import PhotoCard from "@/components/PhotoCard.vue";

defineProps<{
  photos: PhotoCardData[];
  currentId: number;
}>();

defineEmits<{ open: [photoId: number] }>();
</script>

<template>
  <div
    class="w-full max-w-4xl"
  >
    <div class="grid grid-cols-9 gap-1.5">
      <PhotoCard
        v-for="photo in photos"
        :key="photo.id"
        :src="photo.src"
        :alt="photo.alt"
        :filename="photo.filename"
        :index="photo.index"
        :status="photo.status"
      :markers="photo.markers"
        :current="photo.id === currentId"
        @click="$emit('open', photo.id)"
      />
    </div>
  </div>
</template>
