// ! Virtual strategies: the user's settings tried on the channel's real predictions with points that
// do not exist. This module is given predictions and a database, never a client: it has no way to
// spend a real point.

use std::collections::{HashMap, HashSet};

use jiff::{SignedDuration, Timestamp};
use rusqlite::params;

use super::bets::{self, Bet, LetGo, NoBet};
use super::decision::{bet_time, decide, odds_after, Around, Skip, Verdict};
use super::event::{PredictionEvent, ACTIVE, CANCELED};
use super::history::BetResult;
use super::strategies::BetStrategy;
use crate::sql::{Database, DatabaseError};

// ! A result never told (the app was closed, the channel ended its stream) gives the stake back.
const FORGOTTEN_AFTER: SignedDuration = SignedDuration::from_hours(24);

// ! What a stake is worth at the close, itself added to the pool the platform tells: the real pool
// never held it.
pub fn virtual_payout(event: &PredictionEvent, outcome_id: &str, stake: i64) -> (BetResult, i64) {
    payout(event, outcome_id, stake, stake)
}

// ! `beside`: what the pool the platform tells does not hold of the stake.
pub fn payout(
    event: &PredictionEvent,
    outcome_id: &str,
    stake: i64,
    beside: i64,
) -> (BetResult, i64) {
    match event.winning_outcome_id.as_deref() {
        _ if event.status == CANCELED => (BetResult::Refund, stake),
        Some(winner) if winner == outcome_id => {
            let odds = event
                .outcomes
                .iter()
                .position(|o| o.id == outcome_id)
                .map_or(1.0, |index| odds_after(event, index, beside));

            (BetResult::Win, (stake as f64 * odds).floor() as i64)
        }
        _ => (BetResult::Lose, 0),
    }
}

struct Open {
    event: PredictionEvent,
    channel: String,
    // ! Bet, or given up for good.
    decided: HashSet<String>,
    // ! Without a bet as the prediction stands: looked at again once it changes.
    waiting: HashSet<String>,
    // ! Whose bet time came while the prediction took bets.
    looked_at: HashSet<String>,
    // ! The reason last written for each: said again at every change, it would be a write each time.
    told: HashMap<String, Skip>,
}

impl Open {
    fn looks_at(&self, strategy: &BetStrategy) -> bool {
        strategy.predictions.enabled
            && !self.decided.contains(&strategy.id)
            && !self.waiting.contains(&strategy.id)
    }

    fn let_go<'a>(&'a self, strategy: &'a BetStrategy, why: NoBet) -> LetGo<'a> {
        LetGo {
            strategy_id: &strategy.id,
            real: false,
            channel: &self.channel,
            event: &self.event,
            why,
            settings: &strategy.predictions,
        }
    }

    fn tell(
        &mut self,
        database: &impl Database,
        account_id: &str,
        strategy: &BetStrategy,
        why: NoBet,
        now: Timestamp,
    ) -> Result<(), DatabaseError> {
        if self.told.get(&strategy.id) == Some(&why.skip) {
            return Ok(());
        }

        bets::write_no_bet(
            &database.connection(),
            account_id,
            &self.let_go(strategy, why),
            now,
        )?;
        self.told.insert(strategy.id.clone(), why.skip);

        Ok(())
    }

    // ! Closed before their bet time, as a real bet says it.
    fn missed(
        &self,
        database: &impl Database,
        account_id: &str,
        strategies: &[&BetStrategy],
        now: Timestamp,
    ) -> Result<(), DatabaseError> {
        for strategy in strategies {
            if strategy.predictions.enabled && !self.looked_at.contains(&strategy.id) {
                bets::write_no_bet(
                    &database.connection(),
                    account_id,
                    &self.let_go(strategy, NoBet::plain(Skip::ClosedBeforeBetTime)),
                    now,
                )?;
            }
        }

        Ok(())
    }
}

// ! An account's virtual strategies at work: fed every prediction its real bets are, and settled
// from the same final word.
#[derive(Default)]
pub struct VirtualBets {
    open: HashMap<String, Open>,
}

impl VirtualBets {
    // ! A prediction heard of again at `now`, the platform's time: kept while it takes bets, settled
    // once it has ended, whatever became of the strategies since. Gives those whose bet was settled.
    pub fn seen(
        &mut self,
        database: &impl Database,
        account_id: &str,
        channel: &str,
        strategies: &[&BetStrategy],
        event: &PredictionEvent,
        now: Timestamp,
    ) -> Result<Vec<String>, DatabaseError> {
        if event.status == ACTIVE {
            if let Some(open) = self.open.get_mut(&event.id) {
                open.event = event.clone();
                channel.clone_into(&mut open.channel);
                open.waiting.clear();
            } else if !strategies.is_empty() && now <= event.closes_at() {
                // ! Past its close the platform may still call it open: what each strategy did with
                // it is already let go, and nothing more can be bet.
                self.open.insert(
                    event.id.clone(),
                    Open {
                        event: event.clone(),
                        channel: channel.to_owned(),
                        decided: HashSet::new(),
                        waiting: HashSet::new(),
                        looked_at: HashSet::new(),
                        told: HashMap::new(),
                    },
                );
            }

            return Ok(Vec::new());
        }

        if let Some(open) = self.open.remove(&event.id) {
            open.missed(database, account_id, strategies, now)?;
        }

        if event.ended() {
            settle(database, account_id, event, now)
        } else {
            Ok(Vec::new())
        }
    }

    // ! The first moment one of them has to be looked at.
    pub fn next_at<'a>(
        &self,
        strategies: impl Fn(&str) -> Vec<&'a BetStrategy>,
    ) -> Option<Timestamp> {
        self.open
            .values()
            .flat_map(|open| {
                strategies(&open.channel)
                    .into_iter()
                    .filter(|one| open.looks_at(one))
                    .map(|one| bet_time(&open.event, &one.predictions))
            })
            .min()
    }

    pub fn channels(&self) -> impl Iterator<Item = &str> {
        self.open.values().map(|open| open.channel.as_str())
    }

    // ! Bets of every strategy due at `now`, the platform's time, and the strategies that placed one.
    // One that cannot bet yet, or whose channel is `closed` to bets, is looked at again when the
    // prediction next changes, as a real bet is.
    pub fn place_due<'a>(
        &mut self,
        database: &impl Database,
        account_id: &str,
        strategies: impl Fn(&str) -> Vec<&'a BetStrategy>,
        closed: impl Fn(&str) -> Option<Skip>,
        balance_of: impl Fn(&str, &BetStrategy) -> i64,
        now: Timestamp,
    ) -> Result<HashSet<String>, DatabaseError> {
        let mut placed = HashSet::new();
        let over: Vec<String> = self
            .open
            .iter()
            .filter(|(_, open)| now > open.event.closes_at())
            .map(|(id, _)| id.clone())
            .collect();

        for id in over {
            if let Some(open) = self.open.remove(&id) {
                open.missed(database, account_id, &strategies(&open.channel), now)?;
            }
        }

        for open in self.open.values_mut() {
            for strategy in strategies(&open.channel) {
                if !open.looks_at(strategy) || bet_time(&open.event, &strategy.predictions) > now {
                    continue;
                }

                open.looked_at.insert(strategy.id.clone());

                if let Some(skip) = closed(&open.channel) {
                    open.waiting.insert(strategy.id.clone());
                    open.tell(database, account_id, strategy, NoBet::plain(skip), now)?;

                    continue;
                }

                let balance = balance_of(&open.channel, strategy);
                let decision = match decide(
                    &open.event,
                    &strategy.predictions,
                    balance,
                    Around::default(),
                ) {
                    Verdict::Bet(decision) => decision,
                    verdict => {
                        if verdict.is_final(&strategy.predictions) {
                            open.decided.insert(strategy.id.clone());
                        } else {
                            open.waiting.insert(strategy.id.clone());
                        }

                        if let Some(why) = NoBet::of(&verdict, &strategy.predictions, balance) {
                            open.tell(database, account_id, strategy, why, now)?;
                        }

                        continue;
                    }
                };

                open.decided.insert(strategy.id.clone());
                bets::write_bet(
                    &database.connection(),
                    account_id,
                    &Bet {
                        strategy_id: &strategy.id,
                        real: false,
                        channel: &open.channel,
                        event: &open.event,
                        outcome_id: &decision.outcome_id,
                        stake: decision.points,
                        settings: &strategy.predictions,
                    },
                    now,
                )?;
                placed.insert(strategy.id.clone());
            }
        }

        Ok(placed)
    }
}

fn settle(
    database: &impl Database,
    account_id: &str,
    event: &PredictionEvent,
    now: Timestamp,
) -> Result<Vec<String>, DatabaseError> {
    let mut connection = database.connection();
    let transaction = connection.transaction()?;
    let bets: Vec<(String, String, i64, i64)> = transaction
        .prepare_cached(
            "SELECT strategy_id, outcome, stake, at FROM strategy_bet
             WHERE account_id = ?1 AND prediction_id = ?2 AND NOT real
               AND stake IS NOT NULL AND settled_at IS NULL",
        )?
        .query_map(params![account_id, event.id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?;

    for (strategy, outcome, stake, placed_at) in &bets {
        // ! Heard of late, the prediction had closed: a real bet would have been refused.
        let too_late = event
            .locked_at
            .is_some_and(|locked| *placed_at > locked.as_millisecond());
        let (result, payout) = if too_late {
            (BetResult::Refund, *stake)
        } else {
            virtual_payout(event, outcome, *stake)
        };

        transaction.execute(
            "UPDATE strategy_bet SET result = ?4, payout = ?5, settled_at = ?6
             WHERE account_id = ?1 AND strategy_id = ?2 AND prediction_id = ?3 AND NOT real",
            params![
                account_id,
                strategy,
                event.id,
                result.name(),
                payout,
                now.as_millisecond(),
            ],
        )?;
    }

    transaction.commit()?;

    Ok(bets.into_iter().map(|(strategy, ..)| strategy).collect())
}

// ! True when a bet was given back.
pub fn give_back_forgotten(
    database: &impl Database,
    account_id: &str,
    now: Timestamp,
) -> Result<bool, DatabaseError> {
    let given_back = database.connection().execute(
        "UPDATE strategy_bet SET result = ?3, payout = stake, settled_at = ?4
         WHERE account_id = ?1 AND NOT real AND stake IS NOT NULL AND settled_at IS NULL
           AND at < ?2",
        params![
            account_id,
            (now - FORGOTTEN_AFTER).as_millisecond(),
            BetResult::Refund.name(),
            now.as_millisecond(),
        ],
    )?;

    Ok(given_back > 0)
}
