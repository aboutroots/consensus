import { invoke } from "@tauri-apps/api/core";

export type ExportFormat = "raw";

/** How to handle a file of the same name in the destination; "ask" only reports the clash. */
export type OnConflict = "ask" | "overwrite" | "skip" | "keep-both";

export type ExportOutcome =
  | { status: "written"; path: string }
  | { status: "skipped" }
  | { status: "conflict"; path: string };

export function exportPhoto(
  photoId: number,
  folder: string,
  format: ExportFormat,
  onConflict: OnConflict,
): Promise<ExportOutcome> {
  return invoke("export_photo", { photoId, folder, format, onConflict });
}
