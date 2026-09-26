//! Collections: named, ordered sets of Photos built from a folder of RAW files.

use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// File extensions (lowercase) treated as RAW Photos.
pub const RAW_EXTENSIONS: &[&str] = &["cr3", "cr2", "nef", "arw", "raf", "orf", "rw2", "dng"];

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub photo_count: i64,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Photo {
    pub id: i64,
    pub path: String,
    pub filename: String,
}

/// Lists the RAW files directly inside `dir` (not in subfolders), sorted by filename.
pub fn raw_files_in(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_file() && is_raw(path))
        .collect();
    files.sort_by_key(|path| path.file_name().map(|name| name.to_owned()));
    Ok(files)
}

fn is_raw(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| RAW_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// Creates a Collection holding `files` in the given order. A file already known as a Photo
/// reuses its existing row, so the same RAW file is never recorded twice.
pub fn create(conn: &mut Connection, name: &str, files: &[PathBuf]) -> rusqlite::Result<Collection> {
    let tx = conn.transaction()?;
    tx.execute("INSERT INTO collections (name) VALUES (?1)", params![name])?;
    let collection_id = tx.last_insert_rowid();
    {
        let mut insert_photo = tx.prepare(
            "INSERT INTO photos (path, filename) VALUES (?1, ?2) ON CONFLICT (path) DO NOTHING",
        )?;
        let mut photo_id = tx.prepare("SELECT id FROM photos WHERE path = ?1")?;
        let mut link = tx.prepare(
            "INSERT INTO collection_photos (collection_id, photo_id, position) VALUES (?1, ?2, ?3)",
        )?;
        for (position, file) in files.iter().enumerate() {
            let path = file.to_string_lossy();
            let filename = file.file_name().unwrap_or_default().to_string_lossy();
            insert_photo.execute(params![path, filename])?;
            let id: i64 = photo_id.query_row(params![path], |row| row.get(0))?;
            link.execute(params![collection_id, id, position as i64])?;
        }
    }
    tx.commit()?;
    Ok(Collection {
        id: collection_id,
        name: name.to_owned(),
        photo_count: files.len() as i64,
    })
}

/// All Collections, oldest first, with the size of their Original Negatives.
pub fn list(conn: &Connection) -> rusqlite::Result<Vec<Collection>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, COUNT(cp.photo_id)
         FROM collections c LEFT JOIN collection_photos cp ON cp.collection_id = c.id
         GROUP BY c.id ORDER BY c.id",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Collection {
            id: row.get(0)?,
            name: row.get(1)?,
            photo_count: row.get(2)?,
        })
    })?;
    rows.collect()
}

/// The Original Negatives of a Collection, in Collection order.
pub fn photos(conn: &Connection, collection_id: i64) -> rusqlite::Result<Vec<Photo>> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.path, p.filename
         FROM collection_photos cp JOIN photos p ON p.id = cp.photo_id
         WHERE cp.collection_id = ?1 ORDER BY cp.position",
    )?;
    let rows = stmt.query_map(params![collection_id], |row| {
        Ok(Photo {
            id: row.get(0)?,
            path: row.get(1)?,
            filename: row.get(2)?,
        })
    })?;
    rows.collect()
}

/// Renames a Collection; the new name is trimmed and must not be empty.
pub fn rename(conn: &Connection, collection_id: i64, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A name is required".into());
    }
    conn.execute("UPDATE collections SET name = ?1 WHERE id = ?2", params![name, collection_id])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Deletes a Collection with its Passes, Participants and Decisions. Photo rows stay, so their ids
/// (which name cached images) are never handed to other files; RAW files on disk are untouched.
pub fn delete(conn: &Connection, collection_id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM collections WHERE id = ?1", params![collection_id]).map(|_| ())
}

/// Where on disk the RAW file of a Photo lives.
pub fn photo_path(conn: &Connection, photo_id: i64) -> rusqlite::Result<PathBuf> {
    conn.query_row("SELECT path FROM photos WHERE id = ?1", params![photo_id], |row| {
        row.get::<_, String>(0).map(PathBuf::from)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(|name| PathBuf::from("/photos").join(name)).collect()
    }

    #[test]
    fn create_stores_photos_in_the_given_order() {
        let mut conn = open_in_memory();
        let collection = create(&mut conn, "Finland 2026", &paths(&["B.CR3", "A.CR3"])).unwrap();

        let filenames: Vec<String> = photos(&conn, collection.id)
            .unwrap()
            .into_iter()
            .map(|photo| photo.filename)
            .collect();
        assert_eq!(filenames, ["B.CR3", "A.CR3"]);
        assert_eq!(collection.photo_count, 2);
    }

    #[test]
    fn same_file_in_two_collections_is_one_photo() {
        let mut conn = open_in_memory();
        create(&mut conn, "First", &paths(&["A.CR3"])).unwrap();
        create(&mut conn, "Second", &paths(&["A.CR3"])).unwrap();

        let photo_rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM photos", [], |row| row.get(0))
            .unwrap();
        assert_eq!(photo_rows, 1);
        let counts: Vec<i64> = list(&conn).unwrap().iter().map(|c| c.photo_count).collect();
        assert_eq!(counts, [1, 1]);
    }

    #[test]
    fn deleting_a_collection_removes_its_passes_and_decisions_but_not_its_photos() {
        let mut conn = open_in_memory();
        let collection = create(&mut conn, "Finland", &paths(&["A.RAF"])).unwrap();
        let photo_ids: Vec<i64> = photos(&conn, collection.id).unwrap().iter().map(|p| p.id).collect();
        let pass = crate::passes::create(&mut conn, collection.id, &photo_ids, None, None).unwrap();
        let person = crate::passes::add_person(&conn, pass.id, "Micha").unwrap();
        crate::decisions::set(&conn, person.id, photo_ids[0], Some(crate::decisions::Verdict::Kept)).unwrap();

        delete(&conn, collection.id).unwrap();

        let count = |table: &str| -> i64 {
            conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get(0)).unwrap()
        };
        assert_eq!(
            [count("collections"), count("passes"), count("pass_participants"), count("decisions")],
            [0, 0, 0, 0]
        );
        assert_eq!(count("photos"), 1);
    }

    #[test]
    fn renaming_trims_and_refuses_blank_names() {
        let mut conn = open_in_memory();
        let collection = create(&mut conn, "Finland", &paths(&["A.RAF"])).unwrap();

        assert!(rename(&conn, collection.id, "  ").is_err());
        rename(&conn, collection.id, " Kyoto ").unwrap();

        assert_eq!(list(&conn).unwrap()[0].name, "Kyoto");
    }

    #[test]
    fn raw_files_in_keeps_only_top_level_raw_files_sorted() {
        let dir = std::env::temp_dir().join(format!("consensus-scan-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        for name in ["b.cr3", "A.NEF", "notes.txt", "sub/c.cr3"] {
            std::fs::write(dir.join(name), b"").unwrap();
        }

        let found: Vec<String> = raw_files_in(&dir)
            .unwrap()
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        std::fs::remove_dir_all(&dir).unwrap();

        assert_eq!(found, ["A.NEF", "b.cr3"]);
    }
}
