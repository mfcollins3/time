// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

//! Persistence for Pomodoros in a local SQLite database.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::{SignedDuration, Timestamp};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::commands::pomodoro::POMODORO_SECONDS;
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
    // 3: Soft delete. `deleted_at` is NULL for a live Pomodoro and the time of
    // deletion otherwise. Deleted rows are kept until `pomodoro purge` removes them.
    "ALTER TABLE pomodoros ADD COLUMN deleted_at TEXT",
    // 4: The length the Pomodoro timer was started with, in seconds. NULL means
    // none was recorded, as for added Pomodoros and those the CLI starts.
    "ALTER TABLE pomodoros ADD COLUMN planned_seconds INTEGER",
];

/// A recorded Pomodoro. Times are the stored UTC ISO-8601 text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pomodoro {
    pub public_id: String,
    pub start_time: String,
    /// `None` if the Pomodoro was cancelled or the program was terminated.
    pub end_time: Option<String>,
    /// When the Pomodoro was soft deleted; `None` for a live Pomodoro.
    pub deleted_at: Option<String>,
}

impl Pomodoro {
    pub fn is_completed(&self) -> bool {
        self.end_time.is_some()
    }
}

/// Filters for [`Database::list_pomodoros`]. `since` is inclusive and `until`
/// is exclusive; both compare against the Pomodoro's start time. `after`
/// resumes a listing just past the last Pomodoro of a previous page. A query
/// lists the live Pomodoros, or only the soft-deleted ones if `deleted` is set.
#[derive(Debug, Default, Clone)]
pub struct ListQuery {
    pub since: Option<Timestamp>,
    pub until: Option<Timestamp>,
    pub limit: Option<u32>,
    pub after: Option<PageCursor>,
    pub deleted: bool,
}

/// Which soft-deleted Pomodoros [`Database::purge_pomodoros`] removes. A live
/// Pomodoro is never purged, whatever the filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PurgeFilter {
    /// Every deleted Pomodoro.
    All,
    /// The deleted Pomodoros with these public IDs.
    Ids(Vec<Uuid>),
    /// The Pomodoros deleted strictly before this time.
    DeletedBefore(Timestamp),
}

/// The cursor text was not produced by [`PageCursor::encode`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidCursor;

/// Where the next page of a listing starts. Listings are ordered by start time
/// and then row id, both descending, so the last row of a page identifies the
/// position exactly, even when start times tie.
///
/// The text form is base64url (no padding) of this struct as compact JSON. It
/// is versioned so the shape can change later, and it records the filters it
/// was issued for so that paging cannot silently mix two different queries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageCursor {
    #[serde(rename = "v")]
    version: u8,
    /// Stored start time of the last Pomodoro on the page.
    #[serde(rename = "s")]
    start_time: String,
    /// Row id of the last Pomodoro on the page; breaks ties on start time.
    #[serde(rename = "r")]
    row_id: i64,
    /// The `since` filter the cursor was issued for.
    #[serde(rename = "f", default, skip_serializing_if = "Option::is_none")]
    since: Option<String>,
    /// The `until` filter the cursor was issued for.
    #[serde(rename = "u", default, skip_serializing_if = "Option::is_none")]
    until: Option<String>,
    /// Whether the cursor was issued for a listing of deleted Pomodoros.
    #[serde(rename = "d", default, skip_serializing_if = "std::ops::Not::not")]
    deleted: bool,
}

impl PageCursor {
    const VERSION: u8 = 1;

    pub fn encode(&self) -> String {
        let json = serde_json::to_vec(self).expect("a cursor always serializes");
        URL_SAFE_NO_PAD.encode(json)
    }

    pub fn decode(text: &str) -> Result<Self, InvalidCursor> {
        let bytes = URL_SAFE_NO_PAD.decode(text).map_err(|_| InvalidCursor)?;
        let cursor: Self = serde_json::from_slice(&bytes).map_err(|_| InvalidCursor)?;
        if cursor.version != Self::VERSION || cursor.start_time.parse::<Timestamp>().is_err() {
            return Err(InvalidCursor);
        }
        Ok(cursor)
    }

    /// Whether the cursor was issued for a listing with these filters.
    pub fn matches(
        &self,
        since: Option<Timestamp>,
        until: Option<Timestamp>,
        deleted: bool,
    ) -> bool {
        self.since == since.map(to_stored)
            && self.until == until.map(to_stored)
            && self.deleted == deleted
    }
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

/// Result of [`Database::finish_pomodoro`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinishOutcome {
    /// The Pomodoro now has an end time.
    Finished(Pomodoro),
    /// No live Pomodoro has that public ID.
    NotFound,
    /// The Pomodoro already has an end time, which is left unchanged.
    AlreadyFinished,
    /// The Pomodoro, whose planned length this is, has not run long enough.
    TooEarly(SignedDuration),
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

    /// Records a new Pomodoro of `length`, in whole seconds, starting now and
    /// returns it.
    pub fn begin_pomodoro(&self, length: SignedDuration) -> rusqlite::Result<Pomodoro> {
        self.conn.execute(
            &format!(
                "INSERT INTO pomodoros (public_id, start_time, planned_seconds)
                 VALUES (?1, {NOW}, ?2)"
            ),
            rusqlite::params![Uuid::now_v7().to_string(), length.as_secs()],
        )?;
        self.get_pomodoro_by_row_id(self.conn.last_insert_rowid())
    }

    /// Returns the Pomodoro with the row id returned by
    /// [`Database::start_pomodoro`], whether or not it has been deleted, so a
    /// running Pomodoro can still be reported if it was deleted meanwhile.
    pub fn get_pomodoro_by_row_id(&self, id: i64) -> rusqlite::Result<Pomodoro> {
        self.conn.query_row(
            "SELECT public_id, start_time, end_time, deleted_at FROM pomodoros WHERE id = ?1",
            [id],
            |r| {
                Ok(Pomodoro {
                    public_id: r.get(0)?,
                    start_time: r.get(1)?,
                    end_time: r.get(2)?,
                    deleted_at: r.get(3)?,
                })
            },
        )
    }

    /// Ends the unfinished Pomodoro `public_id` at `now`, provided that its
    /// planned length, less `slack`, has passed since it started. A Pomodoro
    /// with no planned length is held to [`POMODORO_SECONDS`]. One that is
    /// unknown, deleted, or already finished is left unchanged.
    pub fn finish_pomodoro(
        &self,
        public_id: &Uuid,
        now: Timestamp,
        slack: SignedDuration,
    ) -> rusqlite::Result<FinishOutcome> {
        let Some(pomodoro) = self.get_pomodoro(public_id)? else {
            return Ok(FinishOutcome::NotFound);
        };
        if pomodoro.is_completed() {
            return Ok(FinishOutcome::AlreadyFinished);
        }
        let start: Timestamp = pomodoro.start_time.parse().map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(e))
        })?;
        let planned: Option<i64> = self.conn.query_row(
            "SELECT planned_seconds FROM pomodoros WHERE public_id = ?1",
            [public_id.to_string()],
            |r| r.get(0),
        )?;
        let length = SignedDuration::from_secs(planned.unwrap_or(POMODORO_SECONDS as i64));
        if now.duration_since(start) < length - slack {
            return Ok(FinishOutcome::TooEarly(length));
        }
        let end = to_stored(now);
        self.conn.execute(
            "UPDATE pomodoros SET end_time = ?1
             WHERE public_id = ?2 AND end_time IS NULL AND deleted_at IS NULL",
            [&end, &public_id.to_string()],
        )?;
        Ok(FinishOutcome::Finished(Pomodoro {
            end_time: Some(end),
            ..pomodoro
        }))
    }

    /// Moves the start time of a Pomodoro, so tests can finish one without
    /// waiting for a whole Pomodoro to pass.
    #[cfg(test)]
    pub(crate) fn backdate_start(&self, public_id: &Uuid, start: Timestamp) {
        self.conn
            .execute(
                "UPDATE pomodoros SET start_time = ?1 WHERE public_id = ?2",
                [to_stored(start), public_id.to_string()],
            )
            .unwrap();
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
            deleted_at: None,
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

    /// Returns the Pomodoros matching `query` (live, or only deleted if
    /// `query.deleted`), most recent first, paired with their row ids. Fetches at most `limit` rows (all if negative).
    fn select_pomodoros(
        &self,
        query: &ListQuery,
        limit: i64,
    ) -> rusqlite::Result<Vec<(i64, Pomodoro)>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, public_id, start_time, end_time, deleted_at FROM pomodoros
             WHERE (deleted_at IS NOT NULL) = ?6
               AND (?1 IS NULL OR start_time >= ?1) AND (?2 IS NULL OR start_time < ?2)
               AND (?4 IS NULL OR start_time < ?4 OR (start_time = ?4 AND id < ?5))
             ORDER BY start_time DESC, id DESC
             LIMIT ?3",
        )?;
        let after = query.after.as_ref();
        let rows = stmt.query_map(
            rusqlite::params![
                query.since.map(to_stored),
                query.until.map(to_stored),
                limit,
                after.map(|c| c.start_time.as_str()),
                after.map(|c| c.row_id),
                query.deleted,
            ],
            |r| {
                Ok((
                    r.get(0)?,
                    Pomodoro {
                        public_id: r.get(1)?,
                        start_time: r.get(2)?,
                        end_time: r.get(3)?,
                        deleted_at: r.get(4)?,
                    },
                ))
            },
        )?;
        rows.collect()
    }

    /// Returns the Pomodoros matching `query`, most recent first. These are the
    /// live ones, or only the deleted ones if `query.deleted`.
    pub fn list_pomodoros(&self, query: &ListQuery) -> rusqlite::Result<Vec<Pomodoro>> {
        let limit = query.limit.map_or(-1, i64::from);
        Ok(self
            .select_pomodoros(query, limit)?
            .into_iter()
            .map(|(_, pomodoro)| pomodoro)
            .collect())
    }

    /// Like [`Self::list_pomodoros`], but also returns the cursor for the next
    /// page, or `None` when this page is the last. Without a `limit` there is
    /// only one page.
    pub fn list_pomodoros_page(
        &self,
        query: &ListQuery,
    ) -> rusqlite::Result<(Vec<Pomodoro>, Option<PageCursor>)> {
        let Some(limit) = query.limit else {
            return Ok((self.list_pomodoros(query)?, None));
        };
        // Fetch one extra row to learn whether another page exists.
        let mut rows = self.select_pomodoros(query, i64::from(limit) + 1)?;
        let has_more = rows.len() > limit as usize;
        rows.truncate(limit as usize);
        let next = match rows.last() {
            Some((row_id, last)) if has_more => Some(PageCursor {
                version: PageCursor::VERSION,
                start_time: last.start_time.clone(),
                row_id: *row_id,
                since: query.since.map(to_stored),
                until: query.until.map(to_stored),
                deleted: query.deleted,
            }),
            _ => None,
        };
        Ok((rows.into_iter().map(|(_, p)| p).collect(), next))
    }

    /// Returns the live Pomodoro with the public ID `public_id`, if any.
    pub fn get_pomodoro(&self, public_id: &Uuid) -> rusqlite::Result<Option<Pomodoro>> {
        self.conn
            .query_row(
                "SELECT public_id, start_time, end_time, deleted_at FROM pomodoros
                 WHERE public_id = ?1 AND deleted_at IS NULL",
                [public_id.to_string()],
                |r| {
                    Ok(Pomodoro {
                        public_id: r.get(0)?,
                        start_time: r.get(1)?,
                        end_time: r.get(2)?,
                        deleted_at: r.get(3)?,
                    })
                },
            )
            .optional()
    }

    /// Soft deletes the Pomodoro with the public ID `public_id`: the row is kept
    /// and marked with the deletion time. Returns whether a Pomodoro was
    /// deleted; an unknown or already deleted ID is not an error.
    pub fn delete_pomodoro(&self, public_id: &Uuid) -> rusqlite::Result<bool> {
        let deleted = self.conn.execute(
            &format!(
                "UPDATE pomodoros SET deleted_at = {NOW}
                 WHERE public_id = ?1 AND deleted_at IS NULL"
            ),
            [public_id.to_string()],
        )?;
        Ok(deleted > 0)
    }

    /// Restores the soft deleted Pomodoro with the public ID `public_id` by
    /// clearing its deletion time. Returns whether a Pomodoro was restored; an
    /// unknown or not deleted ID is not an error.
    pub fn restore_pomodoro(&self, public_id: &Uuid) -> rusqlite::Result<bool> {
        let restored = self.conn.execute(
            "UPDATE pomodoros SET deleted_at = NULL
             WHERE public_id = ?1 AND deleted_at IS NOT NULL",
            [public_id.to_string()],
        )?;
        Ok(restored > 0)
    }

    /// Permanently removes the soft deleted Pomodoros matching `filter` and
    /// returns how many were removed. Live Pomodoros are never removed, and an
    /// unknown or live ID is skipped rather than being an error. This cannot be
    /// undone: a purged Pomodoro can no longer be restored.
    pub fn purge_pomodoros(&self, filter: &PurgeFilter) -> rusqlite::Result<usize> {
        match filter {
            PurgeFilter::All => self
                .conn
                .execute("DELETE FROM pomodoros WHERE deleted_at IS NOT NULL", []),
            PurgeFilter::DeletedBefore(cutoff) => self.conn.execute(
                "DELETE FROM pomodoros WHERE deleted_at IS NOT NULL AND deleted_at < ?1",
                [to_stored(*cutoff)],
            ),
            PurgeFilter::Ids(ids) => {
                let tx = self.conn.unchecked_transaction()?;
                let mut purged = 0;
                for id in ids {
                    purged += tx.execute(
                        "DELETE FROM pomodoros WHERE public_id = ?1 AND deleted_at IS NOT NULL",
                        [id.to_string()],
                    )?;
                }
                tx.commit()?;
                Ok(purged)
            }
        }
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
                "SELECT start_time, end_time FROM pomodoros
                 WHERE public_id = ?1 AND deleted_at IS NULL",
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

    const LENGTH: SignedDuration = SignedDuration::from_secs(1500);
    const NO_SLACK: SignedDuration = SignedDuration::ZERO;

    /// Begins a Pomodoro of `seconds` and returns its ID and start time.
    fn begun(db: &Database, seconds: i64) -> (Uuid, Timestamp) {
        let pomodoro = db
            .begin_pomodoro(SignedDuration::from_secs(seconds))
            .unwrap();
        (
            pomodoro.public_id.parse().unwrap(),
            pomodoro.start_time.parse().unwrap(),
        )
    }

    #[test]
    fn begin_pomodoro_records_an_unfinished_pomodoro() {
        let db = memory();
        let pomodoro = db.begin_pomodoro(LENGTH).unwrap();
        assert!(!pomodoro.is_completed());
        assert!(is_timestamp(&pomodoro.start_time));
        assert!(Uuid::parse_str(&pomodoro.public_id).is_ok());
        assert_eq!(
            db.get_pomodoro(&pomodoro.public_id.parse().unwrap())
                .unwrap(),
            Some(pomodoro)
        );
    }

    #[test]
    fn finish_pomodoro_completes_it_once_enough_time_has_passed() {
        let db = memory();
        let pomodoro = db.begin_pomodoro(LENGTH).unwrap();
        let id: Uuid = pomodoro.public_id.parse().unwrap();
        let start: Timestamp = pomodoro.start_time.parse().unwrap();
        let now = start + LENGTH;

        let outcome = db.finish_pomodoro(&id, now, NO_SLACK).unwrap();

        let FinishOutcome::Finished(finished) = outcome else {
            panic!("expected Finished, got {outcome:?}");
        };
        assert_eq!(finished.public_id, pomodoro.public_id);
        assert_eq!(finished.end_time, Some(to_stored(now)));
        assert_eq!(db.get_pomodoro(&id).unwrap(), Some(finished));
    }

    #[test]
    fn finish_pomodoro_records_the_given_time_when_later_than_the_minimum() {
        let db = memory();
        let pomodoro = db.begin_pomodoro(LENGTH).unwrap();
        let id: Uuid = pomodoro.public_id.parse().unwrap();
        let start: Timestamp = pomodoro.start_time.parse().unwrap();
        let now = start + LENGTH + SignedDuration::from_secs(90);

        let FinishOutcome::Finished(finished) = db.finish_pomodoro(&id, now, NO_SLACK).unwrap()
        else {
            panic!("expected Finished");
        };
        assert_eq!(finished.end_time, Some(to_stored(now)));
    }

    #[test]
    fn finish_pomodoro_is_too_early_one_millisecond_before_the_minimum() {
        let db = memory();
        let pomodoro = db.begin_pomodoro(LENGTH).unwrap();
        let id: Uuid = pomodoro.public_id.parse().unwrap();
        let start: Timestamp = pomodoro.start_time.parse().unwrap();
        let now = start + LENGTH - SignedDuration::from_millis(1);

        assert_eq!(
            db.finish_pomodoro(&id, now, NO_SLACK).unwrap(),
            FinishOutcome::TooEarly(LENGTH)
        );
        assert!(!db.get_pomodoro(&id).unwrap().unwrap().is_completed());
    }

    #[test]
    fn finish_pomodoro_twice_reports_already_finished_and_keeps_the_first_end() {
        let db = memory();
        let pomodoro = db.begin_pomodoro(LENGTH).unwrap();
        let id: Uuid = pomodoro.public_id.parse().unwrap();
        let start: Timestamp = pomodoro.start_time.parse().unwrap();
        let first = start + LENGTH;
        db.finish_pomodoro(&id, first, NO_SLACK).unwrap();

        let second = db
            .finish_pomodoro(&id, first + SignedDuration::from_secs(60), NO_SLACK)
            .unwrap();

        assert_eq!(second, FinishOutcome::AlreadyFinished);
        assert_eq!(
            db.get_pomodoro(&id).unwrap().unwrap().end_time,
            Some(to_stored(first))
        );
    }

    #[test]
    fn finish_pomodoro_with_an_unknown_id_is_not_found() {
        let db = memory();
        let outcome = db
            .finish_pomodoro(&Uuid::now_v7(), Timestamp::now(), NO_SLACK)
            .unwrap();
        assert_eq!(outcome, FinishOutcome::NotFound);
    }

    #[test]
    fn finish_pomodoro_on_a_deleted_pomodoro_is_not_found() {
        let db = memory();
        let pomodoro = db.begin_pomodoro(LENGTH).unwrap();
        let id: Uuid = pomodoro.public_id.parse().unwrap();
        let long_ago: Timestamp = "2020-01-01T00:00:00Z".parse().unwrap();
        db.backdate_start(&id, long_ago);
        db.delete_pomodoro(&id).unwrap();

        let outcome = db.finish_pomodoro(&id, Timestamp::now(), NO_SLACK).unwrap();

        assert_eq!(outcome, FinishOutcome::NotFound);
    }

    #[test]
    fn finish_pomodoro_works_for_a_backdated_start() {
        let db = memory();
        let pomodoro = db.begin_pomodoro(LENGTH).unwrap();
        let id: Uuid = pomodoro.public_id.parse().unwrap();
        let now = Timestamp::now();
        db.backdate_start(&id, now - LENGTH);

        assert!(matches!(
            db.finish_pomodoro(&id, now, NO_SLACK).unwrap(),
            FinishOutcome::Finished(_)
        ));
    }

    #[test]
    fn finish_pomodoro_holds_each_pomodoro_to_its_own_length() {
        for seconds in [60, 3000] {
            let db = memory();
            let (id, start) = begun(&db, seconds);
            let length = SignedDuration::from_secs(seconds);
            let early = start + length - SignedDuration::from_millis(1);

            assert_eq!(
                db.finish_pomodoro(&id, early, NO_SLACK).unwrap(),
                FinishOutcome::TooEarly(length)
            );
            assert!(matches!(
                db.finish_pomodoro(&id, start + length, NO_SLACK).unwrap(),
                FinishOutcome::Finished(_)
            ));
        }
    }

    #[test]
    fn finish_pomodoro_allows_the_slack_before_the_length() {
        let db = memory();
        let (id, start) = begun(&db, 60);
        let slack = SignedDuration::from_secs(5);

        assert!(matches!(
            db.finish_pomodoro(&id, start + SignedDuration::from_secs(55), slack)
                .unwrap(),
            FinishOutcome::Finished(_)
        ));
    }

    #[test]
    fn finish_pomodoro_without_a_recorded_length_requires_the_default() {
        let db = memory();
        let row = db.start_pomodoro().unwrap();
        let pomodoro = db.get_pomodoro_by_row_id(row).unwrap();
        let id: Uuid = pomodoro.public_id.parse().unwrap();
        let start: Timestamp = pomodoro.start_time.parse().unwrap();
        let early = start + LENGTH - SignedDuration::from_millis(1);

        assert_eq!(
            db.finish_pomodoro(&id, early, NO_SLACK).unwrap(),
            FinishOutcome::TooEarly(LENGTH)
        );
        assert!(matches!(
            db.finish_pomodoro(&id, start + LENGTH, NO_SLACK).unwrap(),
            FinishOutcome::Finished(_)
        ));
    }

    #[test]
    fn migrating_a_version_3_database_keeps_its_rows() {
        let path = std::env::temp_dir().join(format!("naked-time-test-{}.db", Uuid::now_v7()));
        let id = Uuid::now_v7();
        {
            let conn = Connection::open(&path).unwrap();
            for sql in &MIGRATIONS[..3] {
                conn.execute_batch(sql).unwrap();
            }
            conn.execute_batch("PRAGMA user_version = 3").unwrap();
            conn.execute(
                "INSERT INTO pomodoros (public_id, start_time) VALUES (?1, ?2)",
                [id.to_string(), "2026-12-01T09:00:00.000Z".to_string()],
            )
            .unwrap();
        }

        let db = Database::open(&path).unwrap();

        assert!(matches!(
            db.finish_pomodoro(&id, Timestamp::now(), NO_SLACK).unwrap(),
            FinishOutcome::Finished(_)
        ));
        drop(db);
        for suffix in ["", "-wal", "-shm"] {
            let _ = fs::remove_file(format!("{}{suffix}", path.display()));
        }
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
        assert_eq!(version, 4);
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

    #[test]
    fn get_pomodoro_by_row_id_returns_the_recorded_pomodoro() {
        let db = memory();
        let id = db.start_pomodoro().unwrap();
        let started = db.get_pomodoro_by_row_id(id).unwrap();
        assert_eq!(started.public_id, row(&db, id).0);
        assert_eq!(started.end_time, None);
        assert_eq!(started.deleted_at, None);
        db.complete_pomodoro(id).unwrap();
        assert!(db.get_pomodoro_by_row_id(id).unwrap().is_completed());
    }

    #[test]
    fn get_pomodoro_by_row_id_fails_for_an_unknown_row() {
        assert!(memory().get_pomodoro_by_row_id(1).is_err());
    }

    fn public_id(db: &Database, id: i64) -> Uuid {
        Uuid::parse_str(&row(db, id).0).unwrap()
    }

    fn deleted_at(db: &Database, id: i64) -> Option<String> {
        db.conn
            .query_row(
                "SELECT deleted_at FROM pomodoros WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .unwrap()
    }

    #[test]
    fn delete_pomodoro_soft_deletes_only_the_match() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let b = db.start_pomodoro().unwrap();
        let pid = public_id(&db, a);
        assert!(db.delete_pomodoro(&pid).unwrap());

        // The row is kept and marked, the other row is untouched.
        let stamp = deleted_at(&db, a).expect("deleted_at should be set");
        assert!(is_timestamp(&stamp), "bad timestamp: {stamp}");
        assert_eq!(deleted_at(&db, b), None);

        // The deleted row is hidden everywhere.
        let listed = db.list_pomodoros(&ListQuery::default()).unwrap();
        assert_eq!(
            listed.into_iter().map(|p| p.public_id).collect::<Vec<_>>(),
            [public_id(&db, b).to_string()]
        );
        assert_eq!(db.get_pomodoro(&pid).unwrap(), None);
        assert_eq!(
            db.update_pomodoro(&pid, Some(ts("2026-12-01T09:00:00Z")), None)
                .unwrap(),
            UpdateOutcome::NotFound
        );
    }

    #[test]
    fn restore_pomodoro_brings_back_only_the_match() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let b = db.start_pomodoro().unwrap();
        let (pa, pb) = (public_id(&db, a), public_id(&db, b));
        db.delete_pomodoro(&pa).unwrap();
        db.delete_pomodoro(&pb).unwrap();

        assert!(db.restore_pomodoro(&pa).unwrap());
        assert_eq!(deleted_at(&db, a), None);
        assert!(deleted_at(&db, b).is_some());

        // The restored row is visible and editable again.
        assert!(db.get_pomodoro(&pa).unwrap().is_some());
        assert_eq!(db.get_pomodoro(&pb).unwrap(), None);
        assert_eq!(
            db.update_pomodoro(&pa, Some(ts("2026-12-01T09:00:00Z")), None)
                .unwrap(),
            UpdateOutcome::Updated
        );
    }

    #[test]
    fn restore_pomodoro_of_a_live_or_unknown_id_returns_false() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        assert!(!db.restore_pomodoro(&public_id(&db, a)).unwrap());
        assert!(!db.restore_pomodoro(&Uuid::now_v7()).unwrap());
        assert_eq!(deleted_at(&db, a), None);
    }

    #[test]
    fn a_pomodoro_can_be_deleted_again_after_being_restored() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let pid = public_id(&db, a);
        assert!(db.delete_pomodoro(&pid).unwrap());
        assert!(db.restore_pomodoro(&pid).unwrap());
        assert!(db.delete_pomodoro(&pid).unwrap());
        assert!(deleted_at(&db, a).is_some());
    }

    #[test]
    fn deleting_twice_keeps_the_first_timestamp_and_returns_false() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let pid = public_id(&db, a);
        assert!(db.delete_pomodoro(&pid).unwrap());
        let first = deleted_at(&db, a);
        assert!(!db.delete_pomodoro(&pid).unwrap());
        assert_eq!(deleted_at(&db, a), first);
    }

    /// Sets `deleted_at` directly so purge cutoffs are deterministic.
    fn set_deleted_at(db: &Database, id: i64, stamp: &str) {
        db.conn
            .execute(
                "UPDATE pomodoros SET deleted_at = ?2 WHERE id = ?1",
                rusqlite::params![id, stamp],
            )
            .unwrap();
    }

    fn row_count(db: &Database) -> i64 {
        db.conn
            .query_row("SELECT COUNT(*) FROM pomodoros", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn purge_all_removes_only_deleted_pomodoros() {
        let db = memory();
        let live = db.start_pomodoro().unwrap();
        let a = db.start_pomodoro().unwrap();
        let b = db.start_pomodoro().unwrap();
        db.delete_pomodoro(&public_id(&db, a)).unwrap();
        db.delete_pomodoro(&public_id(&db, b)).unwrap();

        assert_eq!(db.purge_pomodoros(&PurgeFilter::All).unwrap(), 2);
        assert_eq!(row_count(&db), 1);
        assert!(db.get_pomodoro(&public_id(&db, live)).unwrap().is_some());
        assert_eq!(db.purge_pomodoros(&PurgeFilter::All).unwrap(), 0);
    }

    #[test]
    fn purge_ids_removes_only_the_listed_deleted_pomodoros() {
        let db = memory();
        let live = db.start_pomodoro().unwrap();
        let a = db.start_pomodoro().unwrap();
        let b = db.start_pomodoro().unwrap();
        let (pl, pa, pb) = (public_id(&db, live), public_id(&db, a), public_id(&db, b));
        db.delete_pomodoro(&pa).unwrap();
        db.delete_pomodoro(&pb).unwrap();

        // A live ID and an unknown ID are skipped.
        let filter = PurgeFilter::Ids(vec![pa, pl, Uuid::now_v7()]);
        assert_eq!(db.purge_pomodoros(&filter).unwrap(), 1);
        assert_eq!(row_count(&db), 2);
        assert!(deleted_at(&db, b).is_some());
        assert!(db.get_pomodoro(&pl).unwrap().is_some());
    }

    #[test]
    fn purge_ids_ignores_duplicate_ids() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let pa = public_id(&db, a);
        db.delete_pomodoro(&pa).unwrap();
        assert_eq!(
            db.purge_pomodoros(&PurgeFilter::Ids(vec![pa, pa])).unwrap(),
            1
        );
        assert_eq!(row_count(&db), 0);
    }

    #[test]
    fn purge_with_no_ids_removes_nothing() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        db.delete_pomodoro(&public_id(&db, a)).unwrap();
        assert_eq!(db.purge_pomodoros(&PurgeFilter::Ids(vec![])).unwrap(), 0);
        assert_eq!(row_count(&db), 1);
    }

    #[test]
    fn purge_deleted_before_keeps_later_deletions_and_live_rows() {
        let db = memory();
        let live = db.start_pomodoro().unwrap();
        let old = db.start_pomodoro().unwrap();
        let at = db.start_pomodoro().unwrap();
        let new = db.start_pomodoro().unwrap();
        for id in [old, at, new] {
            db.delete_pomodoro(&public_id(&db, id)).unwrap();
        }
        set_deleted_at(&db, old, "2026-12-01T09:00:00.000Z");
        set_deleted_at(&db, at, "2026-12-02T09:00:00.000Z");
        set_deleted_at(&db, new, "2026-12-03T09:00:00.000Z");

        // The cutoff is exclusive.
        let filter = PurgeFilter::DeletedBefore(ts("2026-12-02T09:00:00Z"));
        assert_eq!(db.purge_pomodoros(&filter).unwrap(), 1);
        assert_eq!(row_count(&db), 3);
        assert!(deleted_at(&db, at).is_some());
        assert!(deleted_at(&db, new).is_some());
        assert_eq!(deleted_at(&db, live), None);
    }

    #[test]
    fn a_purged_pomodoro_is_gone_for_good() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let pid = public_id(&db, a);
        db.delete_pomodoro(&pid).unwrap();
        db.purge_pomodoros(&PurgeFilter::All).unwrap();

        assert!(!db.restore_pomodoro(&pid).unwrap());
        let listed = db
            .list_pomodoros(&ListQuery {
                deleted: true,
                ..Default::default()
            })
            .unwrap();
        assert!(listed.is_empty());
        // The public ID is free to use again.
        let out = db
            .add_pomodoro(&pid, ts("2026-12-01T09:00:00Z"), ts("2026-12-01T09:25:00Z"))
            .unwrap();
        assert!(matches!(out, AddOutcome::Added(_)));
    }

    #[test]
    fn a_soft_deleted_id_cannot_be_added_again() {
        let db = memory();
        let a = db.start_pomodoro().unwrap();
        let pid = public_id(&db, a);
        db.delete_pomodoro(&pid).unwrap();
        let out = db
            .add_pomodoro(&pid, ts("2026-12-01T09:00:00Z"), ts("2026-12-01T09:25:00Z"))
            .unwrap();
        assert_eq!(out, AddOutcome::DuplicateId);
    }

    #[test]
    fn get_pomodoro_returns_a_live_pomodoro_or_none() {
        let db = memory();
        let id = db.start_pomodoro().unwrap();
        let pid = public_id(&db, id);
        let got = db.get_pomodoro(&pid).unwrap().expect("should exist");
        assert_eq!(got.public_id, pid.to_string());
        assert_eq!(got.end_time, None);
        assert_eq!(db.get_pomodoro(&Uuid::now_v7()).unwrap(), None);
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
            ..Default::default()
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

    /// Seeds `n` live Pomodoros, newest start time last inserted first so ids
    /// and start times disagree, plus two that share a start time.
    fn seeded_for_paging(n: u32) -> Database {
        let db = memory();
        for day in (1..=n).rev() {
            insert(&db, &format!("2026-12-{day:02}T09:00:00.000Z"), None);
        }
        db
    }

    fn walk(db: &Database, query: &ListQuery) -> Vec<Vec<String>> {
        let mut query = query.clone();
        let mut pages = Vec::new();
        loop {
            let (list, next) = db.list_pomodoros_page(&query).unwrap();
            pages.push(starts(list));
            match next {
                Some(cursor) => query.after = Some(cursor),
                None => return pages,
            }
        }
    }

    fn page_query(limit: u32) -> ListQuery {
        ListQuery {
            limit: Some(limit),
            ..Default::default()
        }
    }

    #[test]
    fn paging_visits_every_pomodoro_once_in_order() {
        let db = seeded_for_paging(7);
        let pages = walk(&db, &page_query(3));
        assert_eq!(pages.iter().map(Vec::len).collect::<Vec<_>>(), [3, 3, 1]);
        let all: Vec<String> = pages.into_iter().flatten().collect();
        let expected: Vec<String> = (1..=7)
            .rev()
            .map(|d| format!("2026-12-{d:02}T09:00:00.000Z"))
            .collect();
        assert_eq!(all, expected);
    }

    #[test]
    fn an_exact_multiple_of_the_page_size_ends_without_an_empty_page() {
        let db = seeded_for_paging(6);
        let pages = walk(&db, &page_query(3));
        assert_eq!(pages.iter().map(Vec::len).collect::<Vec<_>>(), [3, 3]);
    }

    #[test]
    fn paging_without_a_limit_returns_everything_and_no_cursor() {
        let db = seeded_for_paging(4);
        let (list, next) = db.list_pomodoros_page(&ListQuery::default()).unwrap();
        assert_eq!(list.len(), 4);
        assert!(next.is_none());
    }

    #[test]
    fn paging_handles_ties_on_start_time() {
        let db = memory();
        for _ in 0..5 {
            insert(&db, "2026-12-01T09:00:00.000Z", None);
        }
        let pages = walk(&db, &page_query(2));
        assert_eq!(pages.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2, 1]);
        let mut ids: Vec<String> = Vec::new();
        let mut query = page_query(2);
        loop {
            let (list, next) = db.list_pomodoros_page(&query).unwrap();
            ids.extend(list.into_iter().map(|p| p.public_id));
            match next {
                Some(c) => query.after = Some(c),
                None => break,
            }
        }
        let unique: std::collections::HashSet<_> = ids.iter().collect();
        assert_eq!(ids.len(), 5);
        assert_eq!(unique.len(), 5);
    }

    #[test]
    fn deleting_a_row_between_pages_does_not_shift_later_pages() {
        let db = seeded_for_paging(6);
        let (first, next) = db.list_pomodoros_page(&page_query(2)).unwrap();
        assert_eq!(first.len(), 2);
        // Delete a row from the page that was already returned.
        db.delete_pomodoro(&Uuid::parse_str(&first[0].public_id).unwrap())
            .unwrap();
        let mut query = page_query(2);
        query.after = next;
        let (second, _) = db.list_pomodoros_page(&query).unwrap();
        assert_eq!(
            starts(second),
            ["2026-12-04T09:00:00.000Z", "2026-12-03T09:00:00.000Z"]
        );
    }

    #[test]
    fn paging_composes_with_since_and_until() {
        let db = seeded_for_paging(9);
        let t = |s: &str| Some(ts(s));
        let query = ListQuery {
            since: t("2026-12-03T00:00:00Z"),
            until: t("2026-12-08T00:00:00Z"),
            limit: Some(2),
            after: None,
            deleted: false,
        };
        let all: Vec<String> = walk(&db, &query).into_iter().flatten().collect();
        assert_eq!(all.len(), 5);
        assert_eq!(all[0], "2026-12-07T09:00:00.000Z");
        assert_eq!(all[4], "2026-12-03T09:00:00.000Z");
    }

    #[test]
    fn cursor_round_trips_through_encode_and_decode() {
        let db = seeded_for_paging(3);
        let query = ListQuery {
            since: Some(ts("2026-12-01T00:00:00Z")),
            limit: Some(1),
            ..Default::default()
        };
        let (_, next) = db.list_pomodoros_page(&query).unwrap();
        let cursor = next.expect("more pages");
        let text = cursor.encode();
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
            "not base64url: {text}"
        );
        assert_eq!(PageCursor::decode(&text).unwrap(), cursor);
    }

    #[test]
    fn decoding_rejects_malformed_cursors() {
        use base64::Engine;
        let enc = |s: &str| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(s);
        assert!(PageCursor::decode("").is_err());
        assert!(PageCursor::decode("!!!not base64!!!").is_err());
        assert!(PageCursor::decode(&enc("not json")).is_err());
        assert!(PageCursor::decode(&enc(r#"{"v":1}"#)).is_err());
        assert!(
            PageCursor::decode(&enc(r#"{"v":2,"s":"2026-12-01T09:00:00.000Z","r":1}"#)).is_err()
        );
        assert!(PageCursor::decode(&enc(r#"{"v":1,"s":"yesterday","r":1}"#)).is_err());
        assert!(
            PageCursor::decode(&enc(r#"{"v":1,"s":"2026-12-01T09:00:00.000Z","r":1}"#)).is_ok()
        );
    }

    #[test]
    fn a_cursor_only_matches_the_filters_it_was_issued_for() {
        let db = seeded_for_paging(3);
        let issued = ListQuery {
            since: Some(ts("2026-12-01T00:00:00Z")),
            until: Some(ts("2026-12-30T00:00:00Z")),
            limit: Some(1),
            after: None,
            deleted: false,
        };
        let (_, next) = db.list_pomodoros_page(&issued).unwrap();
        let cursor = next.unwrap();
        assert!(cursor.matches(issued.since, issued.until, false));
        assert!(!cursor.matches(None, issued.until, false));
        assert!(!cursor.matches(issued.since, None, false));
        assert!(!cursor.matches(Some(ts("2026-12-02T00:00:00Z")), issued.until, false));
        assert!(!cursor.matches(issued.since, issued.until, true));
    }

    fn delete_start(db: &Database, start: &str) {
        let pid = db
            .conn
            .query_row(
                "SELECT public_id FROM pomodoros WHERE start_time = ?1",
                [start],
                |r| r.get::<_, String>(0),
            )
            .unwrap();
        assert!(db.delete_pomodoro(&Uuid::parse_str(&pid).unwrap()).unwrap());
    }

    #[test]
    fn list_deleted_returns_only_deleted_newest_first_with_deleted_at() {
        let db = seeded();
        delete_start(&db, "2026-12-01T09:00:00.000Z");
        delete_start(&db, "2026-12-03T09:00:00.000Z");
        let q = ListQuery {
            deleted: true,
            ..Default::default()
        };
        let list = db.list_pomodoros(&q).unwrap();
        assert_eq!(
            starts(list.clone()),
            ["2026-12-03T09:00:00.000Z", "2026-12-01T09:00:00.000Z"]
        );
        for p in &list {
            let stamp = p.deleted_at.as_deref().expect("deleted_at should be set");
            assert!(is_timestamp(stamp), "bad timestamp: {stamp}");
        }
        // The live listing is unchanged and carries no deletion time.
        let live = db.list_pomodoros(&ListQuery::default()).unwrap();
        assert_eq!(starts(live.clone()), ["2026-12-02T09:00:00.000Z"]);
        assert_eq!(live[0].deleted_at, None);
    }

    #[test]
    fn list_deleted_is_empty_when_nothing_was_deleted() {
        let q = ListQuery {
            deleted: true,
            ..Default::default()
        };
        assert!(seeded().list_pomodoros(&q).unwrap().is_empty());
    }

    #[test]
    fn list_deleted_honours_filters_and_paging() {
        let db = seeded_for_paging(6);
        for day in 1..=5 {
            delete_start(&db, &format!("2026-12-{day:02}T09:00:00.000Z"));
        }
        let q = ListQuery {
            since: Some(ts("2026-12-02T00:00:00Z")),
            limit: Some(2),
            deleted: true,
            ..Default::default()
        };
        let pages = walk(&db, &q);
        assert_eq!(pages.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
        let all: Vec<String> = pages.into_iter().flatten().collect();
        assert_eq!(
            all,
            [
                "2026-12-05T09:00:00.000Z",
                "2026-12-04T09:00:00.000Z",
                "2026-12-03T09:00:00.000Z",
                "2026-12-02T09:00:00.000Z"
            ]
        );
    }

    #[test]
    fn a_cursor_remembers_whether_it_listed_deleted_pomodoros() {
        let db = seeded_for_paging(3);
        for day in 1..=3 {
            delete_start(&db, &format!("2026-12-{day:02}T09:00:00.000Z"));
        }
        let q = ListQuery {
            limit: Some(1),
            deleted: true,
            ..Default::default()
        };
        let cursor = db.list_pomodoros_page(&q).unwrap().1.expect("more pages");
        assert!(cursor.matches(None, None, true));
        assert!(!cursor.matches(None, None, false));
        assert_eq!(PageCursor::decode(&cursor.encode()).unwrap(), cursor);
    }

    #[test]
    fn get_pomodoro_has_no_deleted_at() {
        let db = memory();
        let id = db.start_pomodoro().unwrap();
        let got = db.get_pomodoro(&public_id(&db, id)).unwrap().unwrap();
        assert_eq!(got.deleted_at, None);
    }
}
