//! Exporting Photos into a folder outside the app. Originals are only ever read.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// A byte-for-byte copy of the RAW file.
    Raw,
    /// A JPEG developed from the RAW file, at most `JPEG_MAX_BYTES` large.
    Jpg,
}

/// Size limit of an exported JPEG.
pub const JPEG_MAX_BYTES: usize = 5_000_000;

/// What to do when the destination already has a file with the exported name.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OnConflict {
    /// Write nothing and report the conflict, so the caller can ask the user.
    Ask,
    Overwrite,
    Skip,
    /// Write under a free name such as "IMG_0001 (2).RAF".
    KeepBoth,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "status")]
pub enum Outcome {
    Written { path: PathBuf },
    Skipped,
    Conflict { path: PathBuf },
}

/// Exports one RAW file into `dest_dir` in `format`, resolving a name clash per `on_conflict`.
pub fn export(raw_path: &Path, dest_dir: &Path, format: Format, on_conflict: OnConflict) -> Result<Outcome, String> {
    let name = raw_path.file_name().ok_or("The photo has no file name")?;
    let target = match format {
        Format::Raw => dest_dir.join(name),
        Format::Jpg => dest_dir.join(name).with_extension("jpg"),
    };
    let target = if target.exists() {
        match on_conflict {
            OnConflict::Ask => return Ok(Outcome::Conflict { path: target }),
            OnConflict::Skip => return Ok(Outcome::Skipped),
            OnConflict::Overwrite => target,
            OnConflict::KeepBoth => free_path(&target),
        }
    } else {
        target
    };
    let written = match format {
        Format::Raw => std::fs::copy(raw_path, &target).map(|_| ()),
        Format::Jpg => std::fs::write(&target, crate::images::export_jpeg(raw_path, JPEG_MAX_BYTES)?),
    };
    written.map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(Outcome::Written { path: target })
}

/// The first "stem (n).ext" next to `taken` that does not exist yet, counting from 2.
fn free_path(taken: &Path) -> PathBuf {
    let stem = taken.file_stem().unwrap_or_default().to_string_lossy();
    let extension = taken.extension().map(|ext| format!(".{}", ext.to_string_lossy())).unwrap_or_default();
    (2..)
        .map(|n| taken.with_file_name(format!("{stem} ({n}){extension}")))
        .find(|candidate| !candidate.exists())
        .expect("some numbered name is free")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh directory with a source RAW file and an empty destination folder.
    fn setup(test: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("consensus-export-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dest = root.join("out");
        std::fs::create_dir_all(&dest).unwrap();
        let raw = root.join("IMG_1.RAF");
        std::fs::write(&raw, b"raw bytes \x00\x01\x02").unwrap();
        (root, raw, dest)
    }

    #[test]
    fn raw_export_is_a_byte_identical_copy() {
        let (root, raw, dest) = setup("copy");

        let outcome = export(&raw, &dest, Format::Raw, OnConflict::Ask).unwrap();

        assert_eq!(outcome, Outcome::Written { path: dest.join("IMG_1.RAF") });
        assert_eq!(std::fs::read(dest.join("IMG_1.RAF")).unwrap(), std::fs::read(&raw).unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_name_clash_is_resolved_as_asked() {
        let (root, raw, dest) = setup("conflict");
        let existing = dest.join("IMG_1.RAF");
        std::fs::write(&existing, b"old").unwrap();

        assert_eq!(export(&raw, &dest, Format::Raw, OnConflict::Ask).unwrap(), Outcome::Conflict { path: existing.clone() });
        assert_eq!(export(&raw, &dest, Format::Raw, OnConflict::Skip).unwrap(), Outcome::Skipped);
        assert_eq!(std::fs::read(&existing).unwrap(), b"old");

        let kept_both = export(&raw, &dest, Format::Raw, OnConflict::KeepBoth).unwrap();
        assert_eq!(kept_both, Outcome::Written { path: dest.join("IMG_1 (2).RAF") });
        assert_eq!(std::fs::read(&existing).unwrap(), b"old");

        export(&raw, &dest, Format::Raw, OnConflict::Overwrite).unwrap();
        assert_eq!(std::fs::read(&existing).unwrap(), std::fs::read(&raw).unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }
}
