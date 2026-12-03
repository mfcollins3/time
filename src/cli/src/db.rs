// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! Persistence for Pomodoros in a local SQLite database.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension};
use uuid::Uuid;

use crate::i18n::fl;

/// SQL expression producing the current UTC time as an ISO-8601 string with
/// millisecond precision, e.g. `2026-11-21T14:03:07.123Z`.
const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%fZ', 'now')";

/// Schema migrations, applied in order. The number of applied migrations is
/// stored in `PRAGMA user_version`. Never edit an existing entry; append a new
/// one instead.
const MIGRATIONS: &[&str] = &[
    // 1: Pomodoros. `end_time` is NULL if the Pomodoro was cancelled or the
    // program was terminated before it finished.
    "CREATE TABLE pomodoros (
         id          INTEGER PRIMARY KEY AUTOINCREMENT,
         public_id   TEXT NOT NULL UNIQUE,
         start_time  TEXT NOT NULL,
         end_time    TEXT
     )",
    // 2: Listing Pomodoros filters and sorts by start time.
    "CREATE INDEX pomodoros_start_time ON pomodoros (start_time)",
];

/// A recorded Pomodoro. Times are the stored UTC ISO-8601 text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pomodoro {
    pub public_id: String,
    pub start_time: String,
    /// `None` if the Pomodoro was cancelled or the program was terminated.
    pub end_time: Option<String>,
}

impl Pomodoro {
    pub fn is_completed(&self) -> bool {
        self.end_time.is_some()
    }
}

/// Filters for [`Database::list_pomodoros`]. `since` is inclusive and `until`
/// is exclusive; both compare against the Pomodoro's start time.
#[derive(Debug, Default, Clone)]
pub struct ListQuery {
    pub since: Option<Timestamp>,
    pub until: Option<Timestamp>,
    pub limit: Option<u32>,
}

/// Result of [`Database::update_pomodoro`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateOutcome {
    Updated,
    NotFound,
    /// The update would leave the start time at or after the end time.
    InvalidRange,
}

/// Result of [`Database::add_pomodoro`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddOutcome {
    Added(Pomodoro),
    /// A Pomodoro with the same public ID is already recorded.
    DuplicateId,
}

/// Formats `ts` like the timestamps stored in the database so that text
/// comparison is chronological.
fn to_stored(ts: Timestamp) -> String {
    ts.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

pub struct Database {
    conn: Connection,
}

impl Database {
    /// Opens the database at `$HOME/.naked-time/data.db` (the user profile
    /// directory on Windows), creating the directory and schema if needed.
    pub fn open_default() -> Result<Self, Box<dyn Error>> {
        let home = std::env::home_dir().ok_or_else(|| fl!("error-no-home-dir"))?;
        let dir = home.join(".naked-time");
        fs::create_dir_all(&dir)?;
        Ok(Self::open(&dir.join("data.db"))?)
    }

    /// Opens the database at `path` and brings its schema up to date.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        // Returns the new mode as a row, so it can't go through `execute`.
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    /// Records a new Pomodoro starting now and returns its row id.
    pub fn start_pomodoro(&self) -> rusqlite::Result<i64> {
        self.conn.execute(
            &format!("INSERT INTO pomodoros (public_id, start_time) VALUES (?1, {NOW})"),
            [Uuid::now_v7().to_string()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Records a completed Pomodoro with the given public ID and times.
    /// Nothing is recorded if the public ID is already in use.
    pub fn add_pomodoro(
        &self,
        public_id: &Uuid,
        start: Timestamp,
        end: Timestamp,
    ) -> rusqlite::Result<AddOutcome> {
        let pomodoro = Pomodoro {
            public_id: public_id.to_string(),
            start_time: to_stored(start),
            end_time: Some(to_stored(end)),
        };
        let inserted = self.conn.execute(
            "INSERT INTO pomodoros (public_id, start_time, end_time) VALUES (?1, ?2, ?3)",
            rusqlite::params![pomodoro.public_id, pomodoro.start_time, pomodoro.end_time],
        );
        match inserted {
            Ok(_) => Ok(AddOutcome::Added(pomodoro)),
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                Ok(AddOutcome::DuplicateId)
            }
            Err(e) => Err(e),
        }
    }

    /// Returns Pomodoros matching `query`, most recent first.
    pub fn list_pomodoros(&self, query: &ListQuery) -> rusqlite::Result<Vec<Pomodoro>> {
        let mut stmt = self.conn.prepare(
            "SELECT public_id, start_time, end_time FROM pomodoros
             WHERE (?1 IS NULL OR start_time >= ?1) AND (?2 IS NULL OR start_time < ?2)
             ORDER BY start_time DESC, id DESC
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(
            rusqlite::params![
                query.since.map(to_stored),
                query.until.map(to_stored),
                query.limit.map_or(-1, i64::from),
            ],
            |r| {
                Ok(Pomodoro {
                    public_id: r.get(0)?,
                    start_time: r.get(1)?,
                    end_time: r.get(2)?,
                })
            },
        )?;
        rows.collect()
    }

    /// Deletes the Pomodoro with the public ID `public_id`. Returns whether a
    /// Pomodoro was deleted; an unknown ID is not an error.
    pub fn delete_pomodoro(&self, public_id: &Uuid) -> rusqlite::Result<bool> {
        let deleted = self.conn.execute(
            "DELETE FROM pomodoros WHERE public_id = ?1",
            [public_id.to_string()],
        )?;
        Ok(deleted > 0)
    }

    /// Changes the start and/or end time of the Pomodoro with the public ID
    /// `public_id`. A time left as `None` keeps its stored value. Nothing is
    /// changed if the Pomodoro does not exist or the resulting start time is not
    /// earlier than its end time.
    pub fn update_pomodoro(
        &self,
        public_id: &Uuid,
        start: Option<Timestamp>,
        end: Option<Timestamp>,
    ) -> rusqlite::Result<UpdateOutcome> {
        let tx = self.conn.unchecked_transaction()?;
        let id = public_id.to_string();
        let stored: Option<(String, Option<String>)> = tx
            .query_row(
                "SELECT start_time, end_time FROM pomodoros WHERE public_id = ?1",
                [&id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((old_start, old_end)) = stored else {
            return Ok(UpdateOutcome::NotFound);
        };
        let new_start = start.map_or(old_start, to_stored);
        let new_end = end.map(to_stored).or(old_end);
        if new_end.as_ref().is_some_and(|e| new_start >= *e) {
            return Ok(UpdateOutcome::InvalidRange);
        }
        tx.execute(
            "UPDATE pomodoros SET start_time = ?2, end_time = ?3 WHERE public_id = ?1",
            rusqlite::params![id, new_start, new_end],
        )?;
        tx.commit()?;
        Ok(UpdateOutcome::Updated)
    }

    /// Records that the Pomodoro `id` finished now.
    pub fn complete_pomodoro(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute(
            &format!("UPDATE pomodoros SET end_time = {NOW} WHERE id = ?1"),
            [id],
        )?;
        Ok(())
    }
}

fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.execute_batch(&format!("PRAGMA user_version = {}", index + 1))?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory() -> Database {
        Database::open(Path::new(":memory:")).unwrap()
    }

    fn row(db: &Database, id: i64) -> (String, String, Option<String>) {
        db.conn
            .query_row(
                "SELECT public_id, start_time, end_time FROM pomodoros WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap()
    }

    fn is_timestamp(s: &str) -> bool {
        // 2026-11-21T14:03:07.123Z
        let b = s.as_bytes();
        b.len() == 24
            && b[23] == b'Z'
            && b[10] == b'T'
            && b[19] == b'.'
            && [4, 7].iter().all(|&i| b[i] == b'-')
            && [13, 16].iter().all(|&i| b[i] == b':')
            && b.iter()
                .enumerate()
                .all(|(i, c)| [4, 7, 10, 13, 16, 19, 23].contains(&i) || c.is_ascii_digit())
    }

    #[test]
    fn migrations_set_user_version_and_are_idempotent() {
        let path = std::env::temp_dir().join(format!("naked-time-test-{}.db", Uuid::now_v7()));
        {
            let db = Database::open(&path).unwrap();
            db.start_pomodoro().unwrap();
        }
        let db = Database::open(&path).unwrap();
        let version: i64 = db
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, MIGRATIONS.len() as i64);
        let count: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM pomodoros", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
        drop(db);
        for suffix in ["", "-wal", "-shm"] {
            let _ = fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    #[test]
    fn start_pomodoro_records_start_only() {
        let db = memory();
        let id = db.start_pomodoro().unwrap();
        let (public_id, start, end) = row(&db, id);
        assert_eq!(Uuid::parse_str(&public_id).unwrap().get_version_num(), 7);
        assert!(is_timestamp(&start), "bad timestamp: {start}");
        assert_eq!(end, None);
    }

    #[test]
    fn complete_pomodoro_sets_end_time() {
        let db = memory();
        let id = db.start_pomodoro().unwrap();
        db.complete_pomodoro(id).unwrap();
        let (_, start, end) = row(&db, id);
        let end = end.expect("end_time should be set");
        assert!(is_timestamp(&end), "bad timestamp: {end}");
        assert!(end >= start);
    }

    fn public_id(db: &Database, id: i64) -> Uuid {
        Uuid::parse_str(&row(db, id).0).unwrap()
    }

    #[test]
    fn delete_pomodoro_removes_only_the_match() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let b = db.start_pomodoro().unwrap();
        assert!(db.delete_pomodoro(&public_id(&db, a)).unwrap());
        let remaining: Vec<i64> = db
            .conn
            .prepare("SELECT id FROM pomodoros")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(remaining, [b]);
    }

    #[test]
    fn delete_pomodoro_with_unknown_id_is_a_no_op() {
        let db = memory();
        db.start_pomodoro().unwrap();
        assert!(!db.delete_pomodoro(&Uuid::now_v7()).unwrap());
        let count: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM pomodoros", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    fn ts(s: &str) -> Timestamp {
        s.parse().unwrap()
    }

    #[test]
    fn update_changes_start_end_or_both() {
        let db = memory();
        let id = db.start_pomodoro().unwrap();
        let pid = public_id(&db, id);
        let out = db
            .update_pomodoro(&pid, Some(ts("2026-12-01T09:00:00Z")), None)
            .unwrap();
        assert_eq!(out, UpdateOutcome::Updated);
        let (_, start, end) = row(&db, id);
        assert_eq!(start, "2026-12-01T09:00:00.000Z");
        assert_eq!(end, None);

        db.update_pomodoro(&pid, None, Some(ts("2026-12-01T09:25:00Z")))
            .unwrap();
        let (_, start, end) = row(&db, id);
        assert_eq!(start, "2026-12-01T09:00:00.000Z");
        assert_eq!(end.as_deref(), Some("2026-12-01T09:25:00.000Z"));
        assert!(is_timestamp(end.as_deref().unwrap()));

        db.update_pomodoro(
            &pid,
            Some(ts("2026-12-01T10:00:00Z")),
            Some(ts("2026-12-01T10:25:00Z")),
        )
        .unwrap();
        let (_, start, end) = row(&db, id);
        assert_eq!(start, "2026-12-01T10:00:00.000Z");
        assert_eq!(end.as_deref(), Some("2026-12-01T10:25:00.000Z"));
    }

    #[test]
    fn update_unknown_id_is_not_found() {
        let db = memory();
        let out = db
            .update_pomodoro(&Uuid::now_v7(), Some(ts("2026-12-01T09:00:00Z")), None)
            .unwrap();
        assert_eq!(out, UpdateOutcome::NotFound);
    }

    #[test]
    fn update_rejects_start_not_before_end_and_changes_nothing() {
        let db = memory();
        insert(
            &db,
            "2026-12-01T09:00:00.000Z",
            Some("2026-12-01T09:25:00.000Z"),
        );
        let pid = public_id(&db, 1);
        let before = row(&db, 1);
        for (s, e) in [
            (Some("2026-12-01T09:25:00Z"), None),
            (Some("2026-12-01T09:30:00Z"), None),
            (None, Some("2026-12-01T09:00:00Z")),
            (None, Some("2026-12-01T08:00:00Z")),
            (Some("2026-12-01T11:00:00Z"), Some("2026-12-01T10:00:00Z")),
        ] {
            let out = db.update_pomodoro(&pid, s.map(ts), e.map(ts)).unwrap();
            assert_eq!(out, UpdateOutcome::InvalidRange);
            assert_eq!(row(&db, 1), before);
        }
    }

    #[test]
    fn add_records_a_completed_pomodoro() {
        let db = memory();
        let pid = Uuid::now_v7();
        let out = db
            .add_pomodoro(
                &pid,
                "2026-12-01T09:00:00Z".parse().unwrap(),
                "2026-12-01T09:25:00Z".parse().unwrap(),
            )
            .unwrap();
        let AddOutcome::Added(p) = out else {
            panic!("expected Added, got {out:?}");
        };
        assert_eq!(p.public_id, pid.to_string());
        assert_eq!(p.start_time, "2026-12-01T09:00:00.000Z");
        assert_eq!(p.end_time.as_deref(), Some("2026-12-01T09:25:00.000Z"));
        assert!(p.is_completed());
        let (stored_id, start, end) = row(&db, 1);
        assert_eq!(stored_id, p.public_id);
        assert_eq!(start, p.start_time);
        assert_eq!(end, p.end_time);
    }

    #[test]
    fn add_with_duplicate_id_records_nothing() {
        let db = memory();
        let pid = Uuid::now_v7();
        let (s, e): (Timestamp, Timestamp) = (
            "2026-12-01T09:00:00Z".parse().unwrap(),
            "2026-12-01T09:25:00Z".parse().unwrap(),
        );
        assert!(matches!(
            db.add_pomodoro(&pid, s, e).unwrap(),
            AddOutcome::Added(_)
        ));
        assert_eq!(
            db.add_pomodoro(&pid, s, e).unwrap(),
            AddOutcome::DuplicateId
        );
        let count: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM pomodoros", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn pomodoros_get_increasing_ids_and_distinct_public_ids() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let b = db.start_pomodoro().unwrap();
        assert!(b > a);
        assert_ne!(row(&db, a).0, row(&db, b).0);
    }

    fn insert(db: &Database, start: &str, end: Option<&str>) {
        db.conn
            .execute(
                "INSERT INTO pomodoros (public_id, start_time, end_time) VALUES (?1, ?2, ?3)",
                rusqlite::params![Uuid::now_v7().to_string(), start, end],
            )
            .unwrap();
    }

    fn starts(list: Vec<Pomodoro>) -> Vec<String> {
        list.into_iter().map(|p| p.start_time).collect()
    }

    fn seeded() -> Database {
        let db = memory();
        insert(
            &db,
            "2026-12-01T09:00:00.000Z",
            Some("2026-12-01T09:25:00.000Z"),
        );
        insert(&db, "2026-12-03T09:00:00.000Z", None);
        insert(
            &db,
            "2026-12-02T09:00:00.000Z",
            Some("2026-12-02T09:25:00.000Z"),
        );
        db
    }

    #[test]
    fn list_is_newest_first_and_keeps_incomplete() {
        let list = seeded().list_pomodoros(&ListQuery::default()).unwrap();
        assert_eq!(
            starts(list.clone()),
            [
                "2026-12-03T09:00:00.000Z",
                "2026-12-02T09:00:00.000Z",
                "2026-12-01T09:00:00.000Z"
            ]
        );
        assert!(!list[0].is_completed());
        assert!(list[1].is_completed());
    }

    #[test]
    fn list_honours_limit() {
        let q = ListQuery {
            limit: Some(2),
            ..Default::default()
        };
        let list = seeded().list_pomodoros(&q).unwrap();
        assert_eq!(
            starts(list),
            ["2026-12-03T09:00:00.000Z", "2026-12-02T09:00:00.000Z"]
        );
    }

    #[test]
    fn list_since_is_inclusive_and_until_is_exclusive() {
        let db = seeded();
        let t = |s: &str| Some(s.parse::<Timestamp>().unwrap());
        let q = ListQuery {
            since: t("2026-12-02T09:00:00Z"),
            until: t("2026-12-03T09:00:00Z"),
            limit: None,
        };
        assert_eq!(
            starts(db.list_pomodoros(&q).unwrap()),
            ["2026-12-02T09:00:00.000Z"]
        );
        let q = ListQuery {
            since: t("2026-12-02T09:00:00.001Z"),
            ..Default::default()
        };
        assert_eq!(
            starts(db.list_pomodoros(&q).unwrap()),
            ["2026-12-03T09:00:00.000Z"]
        );
    }
}
