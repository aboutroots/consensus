import { createMemoryHistory, createRouter, type RouteLocationNormalizedLoaded } from "vue-router";
import { viewFromRoute } from "@/router/views";

const Gallery = () => import("@/pages/Gallery.vue");
const Preview = () => import("@/pages/Preview.vue");

const galleryProps = (route: RouteLocationNormalizedLoaded) => ({ view: viewFromRoute(route) });
const previewProps = (route: RouteLocationNormalizedLoaded) => ({
  view: viewFromRoute(route),
  photoId: Number(route.params.photoId),
});

const routes = [
  { path: "/", name: "start", component: () => import("@/pages/Start.vue") },
  { path: "/collections/:collectionId", name: "negatives", component: Gallery, props: galleryProps },
  { path: "/collections/:collectionId/photos/:photoId", name: "negatives-preview", component: Preview, props: previewProps },
  { path: "/passes/:passId/participants/:participantId", name: "participant", component: Gallery, props: galleryProps },
  {
    path: "/passes/:passId/participants/:participantId/photos/:photoId",
    name: "participant-preview",
    component: Preview,
    props: previewProps,
  },
  { path: "/passes/:passId/results", name: "results", component: Gallery, props: galleryProps },
  { path: "/passes/:passId/results/photos/:photoId", name: "results-preview", component: Preview, props: previewProps },
];

const router = createRouter({
  history: createMemoryHistory(),
  routes,
});

export default router;
