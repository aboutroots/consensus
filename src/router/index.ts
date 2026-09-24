import { createMemoryHistory, createRouter } from "vue-router";

const routes = [
  {
    path: "/",
    name: "start",
    component: () => import("@/pages/Start.vue"),
  },
  {
    path: "/collections/:collectionId",
    name: "negatives",
    component: () => import("@/pages/Gallery.vue"),
    props: (route: { params: { collectionId: string } }) => ({
      collectionId: Number(route.params.collectionId),
    }),
  },
  {
    path: "/collections/:collectionId/photos/:photoId",
    name: "negatives-preview",
    component: () => import("@/pages/Preview.vue"),
    props: (route: { params: { collectionId: string; photoId: string } }) => ({
      collectionId: Number(route.params.collectionId),
      photoId: Number(route.params.photoId),
    }),
  },
];

const router = createRouter({
  history: createMemoryHistory(),
  routes,
});

export default router;
