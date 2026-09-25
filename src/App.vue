<script setup lang="ts">
import AppSidebar from "@/components/AppSidebar.vue";
import AppTopbar from "@/components/AppTopbar.vue";
import BottomStatusBar from "@/components/BottomStatusBar.vue";
import ConflictDialog from "@/components/ConflictDialog.vue";
import { computed, onMounted, watch } from "vue";
import { useRoute } from "vue-router";
import { sameView, viewFromRoute } from "@/router/views";
import { useLibraryStore } from "@/stores/library";
import { useUiStore } from "@/stores/ui";

const library = useLibraryStore();
const route = useRoute();

onMounted(() => library.load());

const ui = useUiStore();

/**
 * Filters belong to the view they were set in; moving between gallery and viewer keeps them, and so
 * does the first navigation after start, which restores the previous session's view.
 */
watch(
  () => viewFromRoute(route),
  (view, previous) => {
    if (!previous || sameView(view, previous)) return;
    ui.filter = "all";
    ui.resultsFilter = { kind: "all" };
  },
);

watch(
  () => route.fullPath,
  () => {
    if (viewFromRoute(route)) ui.lastRoute = route.fullPath;
  },
);

const breadcrumbs = computed(() => {
  const view = viewFromRoute(route);
  if (!view) return [];
  const collection = library.collectionOf(view)?.name ?? "";
  if (view.kind === "negatives") return [collection, "Original Negatives"];
  const pass = library.passById(view.passId)?.name ?? "";
  if (view.kind === "results") return [collection, pass, "Results"];
  return [collection, pass, library.participantById(view.passId, view.participantId)?.name ?? ""];
});
</script>

<template>
  <AppTopbar :breadcrumbs="breadcrumbs" />
  <AppSidebar v-if="!ui.sidebarCollapsed" />
  <div :class="ui.sidebarCollapsed ? '' : 'pl-72'">
    <main class="w-full pt-9 min-h-screen bg-main">
      <router-view />
    </main>
  </div>
  <BottomStatusBar />
  <ConflictDialog />
</template>
