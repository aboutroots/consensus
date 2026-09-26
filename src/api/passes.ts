import { invoke } from "@tauri-apps/api/core";
import type { Photo } from "@/api/collections";

export interface Participant {
  id: number;
  passId: number;
  name: string;
  isTogether: boolean;
}

export interface Pass {
  id: number;
  collectionId: number;
  name: string;
  photoCount: number;
  /** Persons in the order they were added, followed by Together. */
  participants: Participant[];
}

export function listPasses(): Promise<Pass[]> {
  return invoke("list_passes");
}

/**
 * Creates a Pass over `photoIds` in order, or over all Original Negatives when omitted. A missing
 * or blank name becomes "Pass N"; `personsFrom` names a Pass of the same Collection whose Persons
 * join the new one.
 */
export function createPass(
  collectionId: number,
  options: { photoIds?: number[]; name?: string; personsFrom?: number } = {},
): Promise<Pass> {
  return invoke("create_pass", {
    collectionId,
    photoIds: options.photoIds ?? null,
    name: options.name ?? null,
    personsFrom: options.personsFrom ?? null,
  });
}

/** Appends Photos to a Pass, skipping ones it already has; returns the updated Pass. */
export function addPhotosToPass(passId: number, photoIds: number[]): Promise<Pass> {
  return invoke("add_photos_to_pass", { passId, photoIds });
}

/** Removes Photos from a Pass with their Decisions in it; returns the updated Pass. */
export function removePhotosFromPass(passId: number, photoIds: number[]): Promise<Pass> {
  return invoke("remove_photos_from_pass", { passId, photoIds });
}

export function renamePass(passId: number, name: string): Promise<void> {
  return invoke("rename_pass", { passId, name });
}

/** Deletes a Pass with its Participants and Decisions. */
export function deletePass(passId: number): Promise<void> {
  return invoke("delete_pass", { passId });
}

/** The input Photos of a Pass, in Pass order. */
export function passPhotos(passId: number): Promise<Photo[]> {
  return invoke("pass_photos", { passId });
}

export function addPerson(passId: number, name: string): Promise<Participant> {
  return invoke("add_person", { passId, name });
}

/** Removes a Person and their Decisions in that Pass. */
export function removePerson(participantId: number): Promise<void> {
  return invoke("remove_person", { participantId });
}
