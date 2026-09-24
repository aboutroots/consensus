import { invoke } from "@tauri-apps/api/core";

/** "raw" copies the original file; "jpg" develops it into a JPEG of at most 5 MB. */
export type ExportFormat = "raw" | "jpg";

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
