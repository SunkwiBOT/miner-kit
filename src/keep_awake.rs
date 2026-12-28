// ! Keeping the computer awake while accounts farm: what the user chose, and when it applies.
// The desktop app holds the system itself (`desktop::keep_awake`).

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

// ! A stream that ends leaves an account with nothing to watch for a moment, and a computer
// nobody touched for hours sleeps as soon as it is let go: the hold outlives such a gap.
const GAP: Duration = Duration::from_secs(5 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "KeepAwakeSettingsType")
)]
#[serde(default)]
pub struct KeepAwakeSettings {
    pub enabled: bool,
    pub not_on_battery: bool,
}

impl Default for KeepAwakeSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            not_on_battery: true,
        }
    }
}

// ! What the accounts do, the busiest one's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Farming {
    // ! Every account is paused, signed out or gone.
    #[default]
    Stopped,
    // ! Running, with nothing to watch right now.
    Waiting,
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Power {
    pub battery: bool,
    pub discharging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "KeepAwakeStatusType"))]
pub struct KeepAwakeStatus {
    pub battery: bool,
    // ! The system refused the last time it was asked.
    pub refused: bool,
}

#[derive(Debug, Default)]
pub struct Rule {
    farmed_at: Option<Instant>,
}

impl Rule {
    pub fn holds(
        &mut self,
        settings: KeepAwakeSettings,
        farming: Farming,
        power: Power,
        now: Instant,
    ) -> bool {
        match farming {
            Farming::Active => self.farmed_at = Some(now),
            Farming::Waiting => {}
            Farming::Stopped => self.farmed_at = None,
        }

        settings.enabled
            && !(settings.not_on_battery && power.discharging)
            && self
                .farmed_at
                .is_some_and(|at| now.saturating_duration_since(at) < GAP)
    }
}
