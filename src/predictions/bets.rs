// ! The bets of every named strategy, real and virtual apart, and the predictions it let go: what
// « History » shows and what its figures are counted from.

use std::collections::{BTreeMap, HashMap};

use jiff::Timestamp;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::decision::{odds_after, Skip, Verdict, MIN_PREDICTION_POINTS};
use super::event::PredictionEvent;
use super::history::{BetResult, ExportFormat};
use super::settings::{PredictionSettings, Strategy};
use super::strategies::BetStrategy;
use crate::sql::{unreadable, Database, DatabaseError};
use crate::text::{push_csv_row, CSV_BOM};

// ! `stake`: none for a prediction let go, `skip` says why. `settled_at` without `result`: a bet whose
// result never came.
pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS strategy_bet (
    account_id    TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    strategy_id   TEXT NOT NULL,
    prediction_id TEXT NOT NULL,
    real          INTEGER NOT NULL,
    channel       TEXT NOT NULL,
    at            INTEGER NOT NULL,
    title         TEXT,
    outcome       TEXT,
    pick          TEXT,
    odds          REAL,
    stake         INTEGER,
    result        TEXT,
    payout        INTEGER,
    settled_at    INTEGER,
    skip          TEXT,
    settings_version INTEGER,
    PRIMARY KEY (account_id, strategy_id, prediction_id, real)
) STRICT;
CREATE TABLE IF NOT EXISTS strategy_settings (
    account_id  TEXT NOT NULL REFERENCES account(id) ON DELETE CASCADE,
    strategy_id TEXT NOT NULL,
    version     INTEGER NOT NULL,
    since       INTEGER NOT NULL,
    settings    TEXT NOT NULL,
    PRIMARY KEY (account_id, strategy_id, version),
    UNIQUE (account_id, strategy_id, settings)
) STRICT;
CREATE INDEX IF NOT EXISTS strategy_bet_at
    ON strategy_bet(account_id, real, at, strategy_id, prediction_id);
CREATE INDEX IF NOT EXISTS strategy_bet_results
    ON strategy_bet(account_id, strategy_id, settled_at, at, real, channel, stake, result, payout)
    WHERE stake IS NOT NULL;
CREATE INDEX IF NOT EXISTS strategy_bet_open ON strategy_bet(account_id, prediction_id)
    WHERE stake IS NOT NULL AND settled_at IS NULL;
CREATE INDEX IF NOT EXISTS strategy_bet_unbet ON strategy_bet(at) WHERE stake IS NULL;
";

// ! A folder of before the bets named their settings has the table without its column.
pub(super) fn add_settings_version(connection: &Connection) -> Result<(), DatabaseError> {
    let present: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('strategy_bet')
                       WHERE name = 'settings_version')",
        [],
        |row| row.get(0),
    )?;

    if !present {
        connection.execute_batch("ALTER TABLE strategy_bet ADD COLUMN settings_version INTEGER")?;
    }

    Ok(())
}

// ! The number a strategy's settings are known by, from 1: the same settings keep theirs, even after
// others were tried. On or off is not one of them: one that is off decides nothing.
fn settings_version(
    connection: &Connection,
    account_id: &str,
    strategy_id: &str,
    settings: &PredictionSettings,
    now: Timestamp,
) -> Result<Option<i64>, DatabaseError> {
    let read = |error| unreadable("the settings of a strategy", error);
    let mut settings = serde_json::to_value(settings).map_err(read)?;

    if let Some(settings) = settings.as_object_mut() {
        settings.remove("enabled");
    }

    let settings = settings.to_string();
    let known: Option<i64> = connection
        .prepare_cached(
            "SELECT version FROM strategy_settings
             WHERE account_id = ?1 AND strategy_id = ?2 AND settings = ?3",
        )?
        .query_row(params![account_id, strategy_id, settings], |row| row.get(0))
        .optional()?;

    if known.is_some() {
        return Ok(known);
    }

    Ok(connection
        .query_row(
            "INSERT INTO strategy_settings(account_id, strategy_id, version, since, settings)
             SELECT ?1, ?2, COALESCE(MAX(version), 0) + 1, ?4, ?3 FROM strategy_settings
             WHERE account_id = ?1 AND strategy_id = ?2
             HAVING EXISTS (SELECT 1 FROM account WHERE id = ?1)
             RETURNING version",
            params![account_id, strategy_id, settings, now.as_millisecond()],
            |row| row.get(0),
        )
        .optional()?)
}

// ! A prediction let go is a line of the Journal: kept as long (`?1`), `?2` at a time.
pub const PRUNE_UNBET_SQL: &str = "DELETE FROM strategy_bet WHERE rowid IN
     (SELECT rowid FROM strategy_bet WHERE stake IS NULL AND at < ?1 LIMIT ?2)";

// ! Why a prediction has no bet, with the numbers that reason names.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "NoBetType"))]
pub struct NoBet {
    pub skip: Skip,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub balance: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub required: Option<u32>,
}

impl NoBet {
    pub fn plain(skip: Skip) -> Self {
        Self {
            skip,
            balance: None,
            count: None,
            required: None,
        }
    }

    pub fn of(verdict: &Verdict, settings: &PredictionSettings, balance: i64) -> Option<Self> {
        match verdict {
            Verdict::Bet(_) => None,
            Verdict::TooFewBettors { bettors, minimum } => Some(Self {
                count: Some(*bettors),
                required: Some(*minimum),
                ..Self::plain(Skip::TooFewBettors)
            }),
            Verdict::Pass(Skip::NotEnoughPoints) => Some(Self {
                balance: Some(balance),
                required: Some(settings.min_points),
                ..Self::plain(Skip::NotEnoughPoints)
            }),
            Verdict::Pass(Skip::StakeTooSmall) => Some(Self {
                required: u32::try_from(MIN_PREDICTION_POINTS).ok(),
                ..Self::plain(Skip::StakeTooSmall)
            }),
            Verdict::Pass(skip) => Some(Self::plain(*skip)),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Bet<'a> {
    pub strategy_id: &'a str,
    pub real: bool,
    pub channel: &'a str,
    pub event: &'a PredictionEvent,
    pub outcome_id: &'a str,
    pub stake: i64,
    pub settings: &'a PredictionSettings,
}

// ! In place of a line that said why there was no bet yet, never of a bet: one prediction, one bet.
pub(super) fn write_bet(
    connection: &Connection,
    account_id: &str,
    bet: &Bet<'_>,
    now: Timestamp,
) -> Result<(), DatabaseError> {
    let side = bet
        .event
        .outcomes
        .iter()
        .position(|outcome| outcome.id == bet.outcome_id);
    let version = settings_version(connection, account_id, bet.strategy_id, bet.settings, now)?;

    connection.execute(
        "INSERT INTO strategy_bet(account_id, strategy_id, prediction_id, real, channel, at, title,
                                  outcome, pick, odds, stake, settings_version)
         SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12
         WHERE EXISTS (SELECT 1 FROM account WHERE id = ?1)
         ON CONFLICT(account_id, strategy_id, prediction_id, real) DO UPDATE SET
             channel = excluded.channel, at = excluded.at, title = excluded.title,
             outcome = excluded.outcome, pick = excluded.pick, odds = excluded.odds,
             stake = excluded.stake, skip = NULL, settings_version = excluded.settings_version
         WHERE strategy_bet.stake IS NULL",
        params![
            account_id,
            bet.strategy_id,
            bet.event.id,
            bet.real,
            bet.channel,
            now.as_millisecond(),
            bet.event.title,
            bet.outcome_id,
            side.map(|side| bet.event.outcomes[side].title.as_str()),
            side.map(|side| odds_after(bet.event, side, bet.stake)),
            bet.stake,
            version,
        ],
    )?;

    Ok(())
}

// ! The last reason found is the one told, never one over a bet.
#[derive(Debug, Clone, Copy)]
pub struct LetGo<'a> {
    pub strategy_id: &'a str,
    pub real: bool,
    pub channel: &'a str,
    pub event: &'a PredictionEvent,
    pub why: NoBet,
    pub settings: &'a PredictionSettings,
}

pub fn write_no_bet(
    connection: &Connection,
    account_id: &str,
    let_go: &LetGo<'_>,
    now: Timestamp,
) -> Result<(), DatabaseError> {
    let version = settings_version(
        connection,
        account_id,
        let_go.strategy_id,
        let_go.settings,
        now,
    )?;

    connection.execute(
        "INSERT INTO strategy_bet(account_id, strategy_id, prediction_id, real, channel, at, title,
                                  skip, settings_version)
         SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9
         WHERE EXISTS (SELECT 1 FROM account WHERE id = ?1)
         ON CONFLICT(account_id, strategy_id, prediction_id, real) DO UPDATE SET
             channel = excluded.channel, at = excluded.at, title = excluded.title,
             skip = excluded.skip, settings_version = excluded.settings_version
         WHERE strategy_bet.stake IS NULL",
        params![
            account_id,
            let_go.strategy_id,
            let_go.event.id,
            let_go.real,
            let_go.channel,
            now.as_millisecond(),
            let_go.event.title,
            serde_json::to_string(&let_go.why)
                .map_err(|error| unreadable("why a prediction has no bet", error))?,
            version,
        ],
    )?;

    Ok(())
}

// ! The app's own bet on a prediction, as it was placed: known after a restart too.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedBet {
    pub stake: i64,
    pub outcome: Option<String>,
    pub odds: Option<f64>,
}

pub fn placed_bet(
    database: &impl Database,
    account_id: &str,
    prediction_id: &str,
) -> Result<Option<PlacedBet>, DatabaseError> {
    let connection = database.connection();
    let placed = connection
        .query_row(
            "SELECT stake, pick, odds FROM strategy_bet
             WHERE account_id = ?1 AND prediction_id = ?2 AND real AND stake IS NOT NULL",
            params![account_id, prediction_id],
            |row| {
                Ok(PlacedBet {
                    stake: row.get(0)?,
                    outcome: row.get(1)?,
                    odds: row.get(2)?,
                })
            },
        )
        .optional()?;

    Ok(placed)
}

pub(super) fn write_stake(
    connection: &Connection,
    account_id: &str,
    event_id: &str,
    stake: i64,
) -> Result<(), DatabaseError> {
    connection.execute(
        "UPDATE strategy_bet SET stake = ?3
         WHERE account_id = ?1 AND prediction_id = ?2 AND real
           AND stake IS NOT NULL AND settled_at IS NULL",
        params![account_id, event_id, stake],
    )?;

    Ok(())
}

// ! The platform did not take it.
pub(super) fn forget_real(
    connection: &Connection,
    account_id: &str,
    event_id: &str,
) -> Result<(), DatabaseError> {
    connection.execute(
        "DELETE FROM strategy_bet
         WHERE account_id = ?1 AND prediction_id = ?2 AND real
           AND stake IS NOT NULL AND settled_at IS NULL",
        params![account_id, event_id],
    )?;

    Ok(())
}

// ! `None`: its result never came.
pub(super) fn settle_real(
    connection: &Connection,
    account_id: &str,
    event_id: &str,
    result: Option<(BetResult, i64)>,
    now: Timestamp,
) -> Result<(), DatabaseError> {
    connection.execute(
        "UPDATE strategy_bet SET result = ?3, payout = ?4, settled_at = ?5
         WHERE account_id = ?1 AND prediction_id = ?2 AND real
           AND stake IS NOT NULL AND settled_at IS NULL",
        params![
            account_id,
            event_id,
            result.map(|(result, _)| result.name()),
            result.map(|(_, payout)| payout),
            now.as_millisecond(),
        ],
    )?;

    Ok(())
}

// ! A strategy taken out of the settings leaves nothing behind; one that only lost a channel keeps
// what it did there.
pub fn forget_removed(
    database: &impl Database,
    account_id: &str,
    strategies: &[BetStrategy],
) -> Result<(), DatabaseError> {
    let kept: Vec<&str> = strategies.iter().map(|one| one.id.as_str()).collect();
    let kept = serde_json::Value::from(kept).to_string();
    let mut connection = database.connection();
    let transaction = connection.transaction()?;

    for table in ["strategy_bet", "strategy_settings"] {
        transaction.execute(
            &format!(
                "DELETE FROM {table}
                 WHERE account_id = ?1 AND strategy_id NOT IN (SELECT value FROM json_each(?2))"
            ),
            params![account_id, kept],
        )?;
    }

    transaction.commit()?;

    Ok(())
}

// ! « Start again »: its virtual bets are forgotten, open ones too; the real ones stay.
pub fn restart_virtual(
    database: &impl Database,
    account_id: &str,
    strategy_id: &str,
) -> Result<(), DatabaseError> {
    database.connection().execute(
        "DELETE FROM strategy_bet WHERE account_id = ?1 AND strategy_id = ?2 AND NOT real",
        params![account_id, strategy_id],
    )?;

    Ok(())
}

pub fn rename_channel(
    connection: &Connection,
    account_id: &str,
    from: &str,
    to: &str,
) -> Result<(), DatabaseError> {
    connection.execute(
        "UPDATE strategy_bet SET channel = ?3 WHERE account_id = ?1 AND channel = ?2",
        params![account_id, from, to],
    )?;

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "VirtualBalanceType"))]
pub struct VirtualBalance {
    pub channel: String,
    pub balance: i64,
}

// ! What a strategy did with one kind of points.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "StrategyResultType"))]
pub struct StrategyResult {
    pub strategy_id: String,
    pub real: bool,
    pub bets: u32,
    pub won: u32,
    pub lost: u32,
    pub refunded: u32,
    pub open: u32,
    pub staked: i64,
    pub net: i64,
    // ! The deepest fall from a highest total, in points; in percent of that total for virtual
    // points, whose start is known.
    pub drawdown: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub drawdown_percent: Option<f64>,
    // ! Of virtual points alone, where it has bet: any other channel still holds the first balance.
    pub balances: Vec<VirtualBalance>,
}

// ! Read bet by bet, in the order they were settled: a strategy may hold hundreds of thousands.
#[derive(Default)]
struct Sums {
    bets: u32,
    won: u32,
    lost: u32,
    refunded: u32,
    open: u32,
    staked: i64,
    net: i64,
    peak: i64,
    drawdown: i64,
    // ! The highest total the deepest fall came from.
    fell_from: i64,
    // ! What each channel's bets gave or took, an open one's stake taken off.
    changes: BTreeMap<String, i64>,
}

impl Sums {
    fn add(
        &mut self,
        channel: &str,
        stake: i64,
        result: Option<BetResult>,
        payout: i64,
        settled: bool,
    ) {
        let change = match result {
            Some(result) => result.net(stake, payout),
            None if settled => 0,
            None => -stake,
        };

        match self.changes.get_mut(channel) {
            Some(sum) => *sum += change,
            None => {
                self.changes.insert(channel.to_owned(), change);
            }
        }

        self.bets += 1;

        match result {
            None => self.open += u32::from(!settled),
            Some(BetResult::Refund) => self.refunded += 1,
            Some(result) => {
                self.won += u32::from(result == BetResult::Win);
                self.lost += u32::from(result == BetResult::Lose);
                self.staked += stake;
                self.net += change;
                self.peak = self.peak.max(self.net);

                if self.peak - self.net > self.drawdown {
                    self.drawdown = self.peak - self.net;
                    self.fell_from = self.peak;
                }
            }
        }
    }

    fn result(self, strategy: &BetStrategy, real: bool) -> StrategyResult {
        let start = i64::from(strategy.balance);
        let begun = start * i64::try_from(self.changes.len()).unwrap_or(1).max(1);

        StrategyResult {
            strategy_id: strategy.id.clone(),
            real,
            bets: self.bets,
            won: self.won,
            lost: self.lost,
            refunded: self.refunded,
            open: self.open,
            staked: self.staked,
            net: self.net,
            drawdown: self.drawdown,
            drawdown_percent: (!real).then(|| match self.drawdown {
                0 => 0.0,
                fall => fall as f64 * 100.0 / (begun + self.fell_from) as f64,
            }),
            balances: if real {
                Vec::new()
            } else {
                self.changes
                    .into_iter()
                    .map(|(channel, change)| VirtualBalance {
                        channel,
                        balance: start + change,
                    })
                    .collect()
            },
        }
    }
}

// ! Both kinds of each of them, but for real points it never bet nor is meant to.
pub fn strategy_results<'a>(
    database: &impl Database,
    account_id: &str,
    strategies: impl Iterator<Item = &'a BetStrategy>,
) -> Result<Vec<StrategyResult>, DatabaseError> {
    let connection = database.connection();
    // ! `strategy_bet_results` holds these very columns in this order: no sort, no other read.
    let mut statement = connection.prepare_cached(
        "SELECT channel, stake, result, payout, settled_at IS NOT NULL, real FROM strategy_bet
         WHERE account_id = ?1 AND strategy_id = ?2 AND stake IS NOT NULL
         ORDER BY settled_at, at",
    )?;
    let mut results = Vec::new();

    for strategy in strategies {
        let mut sums = [Sums::default(), Sums::default()];
        let mut rows = statement.query(params![account_id, strategy.id])?;

        while let Some(row) = rows.next()? {
            let result = row
                .get_ref(2)?
                .as_str_or_null()
                .map_err(rusqlite::Error::from)?
                .map(BetResult::from_name);

            sums[usize::from(row.get::<_, bool>(5)?)].add(
                row.get_ref(0)?.as_str().map_err(rusqlite::Error::from)?,
                row.get(1)?,
                result,
                row.get::<_, Option<i64>>(3)?.unwrap_or_default(),
                row.get(4)?,
            );
        }

        for (real, sums) in [false, true].into_iter().zip(sums) {
            if real == strategy.real || sums.bets > 0 {
                results.push(sums.result(strategy, real));
            }
        }
    }

    Ok(results)
}

// ! The channels an open virtual bet waits for a result on.
pub fn open_virtual_channels(
    database: &impl Database,
    account_id: &str,
) -> Result<Vec<String>, DatabaseError> {
    let connection = database.connection();
    let channels = connection
        .prepare_cached(
            "SELECT DISTINCT channel FROM strategy_bet
             WHERE account_id = ?1 AND NOT real AND stake IS NOT NULL AND settled_at IS NULL",
        )?
        .query_map([account_id], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;

    Ok(channels)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum BetsShown {
    // ! Every bet, open ones too.
    #[default]
    All,
    Won,
    Lost,
    Refunded,
    // ! The predictions it let go.
    Unbet,
}

impl BetsShown {
    fn condition(self) -> &'static str {
        match self {
            Self::All => "b.stake IS NOT NULL",
            Self::Won => "b.result = 'WIN'",
            Self::Lost => "b.result = 'LOSE'",
            Self::Refunded => "b.result = 'REFUND'",
            Self::Unbet => "b.stake IS NULL",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "StrategyHistoryQueryType")
)]
#[serde(deny_unknown_fields)]
pub struct StrategyHistoryQuery {
    pub account_id: String,
    pub real: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub strategy_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub since: Option<Timestamp>,
    #[serde(default)]
    pub shown: BetsShown,
    // ! All three or none: what names the last line of the page before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub before_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub before_strategy: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub before_prediction: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum BetState {
    Open,
    Won,
    Lost,
    Refunded,
    // ! Its result never came.
    Unknown,
    Unbet,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "StrategyBetType"))]
pub struct StrategyBet {
    pub strategy_id: String,
    pub prediction_id: String,
    pub channel: String,
    pub at: Timestamp,
    // ! None for a bet of before the titles were kept with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub pick: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub odds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub stake: Option<i64>,
    pub state: BetState,
    // ! Of a bet won or lost.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub net: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub no_bet: Option<NoBet>,
    // ! Which of its strategy's settings decided it, for the bets of since they are kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub settings_version: Option<u32>,
}

// ! How many predictions a strategy let go for one reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "SkipTotalType"))]
pub struct SkipTotal {
    pub strategy_id: String,
    pub skip: Skip,
    pub count: u32,
}

// ! Of the whole choice, whatever the page and the state shown. Refunds are in neither the net, the
// stakes nor the bets won or lost.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "StrategyTotalsType"))]
pub struct StrategyTotals {
    pub bets: u32,
    pub won: u32,
    pub lost: u32,
    pub refunded: u32,
    pub unbet: u32,
    pub staked: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "StrategyHistoryResponseType")
)]
pub struct StrategyHistory {
    pub bets: Vec<StrategyBet>,
    pub totals: StrategyTotals,
    // ! Of the whole choice too, the most frequent first.
    pub skips: Vec<SkipTotal>,
    // ! Where the account's strategies ever bet these points: one no longer listed is here too.
    pub channels: Vec<String>,
    pub more: bool,
}

struct Chosen<'a> {
    condition: String,
    named: Vec<(&'static str, &'a dyn rusqlite::ToSql)>,
}

fn chosen<'a>(query: &'a StrategyHistoryQuery, since: &'a Option<i64>) -> Chosen<'a> {
    let mut condition = "b.account_id = :account_id AND b.real = :real".to_owned();
    let mut named: Vec<(&'static str, &'a dyn rusqlite::ToSql)> =
        vec![(":account_id", &query.account_id), (":real", &query.real)];

    if let Some(strategy) = &query.strategy_id {
        condition.push_str(" AND b.strategy_id = :strategy_id");
        named.push((":strategy_id", strategy));
    }

    if let Some(channel) = &query.channel {
        condition.push_str(" AND b.channel = :channel");
        named.push((":channel", channel));
    }

    if let Some(since) = since {
        condition.push_str(" AND b.at >= :since");
        named.push((":since", since));
    }

    Chosen { condition, named }
}

fn skip_totals(
    connection: &Connection,
    query: &StrategyHistoryQuery,
) -> Result<Vec<SkipTotal>, DatabaseError> {
    let since = query.since.map(|at| at.as_millisecond());
    let Chosen { condition, named } = chosen(query, &since);
    let rows: Vec<(String, Option<String>, u32)> = connection
        .prepare(&format!(
            "SELECT b.strategy_id, json_extract(b.skip, '$.skip') AS reason, COUNT(*) AS count
             FROM strategy_bet b WHERE {condition} AND b.stake IS NULL
             GROUP BY b.strategy_id, reason ORDER BY count DESC, reason, b.strategy_id"
        ))?
        .query_map(named.as_slice(), |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<rusqlite::Result<_>>()?;

    // ! A reason a later version wrote is left out, as in the lines.
    Ok(rows
        .into_iter()
        .filter_map(|(strategy_id, reason, count)| {
            Some(SkipTotal {
                strategy_id,
                skip: serde_json::from_value(reason?.into()).ok()?,
                count,
            })
        })
        .collect())
}

fn read_bets(
    connection: &Connection,
    query: &StrategyHistoryQuery,
    limit: usize,
) -> Result<Vec<StrategyBet>, DatabaseError> {
    let since = query.since.map(|at| at.as_millisecond());
    let before = query
        .before_at
        .map(|at| at.as_millisecond())
        .zip(query.before_strategy.as_ref())
        .zip(query.before_prediction.as_ref());
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let Chosen {
        mut condition,
        mut named,
    } = chosen(query, &since);

    condition.push_str(" AND ");
    condition.push_str(query.shown.condition());

    if let Some(((at, strategy), prediction)) = &before {
        condition.push_str(
            " AND (b.at, b.strategy_id, b.prediction_id)
                  < (:before_at, :before_strategy, :before_prediction)",
        );
        named.push((":before_at", at));
        named.push((":before_strategy", strategy));
        named.push((":before_prediction", prediction));
    }

    named.push((":limit", &limit));

    let mut statement = connection.prepare(&format!(
        "SELECT b.strategy_id, b.prediction_id, b.channel, b.at, b.title, b.pick, b.odds,
                b.stake, b.result, b.payout, b.settled_at IS NOT NULL, b.skip, b.settings_version
         FROM strategy_bet b WHERE {condition}
         ORDER BY b.at DESC, b.strategy_id DESC, b.prediction_id DESC LIMIT :limit"
    ))?;
    let mut rows = statement.query(named.as_slice())?;
    let mut bets = Vec::new();

    while let Some(row) = rows.next()? {
        let stake: Option<i64> = row.get(7)?;
        let result = row
            .get::<_, Option<String>>(8)?
            .map(|result| BetResult::from_name(&result));
        let settled: bool = row.get(10)?;
        let state = match (stake, result) {
            (None, _) => BetState::Unbet,
            (_, Some(BetResult::Win)) => BetState::Won,
            (_, Some(BetResult::Lose)) => BetState::Lost,
            (_, Some(BetResult::Refund)) => BetState::Refunded,
            (_, None) if settled => BetState::Unknown,
            (_, None) => BetState::Open,
        };

        bets.push(StrategyBet {
            strategy_id: row.get(0)?,
            prediction_id: row.get(1)?,
            channel: row.get(2)?,
            at: Timestamp::from_millisecond(row.get(3)?)
                .map_err(|_| unreadable("a bet's date", "out of range"))?,
            title: row.get(4)?,
            pick: row.get(5)?,
            odds: row.get(6)?,
            stake,
            state,
            net: matches!(state, BetState::Won | BetState::Lost)
                .then_some(())
                .and(stake)
                .zip(row.get::<_, Option<i64>>(9)?)
                .map(|(stake, payout)| payout - stake),
            // ! A reason a later version wrote is left out, never the line.
            no_bet: row
                .get::<_, Option<String>>(11)?
                .and_then(|skip| serde_json::from_str(&skip).ok()),
            settings_version: row.get(12)?,
        });
    }

    Ok(bets)
}

// ! Newest first, `limit` at most.
pub fn history(
    database: &impl Database,
    query: &StrategyHistoryQuery,
    limit: usize,
) -> Result<StrategyHistory, DatabaseError> {
    let connection = database.connection();
    let mut bets = read_bets(&connection, query, limit.saturating_add(1))?;
    let more = bets.len() > limit;

    bets.truncate(limit);

    let since = query.since.map(|at| at.as_millisecond());
    let Chosen { condition, named } = chosen(query, &since);
    let totals = connection.query_row(
        &format!(
            "SELECT COUNT(b.stake),
                    COALESCE(SUM(b.result = 'WIN'), 0),
                    COALESCE(SUM(b.result = 'LOSE'), 0),
                    COALESCE(SUM(b.result = 'REFUND'), 0),
                    COALESCE(SUM(b.stake IS NULL), 0),
                    COALESCE(SUM(b.stake) FILTER (WHERE b.result IN ('WIN', 'LOSE')), 0),
                    COALESCE(SUM(b.payout - b.stake) FILTER (WHERE b.result IN ('WIN', 'LOSE')), 0)
             FROM strategy_bet b WHERE {condition}"
        ),
        named.as_slice(),
        |row| {
            Ok(StrategyTotals {
                bets: row.get(0)?,
                won: row.get(1)?,
                lost: row.get(2)?,
                refunded: row.get(3)?,
                unbet: row.get(4)?,
                staked: row.get(5)?,
                net: row.get(6)?,
            })
        },
    )?;
    let channels = connection
        .prepare_cached(
            "SELECT DISTINCT channel FROM strategy_bet WHERE account_id = ?1 AND real = ?2
             ORDER BY channel",
        )?
        .query_map(params![query.account_id, query.real], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;

    Ok(StrategyHistory {
        bets,
        totals,
        skips: skip_totals(&connection, query)?,
        channels,
        more,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "BetsExportQueryType"))]
#[serde(deny_unknown_fields)]
pub struct BetsExportQuery {
    pub account_id: String,
    pub real: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub strategy_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub since: Option<Timestamp>,
    #[serde(default)]
    pub shown: BetsShown,
    pub format: ExportFormat,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "BetsExportResponseType")
)]
pub struct BetsExport {
    pub content: String,
    pub bets: u32,
    // ! The file stops at the app's limit, newest kept.
    pub truncated: bool,
}

#[derive(Serialize)]
struct ExportedBet {
    #[serde(flatten)]
    bet: StrategyBet,
    account: String,
    strategy: String,
    points: &'static str,
}

// ! What the lines of a file refer to: each strategy's settings by their version, and how many
// predictions it let go for each reason, whatever bets the file shows.
#[derive(Serialize)]
struct ExportedStrategy {
    strategy_id: String,
    strategy: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    starting_balance: Option<u32>,
    settings: Vec<ExportedSettings>,
    skips: BTreeMap<String, u32>,
}

#[derive(Serialize)]
struct ExportedSettings {
    version: u32,
    since: Timestamp,
    settings: serde_json::Value,
}

#[derive(Serialize)]
struct ExportFile<'a> {
    strategies: Vec<ExportedStrategy>,
    bets: &'a [ExportedBet],
}

const CSV_HEADER: [&str; 17] = [
    "Date",
    "Account",
    "Channel",
    "Strategy",
    "Strategy ID",
    "Points",
    "Prediction ID",
    "Title",
    "Picked",
    "Odds",
    "Stake",
    "Result",
    "Payout",
    "Skip reason",
    "Skip value",
    "Skip required",
    "Settings version",
];

fn exported_settings(
    connection: &Connection,
    account_id: &str,
    strategy_id: &str,
) -> Result<Vec<ExportedSettings>, DatabaseError> {
    let rows: Vec<(u32, i64, String)> = connection
        .prepare_cached(
            "SELECT version, since, settings FROM strategy_settings
             WHERE account_id = ?1 AND strategy_id = ?2 ORDER BY version",
        )?
        .query_map(params![account_id, strategy_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<rusqlite::Result<_>>()?;

    rows.into_iter()
        .map(|(version, since, settings)| {
            Ok(ExportedSettings {
                version,
                since: Timestamp::from_millisecond(since)
                    .map_err(|_| unreadable("the date of a strategy's settings", "out of range"))?,
                settings: serde_json::from_str(&settings)
                    .map_err(|error| unreadable("the settings of a strategy", error))?,
            })
        })
        .collect()
}

fn exported_strategies(
    connection: &Connection,
    query: &StrategyHistoryQuery,
    strategies: &[BetStrategy],
    names: &HashMap<&str, String>,
) -> Result<Vec<ExportedStrategy>, DatabaseError> {
    let mut skips: HashMap<String, BTreeMap<String, u32>> = HashMap::new();

    for total in skip_totals(connection, query)? {
        skips
            .entry(total.strategy_id)
            .or_default()
            .insert(enum_name(total.skip), total.count);
    }

    strategies
        .iter()
        .filter(|strategy| {
            query
                .strategy_id
                .as_ref()
                .is_none_or(|id| *id == strategy.id)
        })
        .map(|strategy| {
            Ok(ExportedStrategy {
                strategy_id: strategy.id.clone(),
                strategy: names.get(strategy.id.as_str()).cloned().unwrap_or_default(),
                starting_balance: (!query.real).then_some(strategy.balance),
                settings: exported_settings(connection, &query.account_id, &strategy.id)?,
                skips: skips.remove(&strategy.id).unwrap_or_default(),
            })
        })
        .collect()
}

fn enum_name(value: impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => name,
        _ => String::new(),
    }
}

// ! A strategy without a name of its own is called by its rule, as the settings file writes it, and
// numbered when several would read the same, as the dashboard does. A table has a stake per line.
fn named(strategies: &[BetStrategy]) -> HashMap<&str, String> {
    let mut twins: HashMap<String, usize> = HashMap::new();

    strategies
        .iter()
        .map(|strategy| {
            let own = strategy.name.trim();

            if !own.is_empty() {
                return (strategy.id.as_str(), own.to_owned());
            }

            let bets = &strategy.predictions;
            let name = match bets.strategy {
                Strategy::Rules => enum_name(bets.strategy),
                _ => format!("{} {}%", enum_name(bets.strategy), bets.percentage),
            };
            let place = twins.entry(name.clone()).or_default();

            *place += 1;

            let name = match *place {
                1 => name,
                place => format!("{name} ({place})"),
            };

            (strategy.id.as_str(), name)
        })
        .collect()
}

pub fn export(
    database: &impl Database,
    query: &BetsExportQuery,
    account: &str,
    strategies: &[BetStrategy],
    limit: usize,
) -> Result<BetsExport, DatabaseError> {
    let connection = database.connection();
    let chosen = StrategyHistoryQuery {
        account_id: query.account_id.clone(),
        real: query.real,
        strategy_id: query.strategy_id.clone(),
        channel: query.channel.clone(),
        since: query.since,
        shown: query.shown,
        before_at: None,
        before_strategy: None,
        before_prediction: None,
        limit: None,
    };
    let mut bets = read_bets(&connection, &chosen, limit.saturating_add(1))?;
    let truncated = bets.len() > limit;

    bets.truncate(limit);

    let names = named(strategies);
    let points = if query.real { "REAL" } else { "VIRTUAL" };
    let rows: Vec<ExportedBet> = bets
        .into_iter()
        .map(|bet| ExportedBet {
            account: account.to_owned(),
            strategy: names
                .get(bet.strategy_id.as_str())
                .cloned()
                .unwrap_or_default(),
            points,
            bet,
        })
        .collect();
    let content = match query.format {
        ExportFormat::Json => serde_json::to_string_pretty(&ExportFile {
            strategies: exported_strategies(&connection, &chosen, strategies, &names)?,
            bets: &rows,
        })
        .map_err(|error| unreadable("the bets to export", error))?,
        ExportFormat::Csv => csv(&rows),
    };

    Ok(BetsExport {
        content,
        bets: u32::try_from(rows.len()).unwrap_or(u32::MAX),
        truncated,
    })
}

fn csv(rows: &[ExportedBet]) -> String {
    let mut csv = String::from(CSV_BOM);

    push_csv_row(&mut csv, CSV_HEADER);

    for ExportedBet {
        bet,
        account,
        strategy,
        points,
    } in rows
    {
        let number = |value: Option<i64>| value.map(|value| value.to_string()).unwrap_or_default();
        let no_bet = bet.no_bet;

        push_csv_row(
            &mut csv,
            [
                bet.at.to_string().as_str(),
                account,
                &bet.channel,
                strategy,
                &bet.strategy_id,
                points,
                &bet.prediction_id,
                bet.title.as_deref().unwrap_or_default(),
                bet.pick.as_deref().unwrap_or_default(),
                &bet.odds.map(|odds| odds.to_string()).unwrap_or_default(),
                &number(bet.stake),
                &enum_name(bet.state),
                &number(match bet.state {
                    BetState::Refunded => bet.stake,
                    _ => bet.stake.zip(bet.net).map(|(stake, net)| stake + net),
                }),
                &no_bet.map(|why| enum_name(why.skip)).unwrap_or_default(),
                &number(no_bet.and_then(|why| why.balance.or(why.count))),
                &number(no_bet.and_then(|why| why.required.map(i64::from))),
                &number(bet.settings_version.map(i64::from)),
            ],
        );
    }

    csv
}

// ! A strategy the day's summary counts, on every channel it is tried on.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "SummaryPickType"))]
pub struct SummaryPick {
    pub account_id: String,
    pub strategy_id: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VirtualDay {
    pub net: i64,
    pub won: u32,
    pub settled: u32,
}

// ! The virtual bets won or lost from one moment to the other: of every strategy, or of those picked.
pub fn virtual_day(
    database: &impl Database,
    accounts: &[String],
    picks: Option<&[SummaryPick]>,
    since: Timestamp,
    until: Timestamp,
) -> Result<VirtualDay, DatabaseError> {
    if picks.is_some_and(<[SummaryPick]>::is_empty) {
        return Ok(VirtualDay::default());
    }

    let accounts = serde_json::to_string(accounts)
        .map_err(|error| unreadable("the accounts of the summary", error))?;
    let picks = picks
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| unreadable("the strategies of the summary", error))?;

    Ok(database.connection().query_row(
        "SELECT COALESCE(SUM(b.payout - b.stake), 0), COALESCE(SUM(b.result = 'WIN'), 0), COUNT(*)
         FROM strategy_bet b
         WHERE NOT b.real AND b.result IN ('WIN', 'LOSE')
           AND b.settled_at >= ?2 AND b.settled_at < ?3
           AND b.account_id IN (SELECT value FROM json_each(?1))
           AND (?4 IS NULL
                OR EXISTS (SELECT 1 FROM json_each(?4) pick
                           WHERE pick.value ->> 'account_id' = b.account_id
                             AND pick.value ->> 'strategy_id' = b.strategy_id))",
        params![
            accounts,
            since.as_millisecond(),
            until.as_millisecond(),
            picks
        ],
        |row| {
            Ok(VirtualDay {
                net: row.get(0)?,
                won: row.get(1)?,
                settled: row.get(2)?,
            })
        },
    )?)
}
