import { invoke } from "@tauri-apps/api/core";

export interface Collection {
  id: number;
  name: string;
  /** Size of the Collection's Original Negatives. */
  photoCount: number;
}

export interface Photo {
  id: number;
  path: string;
  filename: string;
}

export function listCollections(): Promise<Collection[]> {
  return invoke("list_collections");
}

/** Creates a Collection from the RAW files at the top level of `folder`, named after it. */
export function createCollectionFromFolder(folder: string): Promise<Collection> {
  return invoke("create_collection_from_folder", { folder });
}

/** The Original Negatives of a Collection, in Collection order. */
export function collectionPhotos(collectionId: number): Promise<Photo[]> {
  return invoke("collection_photos", { collectionId });
}
