import type { RouteLocationNormalizedLoaded, RouteLocationRaw } from "vue-router";

/** Which Photos a gallery shows and from whose point of view. */
export type GalleryView =
  | { kind: "negatives"; collectionId: number }
  | { kind: "participant"; passId: number; participantId: number }
  | { kind: "results"; passId: number };

/** Reads the gallery view encoded in a route's params, or null for routes outside any view. */
export function viewFromRoute(route: Pick<RouteLocationNormalizedLoaded, "name" | "params">): GalleryView | null {
  const param = (key: string) => Number(route.params[key]);
  switch (route.name) {
    case "negatives":
    case "negatives-preview":
      return { kind: "negatives", collectionId: param("collectionId") };
    case "participant":
    case "participant-preview":
      return { kind: "participant", passId: param("passId"), participantId: param("participantId") };
    case "results":
    case "results-preview":
      return { kind: "results", passId: param("passId") };
    default:
      return null;
  }
}

function viewParams(view: GalleryView): Record<string, number> {
  switch (view.kind) {
    case "negatives":
      return { collectionId: view.collectionId };
    case "participant":
      return { passId: view.passId, participantId: view.participantId };
    case "results":
      return { passId: view.passId };
  }
}

export function galleryLocation(view: GalleryView): RouteLocationRaw {
  return { name: view.kind, params: viewParams(view) };
}

export function previewLocation(view: GalleryView, photoId: number): RouteLocationRaw {
  return { name: `${view.kind}-preview`, params: { ...viewParams(view), photoId } };
}

export function isPreviewRoute(route: Pick<RouteLocationNormalizedLoaded, "name">): boolean {
  return String(route.name).endsWith("-preview");
}

export function sameView(a: GalleryView | null, b: GalleryView | null): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}
