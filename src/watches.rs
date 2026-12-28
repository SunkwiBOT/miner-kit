// ! The watches a killed app or a power cut left open, each given the end it had. An end is kept
// beside the journal, never as a line of it: it is found after the new run wrote its first ones.
// Reads the app's `history` and `request` tables.

use std::collections::HashMap;
use std::time::Duration;

use jiff::Timestamp;
use rusqlite::{params, Connection};

use crate::requests::BUCKET_MINUTES;
use crate::sql::{Database, DatabaseError};

// ! `id`: the `WATCH_STARTED` line it ends.
pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS watch_end (
    id INTEGER PRIMARY KEY REFERENCES history(id) ON DELETE CASCADE,
    at INTEGER NOT NULL
) STRICT;
";

const LINES: i64 = 20_000;
const REQUESTS: i64 = 5_000;
// ! The whole app shares the connection: it takes its turn between two batches.
const TURN: Duration = Duration::from_millis(5);
// ! The requests of ten minutes are one line, written once they are over: a line says the app lived
// until then, and the run it belongs to misses at most the one a kill cut.
const BUCKET_MS: i64 = BUCKET_MINUTES * 60 * 1000;

// ! Where the last run's lines end, read before this one writes any.
#[derive(Debug, Clone, Copy)]
pub struct RunStart {
    line: i64,
    request: i64,
    at: i64,
}

impl RunStart {
    pub fn read(connection: &Connection) -> Result<Self, DatabaseError> {
        let last = |table: &str| {
            connection.query_row(
                &format!("SELECT COALESCE(MAX(id), 0) FROM {table}"),
                [],
                |row| row.get(0),
            )
        };

        Ok(Self {
            line: last("history")?,
            request: last("request")?,
            at: Timestamp::now().as_millisecond(),
        })
    }

    // ! What the next start's `close_left_open` begins after.
    pub fn line(&self) -> i64 {
        self.line
    }
}

struct Open {
    line: i64,
    at: i64,
    credit: Option<i64>,
}

// ! An account's requests of its last run, going back until a hole.
struct Alive {
    first: i64,
    last: i64,
    whole: bool,
}

// ! `after`: the last line a former call looked at. Everything open there was ended by it.
pub fn close_left_open(
    database: &impl Database,
    run: &RunStart,
    after: i64,
) -> Result<usize, DatabaseError> {
    let open = left_open(database, run, after)?;

    if open.is_empty() {
        return Ok(0);
    }

    let alive = last_run(database, run, &open)?;
    let mut connection = database.connection();
    let transaction = connection.transaction()?;
    let mut closed = 0;

    for ((account, _), watch) in &open {
        // ! An older run's watch: the account was asking in the last one too, not for it.
        let asked = alive
            .get(account.as_str())
            .filter(|alive| watch.at + BUCKET_MS >= alive.first)
            .map(|alive| alive.last);
        let end = watch
            .credit
            .max(asked)
            .unwrap_or(watch.at)
            .min(run.at)
            .max(watch.at);

        closed += transaction.execute(
            "INSERT OR IGNORE INTO watch_end(id, at)
             SELECT id, ?2 FROM history WHERE id = ?1",
            params![watch.line, end],
        )?;
    }

    transaction.commit()?;

    Ok(closed)
}

fn left_open(
    database: &impl Database,
    run: &RunStart,
    after: i64,
) -> Result<HashMap<(String, String), Open>, DatabaseError> {
    let mut open: HashMap<(String, String), Open> = HashMap::new();
    let mut from = after;

    while from < run.line {
        let to = run.line.min(from + LINES);
        let connection = database.connection();
        let mut statement = connection.prepare_cached(
            "SELECT id, account_id, json_extract(context, '$.channel'), kind, at
             FROM history NOT INDEXED
             WHERE id > ?1 AND id <= ?2
               AND kind IN ('WATCH_STARTED', 'WATCH_STOPPED', 'POINTS_EARNED', 'DROP_PROGRESS')
               AND json_extract(context, '$.channel') IS NOT NULL
             ORDER BY id",
        )?;
        let mut rows = statement.query([from, to])?;

        while let Some(row) = rows.next()? {
            let watch = (row.get(1)?, row.get(2)?);
            let at = row.get(4)?;

            match row.get_ref(3)?.as_str().map_err(rusqlite::Error::from)? {
                "WATCH_STARTED" => {
                    open.insert(
                        watch,
                        Open {
                            line: row.get(0)?,
                            at,
                            credit: None,
                        },
                    );
                }
                "WATCH_STOPPED" => {
                    open.remove(&watch);
                }
                _ => {
                    if let Some(watch) = open.get_mut(&watch) {
                        watch.credit = Some(at);
                    }
                }
            }
        }

        drop(rows);
        drop(statement);
        drop(connection);
        std::thread::sleep(TURN);
        from = to;
    }

    Ok(open)
}

fn last_run(
    database: &impl Database,
    run: &RunStart,
    open: &HashMap<(String, String), Open>,
) -> Result<HashMap<String, Alive>, DatabaseError> {
    let mut earliest: HashMap<&str, i64> = HashMap::new();

    for ((account, _), watch) in open {
        earliest
            .entry(account)
            .and_modify(|at| *at = watch.at.min(*at))
            .or_insert(watch.at);
    }

    let mut alive: HashMap<String, Alive> = HashMap::new();
    let mut below = run.request + 1;

    while !earliest.is_empty() {
        let connection = database.connection();
        let mut statement = connection.prepare_cached(
            "SELECT id, account_id, at, count IS NOT NULL
             FROM request WHERE id < ?1 ORDER BY id DESC LIMIT ?2",
        )?;
        let mut rows = statement.query([below, REQUESTS])?;
        let mut read = 0;

        while let Some(row) = rows.next()? {
            below = row.get(0)?;
            read += 1;

            let Some(account): Option<String> = row.get(1)? else {
                continue;
            };
            let Some(start) = earliest.get(account.as_str()).copied() else {
                continue;
            };
            let at: i64 = row.get(2)?;
            let until = if row.get(3)? { at + BUCKET_MS } else { at };
            let seen = alive.entry(account.clone()).or_insert(Alive {
                first: at,
                last: until,
                whole: false,
            });

            if until + BUCKET_MS < seen.first {
                seen.whole = true;
            } else {
                seen.first = seen.first.min(at);
                seen.last = seen.last.max(until);
            }

            if seen.whole || seen.first <= start {
                earliest.remove(account.as_str());
            }
        }

        drop(rows);
        drop(statement);
        drop(connection);

        if read < REQUESTS {
            break;
        }

        std::thread::sleep(TURN);
    }

    Ok(alive)
}
