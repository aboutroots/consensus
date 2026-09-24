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
    path: "/preview",
    name: "preview",
    component: () => import("@/pages/Preview.vue"),
  },
];

const router = createRouter({
  history: createMemoryHistory(),
  routes,
});

export default router;
