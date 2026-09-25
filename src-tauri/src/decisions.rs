//! Decisions: one Participant's Kept or Rejected verdict on one Photo in one Pass.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Kept,
    Rejected,
}

impl Verdict {
    fn as_str(self) -> &'static str {
        match self {
            Verdict::Kept => "kept",
            Verdict::Rejected => "rejected",
        }
    }

    fn parse(text: &str) -> rusqlite::Result<Self> {
        match text {
            "kept" => Ok(Verdict::Kept),
            "rejected" => Ok(Verdict::Rejected),
            other => Err(rusqlite::Error::InvalidColumnType(0, other.to_owned(), rusqlite::types::Type::Text)),
        }
    }
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub participant_id: i64,
    pub photo_id: i64,
    pub verdict: Verdict,
}

/// Records a Participant's verdict on a Photo of their Pass, replacing any earlier one; `None`
/// clears it back to Undecided. Fails if the Photo is not in the Participant's Pass.
pub fn set(conn: &Connection, participant_id: i64, photo_id: i64, verdict: Option<Verdict>) -> Result<(), String> {
    let pass_id: i64 = conn
        .query_row(
            "SELECT pp.pass_id FROM pass_participants pa
             JOIN pass_photos pp ON pp.pass_id = pa.pass_id AND pp.photo_id = ?2
             WHERE pa.id = ?1",
            params![participant_id, photo_id],
            |row| row.get(0),
        )
        .map_err(|_| format!("Photo {photo_id} is not in this participant's pass"))?;
    let result = match verdict {
        Some(verdict) => conn.execute(
            "INSERT INTO decisions (pass_id, participant_id, photo_id, decision) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (pass_id, participant_id, photo_id) DO UPDATE SET decision = excluded.decision",
            params![pass_id, participant_id, photo_id, verdict.as_str()],
        ),
        None => conn.execute(
            "DELETE FROM decisions WHERE participant_id = ?1 AND photo_id = ?2",
            params![participant_id, photo_id],
        ),
    };
    result.map(|_| ()).map_err(|e| e.to_string())
}

/// Every Decision made in a Pass, by any Participant.
pub fn of_pass(conn: &Connection, pass_id: i64) -> rusqlite::Result<Vec<Decision>> {
    let mut stmt = conn.prepare("SELECT participant_id, photo_id, decision FROM decisions WHERE pass_id = ?1")?;
    let rows = stmt.query_map(params![pass_id], |row| {
        Ok(Decision {
            participant_id: row.get(0)?,
            photo_id: row.get(1)?,
            verdict: Verdict::parse(&row.get::<_, String>(2)?)?,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::{collections, passes};
    use std::path::PathBuf;

    /// A Pass over two Photos with one Person; returns (pass id, person id, photo ids).
    fn pass_with_person(conn: &mut Connection) -> (i64, i64, Vec<i64>) {
        let files = [PathBuf::from("/p/A.RAF"), PathBuf::from("/p/B.RAF")];
        let collection = collections::create(conn, "Finland", &files).unwrap();
        let photo_ids: Vec<i64> = collections::photos(conn, collection.id).unwrap().iter().map(|p| p.id).collect();
        let pass = passes::create(conn, collection.id, &photo_ids, None, None).unwrap();
        let person = passes::add_person(conn, pass.id, "Micha").unwrap();
        (pass.id, person.id, photo_ids)
    }

    #[test]
    fn a_new_verdict_replaces_the_old_one() {
        let mut conn = open_in_memory();
        let (pass_id, person, photos) = pass_with_person(&mut conn);

        set(&conn, person, photos[0], Some(Verdict::Kept)).unwrap();
        set(&conn, person, photos[0], Some(Verdict::Rejected)).unwrap();

        let expected = vec![Decision { participant_id: person, photo_id: photos[0], verdict: Verdict::Rejected }];
        assert_eq!(of_pass(&conn, pass_id).unwrap(), expected);
    }

    #[test]
    fn clearing_returns_the_photo_to_undecided() {
        let mut conn = open_in_memory();
        let (pass_id, person, photos) = pass_with_person(&mut conn);

        set(&conn, person, photos[1], Some(Verdict::Kept)).unwrap();
        set(&conn, person, photos[1], None).unwrap();

        assert!(of_pass(&conn, pass_id).unwrap().is_empty());
    }

    #[test]
    fn photos_outside_the_pass_cannot_be_decided() {
        let mut conn = open_in_memory();
        let (_, person, _) = pass_with_person(&mut conn);
        let other = collections::create(&mut conn, "Other", &[PathBuf::from("/o/X.RAF")]).unwrap();
        let foreign = collections::photos(&conn, other.id).unwrap()[0].id;

        assert!(set(&conn, person, foreign, Some(Verdict::Kept)).is_err());
    }

    #[test]
    fn removing_a_person_removes_their_decisions() {
        let mut conn = open_in_memory();
        let (pass_id, person, photos) = pass_with_person(&mut conn);
        set(&conn, person, photos[0], Some(Verdict::Kept)).unwrap();

        passes::remove_person(&conn, person).unwrap();

        assert!(of_pass(&conn, pass_id).unwrap().is_empty());
    }
}
