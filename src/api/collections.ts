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

/** What a folder would become as a Collection. */
export interface FolderSummary {
  folder: string;
  name: string;
  /** RAW files directly inside the folder. */
  rawCount: number;
}

/** File extensions (lowercase) the app treats as RAW Photos. */
export function rawExtensions(): Promise<string[]> {
  return invoke("raw_extensions");
}

/** Describes the folder `path` is in, or `path` itself when it is a folder. */
export function inspectFolder(path: string): Promise<FolderSummary> {
  return invoke("inspect_folder", { path });
}

/** Creates a Collection from the RAW files at the top level of `folder`, named after it. */
export function createCollectionFromFolder(folder: string): Promise<Collection> {
  return invoke("create_collection_from_folder", { folder });
}

export function renameCollection(collectionId: number, name: string): Promise<void> {
  return invoke("rename_collection", { collectionId, name });
}

/** Deletes a Collection with its Passes and Decisions; RAW files on disk are untouched. */
export function deleteCollection(collectionId: number): Promise<void> {
  return invoke("delete_collection", { collectionId });
}

/** The Original Negatives of a Collection, in Collection order. */
export function collectionPhotos(collectionId: number): Promise<Photo[]> {
  return invoke("collection_photos", { collectionId });
}
