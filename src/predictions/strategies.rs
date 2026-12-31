// ! Named strategies: the bet settings an account keeps under a name, each for the channels that list
// it, with virtual points or with real ones. A channel bets real points with one strategy at most:
// two would bet twice on one prediction.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::settings::PredictionSettings;

// ! Of those trying virtual points on one channel.
pub const VIRTUAL_STRATEGIES_MAX: usize = 5;
pub const STRATEGY_NAME_MAX_LENGTH: usize = 40;
pub const STRATEGY_ID_MAX_LENGTH: usize = 40;
pub const VIRTUAL_BALANCE_MIN: u32 = 100;
pub const VIRTUAL_BALANCE_MAX: u32 = 100_000_000;
pub const VIRTUAL_BALANCE_DEFAULT: u32 = 100_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "BetStrategyType"))]
pub struct BetStrategy {
    pub id: String,
    // ! Empty: the dashboard names it after its settings, in the user's language.
    pub name: String,
    // ! It bets the account's own channel points; else virtual ones.
    pub real: bool,
    // ! The virtual points it starts with on each of its channels.
    pub balance: u32,
    // ! `enabled` is the strategy's own switch.
    pub predictions: PredictionSettings,
}

impl Default for BetStrategy {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            real: false,
            balance: VIRTUAL_BALANCE_DEFAULT,
            predictions: PredictionSettings {
                enabled: true,
                ..PredictionSettings::default()
            },
        }
    }
}

impl BetStrategy {
    fn invalid_field(&self) -> Option<&'static str> {
        if self.id.is_empty() || self.id.len() > STRATEGY_ID_MAX_LENGTH {
            Some("strategies.id")
        } else if self.name.chars().count() > STRATEGY_NAME_MAX_LENGTH {
            Some("strategies.name")
        } else if !(VIRTUAL_BALANCE_MIN..=VIRTUAL_BALANCE_MAX).contains(&self.balance) {
            Some("strategies.balance")
        } else {
            self.predictions.invalid_field()
        }
    }
}

// ! The strategies among `ids`, in the order of the account's own list.
pub fn strategies_of<'a>(
    strategies: &'a [BetStrategy],
    ids: &'a [String],
) -> impl Iterator<Item = &'a BetStrategy> {
    strategies
        .iter()
        .filter(|strategy| ids.contains(&strategy.id))
}

// ! The one that bets real points on a channel listing `ids`.
pub fn real_strategy<'a>(strategies: &'a [BetStrategy], ids: &[String]) -> Option<&'a BetStrategy> {
    strategies
        .iter()
        .find(|strategy| strategy.real && ids.contains(&strategy.id))
}

pub fn virtual_strategies<'a>(
    strategies: &'a [BetStrategy],
    ids: &[String],
) -> Vec<&'a BetStrategy> {
    strategies
        .iter()
        .filter(|strategy| !strategy.real && ids.contains(&strategy.id))
        .collect()
}

// ! The first field out of its range, named as the API names it. `channels`: what each channel, and
// the ones to come, list.
pub fn invalid_strategies<'a>(
    strategies: &[BetStrategy],
    channels: impl Iterator<Item = &'a [String]>,
) -> Option<&'static str> {
    let kinds: HashMap<&str, bool> = strategies
        .iter()
        .map(|strategy| (strategy.id.as_str(), strategy.real))
        .collect();

    if kinds.len() < strategies.len() {
        return Some("strategies.id");
    }

    if let Some(field) = strategies.iter().find_map(BetStrategy::invalid_field) {
        return Some(field);
    }

    for ids in channels {
        let mut seen = HashSet::new();
        let mut real = 0;

        for id in ids {
            match kinds.get(id.as_str()) {
                Some(kind) if seen.insert(id) => real += usize::from(*kind),
                _ => return Some("streamers.strategies"),
            }
        }

        if real > 1 || ids.len() - real > VIRTUAL_STRATEGIES_MAX {
            return Some("streamers.strategies");
        }
    }

    None
}
