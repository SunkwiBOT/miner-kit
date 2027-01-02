// ! From bets set on each channel to named strategies: done once, on the settings as they are stored,
// by any version that finds an account without strategies. Every channel keeps its very settings, on
// or off; channels with the same ones share a strategy. A virtual strategy keeps its id, its name and
// its bets; the same one on several channels becomes one, each channel keeping its own balance. The
// real bets the prediction history kept go to the strategy their channel now lists.

use std::collections::HashSet;

use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::settings::PredictionSettings;
use super::strategies::{BetStrategy, VIRTUAL_BALANCE_DEFAULT};
use crate::sql::{unreadable, DatabaseError};

const POINTS: &str = "channel_points";
const PREDICTIONS: &str = "predictions";
const VIRTUAL: &str = "virtual_strategies";
const STRATEGIES: &str = "strategies";

#[derive(Deserialize)]
struct ChannelVirtual {
    id: String,
    name: String,
    balance: u32,
    predictions: PredictionSettings,
}

// ! `before`: the id its bets were kept under.
struct Moved {
    channel: String,
    before: String,
    now: String,
}

#[derive(Default)]
struct Upgrade {
    strategies: Vec<BetStrategy>,
    virtual_bets: Vec<Moved>,
    // ! By channel, the strategy its real bets are now told under.
    real: Vec<(String, String)>,
    // ! The followed channels whose strategies are not the ones a followed channel gets.
    own: HashSet<String>,
}

fn settings_read(error: serde_json::Error) -> DatabaseError {
    unreadable("the bets of an account", error)
}

impl Upgrade {
    // ! Settings never touched and off say nothing: that channel lists no strategy.
    fn real(&mut self, settings: PredictionSettings) -> Option<String> {
        let untouched = PredictionSettings::default();

        if settings == untouched {
            return None;
        }

        let known = self
            .strategies
            .iter()
            .find(|one| one.real && one.predictions == settings)
            .map(|one| one.id.clone());

        Some(known.unwrap_or_else(|| {
            let id = crate::ids::random_uuid_v4();

            self.strategies.push(BetStrategy {
                id: id.clone(),
                name: String::new(),
                real: true,
                balance: VIRTUAL_BALANCE_DEFAULT,
                predictions: settings,
            });

            id
        }))
    }

    fn virtual_one(&mut self, channel: &str, listed: &[String], one: ChannelVirtual) -> String {
        let known = self
            .strategies
            .iter()
            .find(|known| {
                !known.real
                    && known.name == one.name
                    && known.balance == one.balance
                    && known.predictions == one.predictions
                    && !listed.contains(&known.id)
            })
            .map(|known| known.id.clone());
        let now = known.unwrap_or_else(|| {
            self.strategies.push(BetStrategy {
                id: one.id.clone(),
                name: one.name,
                real: false,
                balance: one.balance,
                predictions: one.predictions,
            });

            one.id.clone()
        });

        self.virtual_bets.push(Moved {
            channel: channel.to_owned(),
            before: one.id,
            now: now.clone(),
        });

        now
    }

    fn channel(&mut self, streamer: &mut Map<String, Value>) -> Result<Vec<String>, DatabaseError> {
        let login = streamer
            .get("login")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let mut listed = Vec::new();

        if let Some(id) = self.taken(streamer)? {
            self.real.push((login.clone(), id.clone()));
            listed.push(id);
        }

        let tried: Vec<ChannelVirtual> = streamer
            .remove(VIRTUAL)
            .map(serde_json::from_value)
            .transpose()
            .map_err(settings_read)?
            .unwrap_or_default();

        for one in tried {
            let id = self.virtual_one(&login, &listed, one);

            listed.push(id);
        }

        Ok(listed)
    }

    fn taken(&mut self, options: &mut Map<String, Value>) -> Result<Option<String>, DatabaseError> {
        Ok(options
            .remove(PREDICTIONS)
            .map(serde_json::from_value)
            .transpose()
            .map_err(settings_read)?
            .and_then(|settings| self.real(settings)))
    }
}

// ! None once the account has its strategies.
fn take(settings: &mut Value) -> Result<Option<Upgrade>, DatabaseError> {
    let Some(points) = settings
        .get_mut(POINTS)
        .and_then(Value::as_object_mut)
        .filter(|points| !points.contains_key(STRATEGIES))
    else {
        return Ok(None);
    };
    let mut upgrade = Upgrade::default();
    let mut channels = Vec::new();

    if let Some(streamers) = points.get_mut("streamers").and_then(Value::as_array_mut) {
        for streamer in streamers.iter_mut().filter_map(Value::as_object_mut) {
            let listed = upgrade.channel(streamer)?;

            channels.push((
                streamer
                    .get("login")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                listed.clone(),
            ));
            streamer.insert(STRATEGIES.to_owned(), listed.into());
        }
    }

    let mut followed = Vec::new();

    if let Some(options) = points
        .get_mut("follow_sync")
        .and_then(|sync| sync.get_mut("options"))
        .and_then(Value::as_object_mut)
    {
        followed.extend(upgrade.taken(options)?);
        options.insert(STRATEGIES.to_owned(), followed.clone().into());
    }

    upgrade.own = channels
        .into_iter()
        .filter(|(_, listed)| *listed != followed)
        .map(|(login, _)| login)
        .collect();
    points.insert(
        STRATEGIES.to_owned(),
        serde_json::to_value(&upgrade.strategies).map_err(settings_read)?,
    );

    Ok(Some(upgrade))
}

fn has_table(connection: &Connection, name: &str) -> Result<bool, DatabaseError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [name],
        |row| row.get(0),
    )?)
}

// ! The titles and the odds of the ones the prediction history kept as well.
fn move_virtual_bets(
    connection: &Connection,
    account_id: &str,
    moved: &Moved,
) -> Result<(), DatabaseError> {
    connection.execute(
        "INSERT OR IGNORE INTO strategy_bet(account_id, strategy_id, prediction_id, real, channel,
                                            at, title, outcome, pick, odds, stake, result, payout,
                                            settled_at)
         SELECT v.account_id, ?3, v.prediction_id, 0, ?4, v.placed_at, p.title, v.outcome, o.title,
                o.bet_odds, v.stake, v.result, v.payout, v.settled_at
         FROM virtual_bet v
         LEFT JOIN prediction p ON p.account_id = v.account_id AND p.id = v.prediction_id
         LEFT JOIN prediction_outcome o
             ON o.account_id = v.account_id AND o.prediction_id = v.prediction_id
                AND o.id = v.outcome
         WHERE v.account_id = ?1 AND v.strategy_id = ?2",
        params![account_id, moved.before, moved.now, moved.channel],
    )?;

    Ok(())
}

// ! A bet placed by hand names no rule: it is none of the app's. A stake still counted waits for its
// result; any other without one never got it.
//
// Every channel at once: the predictions are not indexed by channel, and an account may hold a
// million of them. `CROSS JOIN` keeps them the table that is walked.
fn tell_real_bets(
    connection: &Connection,
    account_id: &str,
    told: &[(String, String)],
) -> Result<(), DatabaseError> {
    if told.is_empty() {
        return Ok(());
    }

    connection.execute_batch(
        "DROP TABLE IF EXISTS temp.told_under;
         CREATE TEMP TABLE told_under (
             channel     TEXT PRIMARY KEY,
             strategy_id TEXT NOT NULL
         ) WITHOUT ROWID;",
    )?;

    {
        let mut tell =
            connection.prepare("INSERT OR IGNORE INTO temp.told_under VALUES (?1, ?2)")?;

        for (channel, strategy_id) in told {
            tell.execute([channel, strategy_id])?;
        }
    }

    connection.execute(
        "INSERT OR IGNORE INTO strategy_bet(account_id, strategy_id, prediction_id, real, channel,
                                            at, title, outcome, pick, odds, stake, result, payout,
                                            settled_at)
         SELECT p.account_id, t.strategy_id, p.id, 1, p.channel, COALESCE(p.bet_at, p.created_at), p.title,
                p.pick, o.title, o.bet_odds, p.stake, p.result,
                CASE WHEN p.result IS NOT NULL THEN COALESCE(p.payout, 0) END,
                CASE WHEN p.result IS NOT NULL OR NOT EXISTS (
                         SELECT 1 FROM prediction_stake s
                         WHERE s.account_id = p.account_id AND s.prediction_id = p.id)
                     THEN COALESCE(p.ended_at, p.created_at + p.window_seconds * 1000) END
         FROM prediction p
         CROSS JOIN temp.told_under t ON t.channel = p.channel
         LEFT JOIN prediction_outcome o
             ON o.account_id = p.account_id AND o.prediction_id = p.id AND o.id = p.pick
         WHERE p.account_id = ?1 AND p.strategy IS NOT NULL AND p.stake IS NOT NULL",
        [account_id],
    )?;
    connection.execute(
        "INSERT OR IGNORE INTO strategy_bet(account_id, strategy_id, prediction_id, real, channel,
                                            at, outcome, stake)
         SELECT s.account_id, t.strategy_id, s.prediction_id, 1, s.channel, s.placed_at, s.outcome,
                s.stake
         FROM prediction_stake s
         CROSS JOIN temp.told_under t ON t.channel = s.channel
         WHERE s.account_id = ?1",
        [account_id],
    )?;
    connection.execute(
        "INSERT OR IGNORE INTO strategy_bet(account_id, strategy_id, prediction_id, real, channel,
                                            at, title, skip)
         SELECT p.account_id, t.strategy_id, p.id, 1, p.channel, COALESCE(p.bet_at, p.created_at),
                p.title, json_object('skip', p.skip)
         FROM prediction p
         CROSS JOIN temp.told_under t ON t.channel = p.channel
         WHERE p.account_id = ?1 AND p.stake IS NULL
           AND p.skip IS NOT NULL AND p.skip <> 'PREDICTIONS_OFF'",
        [account_id],
    )?;
    connection.execute_batch("DROP TABLE temp.told_under;")?;

    Ok(())
}

// ! « Add the channels I follow » leaves alone what was changed by hand on a channel: the bets were
// options one by one there, they are one now.
fn follow_marks(
    connection: &Connection,
    account_id: &str,
    own: &HashSet<String>,
) -> Result<(), DatabaseError> {
    let state: Option<String> = connection
        .query_row(
            "SELECT state FROM follow_sync WHERE account_id = ?1",
            [account_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(state) = state else {
        return Ok(());
    };
    let read = |error| unreadable("the followed channels", error);
    let mut state: Value = serde_json::from_str(&state).map_err(read)?;
    let Some(marks) = state.get_mut("marks").and_then(Value::as_object_mut) else {
        return Ok(());
    };

    for (login, mark) in marks {
        let Some(mark) = mark
            .as_object_mut()
            .filter(|mark| mark.get("state").and_then(Value::as_str) == Some("ADDED"))
        else {
            continue;
        };
        let mut paths: Vec<Value> = mark
            .remove("own")
            .and_then(|own| match own {
                Value::Array(own) => Some(own),
                _ => None,
            })
            .unwrap_or_default();

        paths.retain(|path| {
            !path
                .as_str()
                .is_some_and(|path| path.starts_with("predictions."))
        });

        if own.contains(login) {
            paths.push(STRATEGIES.into());
        }

        mark.insert("own".to_owned(), paths.into());
    }

    connection.execute(
        "UPDATE follow_sync SET state = ?2 WHERE account_id = ?1",
        params![account_id, serde_json::to_string(&state).map_err(read)?],
    )?;

    Ok(())
}

// ! `settings`: the account's own, as stored, in the app's current shape but for its bets. True when
// they changed and are to be written.
pub fn upgrade_account(
    connection: &Connection,
    account_id: &str,
    settings: &mut Value,
) -> Result<bool, DatabaseError> {
    let Some(upgrade) = take(settings)? else {
        return Ok(false);
    };

    if has_table(connection, "virtual_bet")? {
        for moved in &upgrade.virtual_bets {
            move_virtual_bets(connection, account_id, moved)?;
        }
    }

    tell_real_bets(connection, account_id, &upgrade.real)?;

    follow_marks(connection, account_id, &upgrade.own)?;

    Ok(true)
}

// ! Whether opening the folder rewrites an account's settings, with channels or without: a copy goes
// first, as an older version refuses the folder afterwards.
pub fn changes_bets(connection: &Connection) -> Result<bool, DatabaseError> {
    if !has_table(connection, "account")? {
        return Ok(false);
    }

    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM account
                       WHERE CASE WHEN json_valid(settings)
                             THEN json_type(settings, '$.channel_points.strategies') IS NULL
                             ELSE FALSE END)",
        [],
        |row| row.get(0),
    )?)
}

// ! Inside the open's transaction, once the tables are there. Settings that are no JSON are left as
// they are: the read of the accounts tells of them.
pub fn upgrade(connection: &Connection) -> Result<(), DatabaseError> {
    super::bets::add_settings_version(connection)?;

    let accounts: Vec<(String, String)> = connection
        .prepare(
            "SELECT id, settings FROM account
             WHERE CASE WHEN json_valid(settings)
                   THEN json_type(settings, '$.channel_points.strategies') IS NULL
                   ELSE FALSE END",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;

    for (id, settings) in accounts {
        let mut settings: Value = serde_json::from_str(&settings).map_err(settings_read)?;

        if upgrade_account(connection, &id, &mut settings)? {
            connection.execute(
                "UPDATE account SET settings = ?2 WHERE id = ?1",
                params![id, settings.to_string()],
            )?;
        }
    }

    connection.execute_batch("DROP TABLE IF EXISTS virtual_bet")?;

    Ok(())
}
