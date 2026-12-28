// ! When a day's summary is due. One a day at most, whatever happens at its hour: the day is marked
// in the store before anything is sent.

use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use super::SummarySettings;

// ! How far back a day the computer missed is looked for.
const MISSED_MAX_DAYS: i64 = 31;
// ! A clock put back, or a zone further west, makes the day told one or two days ahead; further, it
// was a clock once set wrong.
const AHEAD_MAX_DAYS: i64 = 2;
const HALF_A_DAY: SignedDuration = SignedDuration::from_hours(12);

pub const MINUTES_OF_DAY: u16 = 24 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Told {
    // ! The last day whose summary went out, or was not worth sending.
    pub day: Option<Date>,
    // ! Up to when it counted: the next one never goes back before it.
    pub until: Option<Timestamp>,
    // ! `day` had none: the summary was turned on, or moved, once its hour was past.
    pub skipped: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Due {
    pub day: Date,
    // ! The day it speaks of, the one its date says: in the morning, the day before.
    pub about: Date,
    pub since: Timestamp,
    pub until: Timestamp,
    // ! The computer was off, or asleep, from its hour to midnight.
    pub missed: bool,
}

impl Due {
    pub fn told(&self) -> Told {
        Told {
            day: Some(self.day),
            until: Some(self.until),
            skipped: false,
        }
    }
}

fn zone_of(settings: &SummarySettings) -> TimeZone {
    crate::tz::parse(&settings.time_zone).unwrap_or(TimeZone::UTC)
}

// ! An hour a clock change skips is the one right after it; one it plays twice, the first.
fn hour_on(day: Date, settings: &SummarySettings, zone: &TimeZone) -> Option<Timestamp> {
    let time = Time::new(
        i8::try_from(settings.minutes / 60).ok()?,
        i8::try_from(settings.minutes % 60).ok()?,
        0,
        0,
    )
    .ok()?;

    day.to_datetime(time)
        .to_zoned(zone.clone())
        .ok()
        .map(|at| at.timestamp())
}

impl Told {
    fn covers(&self, day: Date) -> bool {
        self.day.is_some_and(|told| {
            told >= day
                && day
                    .checked_add(AHEAD_MAX_DAYS.days())
                    .is_ok_and(|last| told <= last)
        })
    }

    // ! Today's once its hour is past, else yesterday's if it never came: a computer off every evening
    // gets its summary the next morning.
    pub fn due(&self, settings: &SummarySettings, now: Timestamp) -> Option<Due> {
        if !settings.enabled {
            return None;
        }

        let zone = zone_of(settings);
        let today = now.to_zoned(zone.clone()).date();
        let hour = hour_on(today, settings, &zone)?;
        let yesterday = today.yesterday().ok()?;

        if now < hour {
            return (!self.covers(yesterday))
                .then(|| self.of(yesterday, true, settings, &zone))
                .flatten();
        }

        if self.covers(today) {
            return None;
        }

        self.of(today, false, settings, &zone)
    }

    // ! From its hour the day before to its hour, late or not: one day, that no other one counts.
    fn of(
        &self,
        day: Date,
        missed: bool,
        settings: &SummarySettings,
        zone: &TimeZone,
    ) -> Option<Due> {
        let until = hour_on(day, settings, zone)?;
        let start = hour_on(day.yesterday().ok()?, settings, zone)?;

        Some(Due {
            day,
            about: (until - HALF_A_DAY).to_zoned(zone.clone()).date(),
            since: self
                .until
                .filter(|told| *told < until)
                .map_or(start, |told| told.max(start)),
            until,
            missed,
        })
    }

    // ! The missed day before that one: nothing happens on a computer off for days, and only the last
    // day with something to tell is sent.
    pub fn missed_before(&self, due: &Due, settings: &SummarySettings) -> Option<Due> {
        let day = due.day.yesterday().ok()?;
        let told = self.day?;

        (due.missed && told < day && told.checked_add(MISSED_MAX_DAYS.days()).ok()? >= day)
            .then(|| self.of(day, true, settings, &zone_of(settings)))
            .flatten()
    }

    // ! Turned on, or moved to another hour, once that hour is past: from the next one, never at once.
    // A day only skipped so is due again when its hour is moved ahead of now.
    pub fn rescheduled(
        &self,
        before: &SummarySettings,
        after: &SummarySettings,
        now: Timestamp,
    ) -> Option<Self> {
        let moved = !before.enabled
            || before.minutes != after.minutes
            || before.time_zone != after.time_zone;

        if !after.enabled || !moved {
            return None;
        }

        let known = if self.skipped {
            Self {
                day: self.day.and_then(|day| day.yesterday().ok()),
                skipped: false,
                ..*self
            }
        } else {
            *self
        };

        match known.due(after, now) {
            Some(due) => Some(Self {
                day: Some(due.day),
                until: self.until,
                skipped: true,
            }),
            None => self.skipped.then_some(known),
        }
    }
}
