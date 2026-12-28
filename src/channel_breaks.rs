// ! The channels an account leaves for a while at its user's wish, by the platform's own id. The app
// stores them as they are: a restart keeps them.

use std::collections::BTreeMap;

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

pub const CHANNEL_BREAK_MINUTES: u32 = 30;
const CHANNEL_BREAK: SignedDuration = SignedDuration::from_mins(CHANNEL_BREAK_MINUTES as i64);

pub fn store_key(account_id: &str) -> String {
    format!("channel_breaks:{account_id}")
}

// ! Each until when.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChannelBreaks(BTreeMap<String, Timestamp>);

impl ChannelBreaks {
    pub fn begin(&mut self, channel_id: &str, now: Timestamp) {
        self.0.insert(channel_id.to_owned(), now + CHANNEL_BREAK);
    }

    pub fn holds(&self, channel_id: &str) -> bool {
        self.0.contains_key(channel_id)
    }

    // ! Whether one ended. One further than a break lasts comes from a clock set back since.
    pub fn expire(&mut self, now: Timestamp) -> bool {
        let before = self.0.len();

        self.0
            .retain(|_, until| *until > now && *until <= now + CHANNEL_BREAK);

        self.0.len() != before
    }

    pub fn without(&self, channel_id: &str) -> Self {
        let mut others = self.clone();

        others.0.remove(channel_id);

        others
    }

    // ! The channel left first comes first.
    pub fn oldest_first(&self) -> Vec<String> {
        let mut breaks: Vec<(&String, &Timestamp)> = self.0.iter().collect();

        breaks.sort_by_key(|(_, until)| **until);

        breaks.into_iter().map(|(id, _)| id.clone()).collect()
    }
}
