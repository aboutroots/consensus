import { acceptHMRUpdate, defineStore } from "pinia";
import { ref } from "vue";
import * as collectionsApi from "@/api/collections";
import * as passesApi from "@/api/passes";
import type { Collection, Photo } from "@/api/collections";
import type { Participant, Pass } from "@/api/passes";
import type { GalleryView } from "@/router/views";

/** Collections, their Passes and Participants, and the Photos of each, mirrored from the database. */
export const useLibraryStore = defineStore("library", () => {
  const collections = ref<Collection[]>([]);
  const passes = ref<Pass[]>([]);
  const photosByCollection = ref<Record<number, Photo[]>>({});
  const photosByPass = ref<Record<number, Photo[]>>({});
  const loaded = ref(false);

  async function load() {
    [collections.value, passes.value] = await Promise.all([
      collectionsApi.listCollections(),
      passesApi.listPasses(),
    ]);
    loaded.value = true;
  }

  async function createCollectionFromFolder(folder: string): Promise<Collection> {
    const collection = await collectionsApi.createCollectionFromFolder(folder);
    collections.value.push(collection);
    return collection;
  }

  /** Creates a Pass; see `passesApi.createPass` for the options. */
  async function createPass(collectionId: number, options?: Parameters<typeof passesApi.createPass>[1]): Promise<Pass> {
    const pass = await passesApi.createPass(collectionId, options);
    passes.value.push(pass);
    return pass;
  }

  async function renameCollection(collectionId: number, name: string) {
    await collectionsApi.renameCollection(collectionId, name);
    const collection = collectionById(collectionId);
    if (collection) collection.name = name.trim();
  }

  async function deleteCollection(collectionId: number) {
    await collectionsApi.deleteCollection(collectionId);
    collections.value = collections.value.filter((collection) => collection.id !== collectionId);
    passes.value = passes.value.filter((pass) => pass.collectionId !== collectionId);
  }

  /** Appends Photos to a Pass; its count and (if loaded) Photo list update at once. */
  async function addPhotosToPass(passId: number, photoIds: number[]) {
    const updated = await passesApi.addPhotosToPass(passId, photoIds);
    const pass = passById(passId);
    if (pass) pass.photoCount = updated.photoCount;
    if (photosByPass.value[passId]) photosByPass.value[passId] = await passesApi.passPhotos(passId);
  }

  /** Removes Photos from a Pass; its count and (if loaded) Photo list update at once. */
  async function removePhotosFromPass(passId: number, photoIds: number[]) {
    const updated = await passesApi.removePhotosFromPass(passId, photoIds);
    const pass = passById(passId);
    if (pass) pass.photoCount = updated.photoCount;
    const removed = new Set(photoIds);
    const loaded = photosByPass.value[passId];
    if (loaded) photosByPass.value[passId] = loaded.filter((photo) => !removed.has(photo.id));
  }

  async function renamePass(passId: number, name: string) {
    await passesApi.renamePass(passId, name);
    const pass = passById(passId);
    if (pass) pass.name = name.trim();
  }

  async function deletePass(passId: number) {
    await passesApi.deletePass(passId);
    passes.value = passes.value.filter((pass) => pass.id !== passId);
  }

  async function addPerson(passId: number, name: string): Promise<Participant> {
    const person = await passesApi.addPerson(passId, name);
    const pass = passById(passId);
    if (pass) pass.participants.splice(pass.participants.length - 1, 0, person);
    return person;
  }

  async function removePerson(participant: Participant) {
    await passesApi.removePerson(participant.id);
    const pass = passById(participant.passId);
    if (pass) pass.participants = pass.participants.filter((p) => p.id !== participant.id);
  }

  /** Loads the Photos a view shows once; later calls reuse the cached list. */
  async function loadPhotos(view: GalleryView) {
    if (view.kind === "negatives") {
      photosByCollection.value[view.collectionId] ??= await collectionsApi.collectionPhotos(view.collectionId);
    } else {
      photosByPass.value[view.passId] ??= await passesApi.passPhotos(view.passId);
    }
  }

  /** The Photos a view shows, in order, or an empty list until loaded. */
  function photosOf(view: GalleryView): Photo[] {
    return view.kind === "negatives"
      ? (photosByCollection.value[view.collectionId] ?? [])
      : (photosByPass.value[view.passId] ?? []);
  }

  /** Whether the Photo list of a view has been loaded (it may still be empty). */
  function photosLoaded(view: GalleryView): boolean {
    return view.kind === "negatives"
      ? view.collectionId in photosByCollection.value
      : view.passId in photosByPass.value;
  }

  function collectionById(id: number): Collection | undefined {
    return collections.value.find((collection) => collection.id === id);
  }

  function passById(id: number): Pass | undefined {
    return passes.value.find((pass) => pass.id === id);
  }

  function passesOf(collectionId: number): Pass[] {
    return passes.value.filter((pass) => pass.collectionId === collectionId);
  }

  function participantById(passId: number, participantId: number): Participant | undefined {
    return passById(passId)?.participants.find((participant) => participant.id === participantId);
  }

  /** The Collection a view belongs to. */
  function collectionOf(view: GalleryView): Collection | undefined {
    const id = view.kind === "negatives" ? view.collectionId : passById(view.passId)?.collectionId;
    return id === undefined ? undefined : collectionById(id);
  }

  return {
    collections,
    passes,
    loaded,
    load,
    createCollectionFromFolder,
    createPass,
    renameCollection,
    deleteCollection,
    deletePass,
    renamePass,
    addPhotosToPass,
    removePhotosFromPass,
    addPerson,
    removePerson,
    loadPhotos,
    photosOf,
    photosLoaded,
    collectionById,
    passById,
    passesOf,
    participantById,
    collectionOf,
  };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useLibraryStore, import.meta.hot));
