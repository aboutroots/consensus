import { convertFileSrc, invoke } from "@tauri-apps/api/core";

/** Displayable URLs of a Photo's cached JPEGs. */
export interface PhotoImageUrls {
  thumbnail: string;
  preview: string;
}

/** Camera settings of a Photo, pre-formatted for display; any may be missing. */
export interface PhotoMetadata {
  camera: string | null;
  lens: string | null;
  focalLength: string | null;
  aperture: string | null;
  shutter: string | null;
  iso: string | null;
  takenAt: string | null;
}

/** Ensures the thumbnail and preview JPEGs of a Photo exist and returns URLs the webview can load. */
export async function photoImages(photoId: number): Promise<PhotoImageUrls> {
  const paths = await invoke<{ thumbnail: string; preview: string }>("photo_images", { photoId });
  return { thumbnail: convertFileSrc(paths.thumbnail), preview: convertFileSrc(paths.preview) };
}

export function photoMetadata(photoId: number): Promise<PhotoMetadata> {
  return invoke("photo_metadata", { photoId });
}
