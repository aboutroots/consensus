import { acceptHMRUpdate, defineStore } from "pinia";
import { ref } from "vue";
import * as api from "@/api/exports";
import type { ExportFormat, OnConflict } from "@/api/exports";

/** A resolution the user can pick for a name clash. */
export type ConflictChoice = Exclude<OnConflict, "ask">;

/** A name clash waiting for the user's answer. */
export interface PendingConflict {
  path: string;
  answer: (choice: ConflictChoice, applyToRest: boolean) => void;
}

/** The latest export: its progress while running, and a summary once finished. */
export interface ExportRun {
  total: number;
  done: number;
  written: number;
  skipped: number;
  failed: string[];
  folder: string;
  finished: boolean;
}

/** Exports Photos one at a time, pausing to ask the user about each file-name clash. */
export const useExportsStore = defineStore("exports", () => {
  const run = ref<ExportRun | null>(null);
  const conflict = ref<PendingConflict | null>(null);

  function askAbout(path: string): Promise<{ choice: ConflictChoice; applyToRest: boolean }> {
    return new Promise((resolve) => {
      conflict.value = {
        path,
        answer: (choice, applyToRest) => {
          conflict.value = null;
          resolve({ choice, applyToRest });
        },
      };
    });
  }

  async function start(photoIds: number[], folder: string, format: ExportFormat) {
    const current: ExportRun = { total: photoIds.length, done: 0, written: 0, skipped: 0, failed: [], folder, finished: false };
    run.value = current;
    let standing: OnConflict = "ask";
    for (const photoId of photoIds) {
      try {
        let outcome = await api.exportPhoto(photoId, folder, format, standing);
        if (outcome.status === "conflict") {
          const { choice, applyToRest } = await askAbout(outcome.path);
          if (applyToRest) standing = choice;
          outcome = await api.exportPhoto(photoId, folder, format, choice);
        }
        if (outcome.status === "written") current.written++;
        else current.skipped++;
      } catch (error) {
        current.failed.push(String(error));
      }
      current.done++;
      run.value = { ...current };
    }
    run.value = { ...current, finished: true };
  }

  return { run, conflict, start };
});

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useExportsStore, import.meta.hot));
