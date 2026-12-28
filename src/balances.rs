// ! The live channels ranked by their channel points balance. The balances compared are kept as they
// were read, or the one watched would soon pass the next and each would take the other's place.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BalanceOrder {
    #[default]
    FewestFirst,
    MostFirst,
}

// ! A live channel, its balance unknown until it is read.
#[derive(Debug, Clone, Copy)]
pub struct LiveBalance<'a> {
    pub login: &'a str,
    pub broadcast_id: Option<&'a str>,
    pub balance: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Kept {
    broadcast_id: Option<String>,
    balance: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct KeptBalances(HashMap<String, Kept>);

impl KeptBalances {
    // ! Read again once a stream started, or a balance unknown until now came.
    pub fn follow<'a>(&mut self, live: impl Iterator<Item = LiveBalance<'a>> + Clone) {
        let news = live.clone().any(|channel| {
            self.0.get(channel.login).is_none_or(|kept| {
                kept.broadcast_id.as_deref() != channel.broadcast_id
                    || (kept.balance.is_none() && channel.balance.is_some())
            })
        });

        if news {
            self.read(live);
        }
    }

    // ! The plan made with them. They are compared as they are now only when that plan `fills` a
    // place that was not taken: two channels never keep taking each other's.
    pub fn plan<'a, P>(
        &mut self,
        live: impl Iterator<Item = LiveBalance<'a>> + Clone,
        planned: impl Fn(&Self) -> P,
        fills: impl Fn(&P) -> bool,
    ) -> P {
        self.follow(live.clone());

        let plan = planned(self);

        if fills(&plan) && self.read(live) {
            planned(self)
        } else {
            plan
        }
    }

    // ! `true` when a balance is not the one kept.
    pub fn read<'a>(&mut self, live: impl Iterator<Item = LiveBalance<'a>>) -> bool {
        let read = live
            .map(|channel| {
                let kept = Kept {
                    broadcast_id: channel.broadcast_id.map(str::to_owned),
                    balance: channel.balance,
                };

                (channel.login.to_owned(), kept)
            })
            .collect();
        let changed = self.0 != read;

        self.0 = read;

        changed
    }

    // ! The lower, the sooner it is watched. `None` for a balance not known yet.
    pub fn rank(&self, login: &str, order: BalanceOrder) -> Option<usize> {
        let balance = usize::try_from(self.0.get(login)?.balance?).unwrap_or(0);

        Some(match order {
            BalanceOrder::FewestFirst => balance,
            BalanceOrder::MostFirst => (usize::MAX - 1).saturating_sub(balance),
        })
    }
}
