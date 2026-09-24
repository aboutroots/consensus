//! The SQLite database that holds every Collection, Pass and Decision.

use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;

/// The app's single database connection, shared by all commands.
pub struct Db(pub Mutex<Connection>);

/// Schema versions in order; entry `n` upgrades a database from `user_version` n to n + 1.
const MIGRATIONS: &[&str] = &[r#"
    CREATE TABLE photos (
        id          INTEGER PRIMARY KEY,
        path        TEXT NOT NULL UNIQUE,
        filename    TEXT NOT NULL,
        width       INTEGER,
        height      INTEGER,
        date_taken  TEXT,
        created_at  TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE collections (
        id          INTEGER PRIMARY KEY,
        name        TEXT NOT NULL,
        created_at  TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE collection_photos (
        collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
        photo_id      INTEGER NOT NULL REFERENCES photos(id),
        position      INTEGER NOT NULL,
        PRIMARY KEY (collection_id, photo_id)
    );

    CREATE TABLE passes (
        id            INTEGER PRIMARY KEY,
        collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
        name          TEXT NOT NULL,
        created_at    TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE pass_photos (
        pass_id   INTEGER NOT NULL REFERENCES passes(id) ON DELETE CASCADE,
        photo_id  INTEGER NOT NULL REFERENCES photos(id),
        position  INTEGER NOT NULL,
        PRIMARY KEY (pass_id, photo_id)
    );

    CREATE TABLE pass_participants (
        id       INTEGER PRIMARY KEY,
        pass_id  INTEGER NOT NULL REFERENCES passes(id) ON DELETE CASCADE,
        name     TEXT NOT NULL,
        UNIQUE (pass_id, name)
    );

    CREATE TABLE decisions (
        pass_id        INTEGER NOT NULL REFERENCES passes(id) ON DELETE CASCADE,
        participant_id INTEGER NOT NULL REFERENCES pass_participants(id) ON DELETE CASCADE,
        photo_id       INTEGER NOT NULL REFERENCES photos(id),
        decision       TEXT NOT NULL CHECK (decision IN ('kept', 'rejected')),
        UNIQUE (pass_id, participant_id, photo_id)
    );
"#];

/// Opens (creating if needed) the database file at `path` and brings its schema up to date.
pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    prepare(&conn)?;
    Ok(conn)
}

/// Opens a throwaway in-memory database with the current schema.
#[cfg(test)]
pub fn open_in_memory() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    prepare(&conn).unwrap();
    conn
}

fn prepare(conn: &Connection) -> rusqlite::Result<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        conn.execute_batch(sql)?;
        conn.pragma_update(None, "user_version", index as i64 + 1)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_database_gets_the_latest_schema_version() {
        let conn = open_in_memory();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, MIGRATIONS.len() as i64);
    }

    #[test]
    fn reopening_does_not_rerun_migrations() {
        let conn = open_in_memory();
        prepare(&conn).unwrap();
    }
}
