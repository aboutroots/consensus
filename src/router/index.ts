import { createMemoryHistory, createRouter } from "vue-router";

const routes = [
  {
    path: "/",
    redirect: "/gallery",
    children: [
      {
        path: "gallery",
        name: "gallery",
        component: () => import("@/pages/Gallery.vue"),
      },
      {
        path: "preview",
        name: "preview",
        component: () => import("@/pages/Preview.vue"),
      },
      {
        path: "home",
        name: "home",
        component: () => import("@/pages/home.vue"),
      },
      {
        path: "settings",
        name: "settings",
        component: () => import("@/pages/settings.vue"),
      },
    ],
  },
];

const router = createRouter({
  history: createMemoryHistory(),
  routes,
});

export default router;
