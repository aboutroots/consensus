<script setup lang="ts">
import AppSidebar from "@/components/AppSidebar.vue";
import AppTopbar from "@/components/AppTopbar.vue";
import BottomStatusBar from "@/components/BottomStatusBar.vue";
import { computed, onMounted } from "vue";
import { useRoute } from "vue-router";
import { useLibraryStore } from "@/stores/library";

const library = useLibraryStore();
const route = useRoute();

onMounted(() => library.loadCollections());

const breadcrumbs = computed(() => {
  const collection = library.collectionById(Number(route.params.collectionId));
  if (!collection) return [];
  return route.name === "negatives" || route.name === "negatives-preview"
    ? [collection.name, "Original Negatives"]
    : [collection.name];
});
</script>

<template>
  <AppTopbar :breadcrumbs="breadcrumbs" />
  <AppSidebar />
  <div class="pl-72">
    <main class="w-full pt-9 min-h-screen bg-main">
      <router-view />
    </main>
  </div>
  <BottomStatusBar />
</template>
