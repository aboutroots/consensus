//! Passes and their Participants.

use crate::collections::Photo;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

/// Name of the Participant every Pass gets for deciding jointly; no Person may use it.
pub const TOGETHER: &str = "Together";

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Participant {
    pub id: i64,
    pub pass_id: i64,
    pub name: String,
    pub is_together: bool,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Pass {
    pub id: i64,
    pub collection_id: i64,
    pub name: String,
    pub photo_count: i64,
    /// Persons in the order they were added, followed by Together.
    pub participants: Vec<Participant>,
}

/// Creates a Pass in a Collection over `photo_ids` in the given order, together with its Together
/// Participant. A missing or blank `name` becomes "Pass N". When `persons_from` names another Pass of
/// the same Collection, its Persons join the new Pass under the same names (without their
/// Decisions). Fails if any Photo is not in the Collection.
pub fn create(
    conn: &mut Connection,
    collection_id: i64,
    photo_ids: &[i64],
    name: Option<&str>,
    persons_from: Option<i64>,
) -> Result<Pass, String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let existing: i64 = tx
        .query_row("SELECT COUNT(*) FROM passes WHERE collection_id = ?1", params![collection_id], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let name = match name.map(str::trim) {
        Some(name) if !name.is_empty() => name.to_owned(),
        _ => format!("Pass {}", existing + 1),
    };
    tx.execute("INSERT INTO passes (collection_id, name) VALUES (?1, ?2)", params![collection_id, name])
        .map_err(|e| e.to_string())?;
    let pass_id = tx.last_insert_rowid();
    {
        let mut add = tx
            .prepare(
                "INSERT INTO pass_photos (pass_id, photo_id, position)
                 SELECT ?1, photo_id, ?3 FROM collection_photos WHERE collection_id = ?4 AND photo_id = ?2",
            )
            .map_err(|e| e.to_string())?;
        for (position, photo_id) in photo_ids.iter().enumerate() {
            let added = add
                .execute(params![pass_id, photo_id, position as i64, collection_id])
                .map_err(|e| e.to_string())?;
            if added == 0 {
                return Err(format!("Photo {photo_id} is not in this collection"));
            }
        }
    }
    if let Some(source) = persons_from {
        tx.execute(
            "INSERT INTO pass_participants (pass_id, name)
             SELECT ?1, pa.name FROM pass_participants pa JOIN passes p ON p.id = pa.pass_id
             WHERE pa.pass_id = ?2 AND p.collection_id = ?3 AND pa.name != ?4 ORDER BY pa.id",
            params![pass_id, source, collection_id, TOGETHER],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.execute("INSERT INTO pass_participants (pass_id, name) VALUES (?1, ?2)", params![pass_id, TOGETHER])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    get(conn, pass_id)
}

/// Every Pass of every Collection, oldest first.
pub fn list(conn: &Connection) -> Result<Vec<Pass>, String> {
    let ids: Vec<i64> = conn
        .prepare("SELECT id FROM passes ORDER BY id")
        .and_then(|mut stmt| stmt.query_map([], |row| row.get(0))?.collect())
        .map_err(|e| e.to_string())?;
    ids.into_iter().map(|id| get(conn, id)).collect()
}

fn get(conn: &Connection, pass_id: i64) -> Result<Pass, String> {
    let (collection_id, name, photo_count) = conn
        .query_row(
            "SELECT collection_id, name, (SELECT COUNT(*) FROM pass_photos WHERE pass_id = p.id)
             FROM passes p WHERE id = ?1",
            params![pass_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|e| e.to_string())?;
    let participants = conn
        .prepare(
            "SELECT id, pass_id, name, name = ?2 FROM pass_participants WHERE pass_id = ?1
             ORDER BY name = ?2, id",
        )
        .and_then(|mut stmt| {
            stmt.query_map(params![pass_id, TOGETHER], |row| {
                Ok(Participant {
                    id: row.get(0)?,
                    pass_id: row.get(1)?,
                    name: row.get(2)?,
                    is_together: row.get(3)?,
                })
            })?
            .collect()
        })
        .map_err(|e| e.to_string())?;
    Ok(Pass { id: pass_id, collection_id, name, photo_count, participants })
}

/// The input Photos of a Pass, in Pass order.
pub fn photos(conn: &Connection, pass_id: i64) -> rusqlite::Result<Vec<Photo>> {
    let mut stmt = conn.prepare(
        "SELECT p.id, p.path, p.filename
         FROM pass_photos pp JOIN photos p ON p.id = pp.photo_id
         WHERE pp.pass_id = ?1 ORDER BY pp.position",
    )?;
    let rows = stmt.query_map(params![pass_id], |row| {
        Ok(Photo { id: row.get(0)?, path: row.get(1)?, filename: row.get(2)? })
    })?;
    rows.collect()
}

/// Appends `photo_ids` to a Pass in the given order, skipping Photos it already has. Fails, adding
/// nothing, if any Photo is not in the Pass's Collection.
pub fn add_photos(conn: &mut Connection, pass_id: i64, photo_ids: &[i64]) -> Result<Pass, String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let (collection_id, mut next_position): (i64, i64) = tx
        .query_row(
            "SELECT collection_id, (SELECT COALESCE(MAX(position) + 1, 0) FROM pass_photos WHERE pass_id = p.id)
             FROM passes p WHERE id = ?1",
            params![pass_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    {
        let mut in_collection = tx
            .prepare("SELECT 1 FROM collection_photos WHERE collection_id = ?1 AND photo_id = ?2")
            .map_err(|e| e.to_string())?;
        let mut add = tx
            .prepare("INSERT OR IGNORE INTO pass_photos (pass_id, photo_id, position) VALUES (?1, ?2, ?3)")
            .map_err(|e| e.to_string())?;
        for photo_id in photo_ids {
            if !in_collection.exists(params![collection_id, photo_id]).map_err(|e| e.to_string())? {
                return Err(format!("Photo {photo_id} is not in this collection"));
            }
            if add.execute(params![pass_id, photo_id, next_position]).map_err(|e| e.to_string())? > 0 {
                next_position += 1;
            }
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    get(conn, pass_id)
}

/// Removes Photos from a Pass together with every Decision made on them in that Pass.
pub fn remove_photos(conn: &mut Connection, pass_id: i64, photo_ids: &[i64]) -> Result<Pass, String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    for photo_id in photo_ids {
        tx.execute("DELETE FROM decisions WHERE pass_id = ?1 AND photo_id = ?2", params![pass_id, photo_id])
            .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM pass_photos WHERE pass_id = ?1 AND photo_id = ?2", params![pass_id, photo_id])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    get(conn, pass_id)
}

/// Renames a Pass; the new name is trimmed and must not be empty.
pub fn rename(conn: &Connection, pass_id: i64, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A name is required".into());
    }
    conn.execute("UPDATE passes SET name = ?1 WHERE id = ?2", params![name, pass_id])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Deletes a Pass with its Participants and Decisions.
pub fn delete(conn: &Connection, pass_id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM passes WHERE id = ?1", params![pass_id]).map(|_| ())
}

/// Adds a Person to a Pass. The name is trimmed and must be non-empty, not "Together", and not
/// already used in this Pass (ignoring case).
pub fn add_person(conn: &Connection, pass_id: i64, name: &str) -> Result<Participant, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A name is required".into());
    }
    if name.eq_ignore_ascii_case(TOGETHER) {
        return Err(format!("\"{TOGETHER}\" is reserved"));
    }
    let taken = conn
        .query_row(
            "SELECT 1 FROM pass_participants WHERE pass_id = ?1 AND lower(name) = lower(?2)",
            params![pass_id, name],
            |_| Ok(()),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if taken.is_some() {
        return Err(format!("{name} is already in this pass"));
    }
    conn.execute("INSERT INTO pass_participants (pass_id, name) VALUES (?1, ?2)", params![pass_id, name])
        .map_err(|e| e.to_string())?;
    Ok(Participant { id: conn.last_insert_rowid(), pass_id, name: name.to_owned(), is_together: false })
}

/// Removes a Person from their Pass together with their Decisions in it. Together cannot be removed.
pub fn remove_person(conn: &Connection, participant_id: i64) -> Result<(), String> {
    let removed = conn
        .execute(
            "DELETE FROM pass_participants WHERE id = ?1 AND name != ?2",
            params![participant_id, TOGETHER],
        )
        .map_err(|e| e.to_string())?;
    if removed == 0 {
        return Err("This participant cannot be removed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collections;
    use crate::db::open_in_memory;
    use std::path::PathBuf;

    /// A Collection of three Photos; returns (collection id, photo ids in order).
    fn collection(conn: &mut Connection, name: &str) -> (i64, Vec<i64>) {
        let files: Vec<PathBuf> = ["A.RAF", "B.RAF", "C.RAF"].iter().map(|f| PathBuf::from("/p").join(f)).collect();
        let collection = collections::create(conn, name, &files).unwrap();
        let ids = collections::photos(conn, collection.id).unwrap().iter().map(|p| p.id).collect();
        (collection.id, ids)
    }

    #[test]
    fn a_new_pass_is_numbered_and_has_only_together() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");

        let first = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let second = create(&mut conn, collection_id, &photo_ids[..1], Some("  "), None).unwrap();
        let named = create(&mut conn, collection_id, &photo_ids[..1], Some(" Finalists "), None).unwrap();

        assert_eq!((first.name.as_str(), first.photo_count), ("Pass 1", 3));
        assert_eq!((second.name.as_str(), second.photo_count), ("Pass 2", 1));
        assert_eq!(named.name, "Finalists");
        let names: Vec<&str> = first.participants.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, [TOGETHER]);
        assert!(first.participants[0].is_together);
    }

    #[test]
    fn a_pass_can_start_with_the_persons_of_another_pass() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");
        let first = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let micha = add_person(&conn, first.id, "Micha").unwrap();
        add_person(&conn, first.id, "Edytka").unwrap();
        crate::decisions::set(&conn, micha.id, photo_ids[0], Some(crate::decisions::Verdict::Kept)).unwrap();

        let second = create(&mut conn, collection_id, &photo_ids[..1], None, Some(first.id)).unwrap();

        let names: Vec<&str> = second.participants.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Micha", "Edytka", TOGETHER]);
        assert!(crate::decisions::of_pass(&conn, second.id).unwrap().is_empty());
    }

    #[test]
    fn persons_are_not_copied_from_another_collection() {
        let mut conn = open_in_memory();
        let (finland, finland_photos) = collection(&mut conn, "Finland");
        let (kyoto, kyoto_photos) = collection(&mut conn, "Kyoto");
        let kyoto_pass = create(&mut conn, kyoto, &kyoto_photos, None, None).unwrap();
        add_person(&conn, kyoto_pass.id, "Leon").unwrap();

        let pass = create(&mut conn, finland, &finland_photos, None, Some(kyoto_pass.id)).unwrap();

        assert_eq!(pass.participants.len(), 1);
    }

    #[test]
    fn adding_photos_appends_new_ones_in_order_and_skips_present_ones() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");
        let pass = create(&mut conn, collection_id, &[photo_ids[1]], None, None).unwrap();

        let pass = add_photos(&mut conn, pass.id, &[photo_ids[2], photo_ids[1], photo_ids[0]]).unwrap();

        let filenames: Vec<String> = photos(&conn, pass.id).unwrap().into_iter().map(|p| p.filename).collect();
        assert_eq!(filenames, ["B.RAF", "C.RAF", "A.RAF"]);
        assert_eq!(pass.photo_count, 3);
    }

    #[test]
    fn adding_a_photo_from_another_collection_adds_nothing() {
        let mut conn = open_in_memory();
        let (finland, finland_photos) = collection(&mut conn, "Finland");
        let kyoto = collections::create(&mut conn, "Kyoto", &[PathBuf::from("/kyoto/X.RAF")]).unwrap();
        let foreign = collections::photos(&conn, kyoto.id).unwrap()[0].id;
        let pass = create(&mut conn, finland, &finland_photos[..1], None, None).unwrap();

        assert!(add_photos(&mut conn, pass.id, &[finland_photos[1], foreign]).is_err());
        assert_eq!(get(&conn, pass.id).unwrap().photo_count, 1);
    }

    #[test]
    fn removing_photos_drops_their_decisions_in_that_pass_only() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");
        let first = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let second = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let in_first = add_person(&conn, first.id, "Micha").unwrap();
        let in_second = add_person(&conn, second.id, "Micha").unwrap();
        for person in [in_first.id, in_second.id] {
            crate::decisions::set(&conn, person, photo_ids[0], Some(crate::decisions::Verdict::Kept)).unwrap();
        }

        let first = remove_photos(&mut conn, first.id, &[photo_ids[0]]).unwrap();

        let filenames: Vec<String> = photos(&conn, first.id).unwrap().into_iter().map(|p| p.filename).collect();
        assert_eq!(filenames, ["B.RAF", "C.RAF"]);
        assert!(crate::decisions::of_pass(&conn, first.id).unwrap().is_empty());
        assert_eq!(crate::decisions::of_pass(&conn, second.id).unwrap().len(), 1);
        assert_eq!(get(&conn, second.id).unwrap().photo_count, 3);
    }

    #[test]
    fn renaming_a_pass_trims_and_refuses_blank_names() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");
        let pass = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();

        assert!(rename(&conn, pass.id, "   ").is_err());
        rename(&conn, pass.id, " Finalists ").unwrap();

        assert_eq!(get(&conn, pass.id).unwrap().name, "Finalists");
    }

    #[test]
    fn deleting_a_pass_leaves_the_other_passes_alone() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");
        let first = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let second = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let person = add_person(&conn, first.id, "Micha").unwrap();
        crate::decisions::set(&conn, person.id, photo_ids[0], Some(crate::decisions::Verdict::Kept)).unwrap();

        delete(&conn, first.id).unwrap();

        let remaining: Vec<i64> = list(&conn).unwrap().iter().map(|p| p.id).collect();
        assert_eq!(remaining, [second.id]);
        assert!(crate::decisions::of_pass(&conn, first.id).unwrap().is_empty());
    }

    #[test]
    fn pass_keeps_the_hand_picked_order() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");

        let pass = create(&mut conn, collection_id, &[photo_ids[2], photo_ids[0]], None, None).unwrap();

        let filenames: Vec<String> = photos(&conn, pass.id).unwrap().into_iter().map(|p| p.filename).collect();
        assert_eq!(filenames, ["C.RAF", "A.RAF"]);
    }

    #[test]
    fn pass_refuses_photos_from_another_collection() {
        let mut conn = open_in_memory();
        let (finland, _) = collection(&mut conn, "Finland");
        let files = [PathBuf::from("/other/X.RAF")];
        let other = collections::create(&mut conn, "Other", &files).unwrap();
        let foreign = collections::photos(&conn, other.id).unwrap()[0].id;

        assert!(create(&mut conn, finland, &[foreign], None, None).is_err());
        assert!(list(&conn).unwrap().is_empty());
    }

    #[test]
    fn person_names_must_be_present_unique_and_not_together() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");
        let pass = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();

        assert!(add_person(&conn, pass.id, "  ").is_err());
        assert!(add_person(&conn, pass.id, "together").is_err());
        add_person(&conn, pass.id, " Micha ").unwrap();
        assert!(add_person(&conn, pass.id, "micha").is_err());

        let names: Vec<String> = get(&conn, pass.id).unwrap().participants.into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Micha", TOGETHER]);
    }

    #[test]
    fn removing_a_person_touches_only_their_pass() {
        let mut conn = open_in_memory();
        let (collection_id, photo_ids) = collection(&mut conn, "Finland");
        let first = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let second = create(&mut conn, collection_id, &photo_ids, None, None).unwrap();
        let in_first = add_person(&conn, first.id, "Micha").unwrap();
        add_person(&conn, second.id, "Micha").unwrap();

        remove_person(&conn, in_first.id).unwrap();

        assert_eq!(get(&conn, first.id).unwrap().participants.len(), 1);
        assert_eq!(get(&conn, second.id).unwrap().participants.len(), 2);
        let together = get(&conn, first.id).unwrap().participants[0].id;
        assert!(remove_person(&conn, together).is_err());
    }
}
