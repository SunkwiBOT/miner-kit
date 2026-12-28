// ! The scheduled pauses to come (a daily quiet window): nothing is watched during one, so the time
// a campaign has left is counted around them.

use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};

use crate::tz::parse;

// ! In order, one after the other: a pause's start, then its end.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pauses(Vec<(Timestamp, Timestamp)>);

impl Pauses {
    // ! Every pause from `now` until `until`, the one under way included. `start` and `end` are
    // minutes past midnight in `time_zone`. A day whose clock change skips the whole pause has none.
    pub fn daily(now: Timestamp, until: Timestamp, time_zone: &str, start: u16, end: u16) -> Self {
        let zone = parse(time_zone).unwrap_or(TimeZone::UTC);
        let at = |day: Date, minutes: u16| {
            let hour = i8::try_from(minutes / 60).ok()?;
            let minute = i8::try_from(minutes % 60).ok()?;

            Some(
                day.to_datetime(Time::new(hour, minute, 0, 0).ok()?)
                    .to_zoned(zone.clone())
                    .ok()?
                    .timestamp(),
            )
        };
        let mut pauses = Vec::new();

        if start == end {
            return Self(pauses);
        }

        // ! One begun the day before may still be under way.
        let mut day = now.to_zoned(zone.clone()).date().yesterday().ok();

        while let Some(today) = day {
            day = today.tomorrow().ok();

            let last = if end < start { day } else { Some(today) };
            let Some((starts, ends)) = at(today, start).zip(last.and_then(|last| at(last, end)))
            else {
                break;
            };

            if starts >= until {
                break;
            }

            if ends > starts && ends > now {
                pauses.push((starts.max(now), ends));
            }
        }

        Self(pauses)
    }

    // ! The time left to watch between two moments.
    pub fn watched(&self, from: Timestamp, to: Timestamp) -> SignedDuration {
        let paused: SignedDuration = self
            .0
            .iter()
            .map(|&(starts, ends)| {
                ends.min(to)
                    .duration_since(starts.max(from))
                    .max(SignedDuration::ZERO)
            })
            .sum();

        (to.duration_since(from) - paused).max(SignedDuration::ZERO)
    }

    // ! The moment `watch` has been watched, starting at `from`.
    pub fn after(&self, from: Timestamp, watch: SignedDuration) -> Timestamp {
        let (mut at, mut left) = (from, watch);

        if left.is_zero() {
            return at;
        }

        for &(starts, ends) in self.0.iter().filter(|(_, ends)| *ends > from) {
            let free = starts.duration_since(at).max(SignedDuration::ZERO);

            if left <= free {
                break;
            }

            left -= free;
            at = ends;
        }

        at.checked_add(left).unwrap_or(Timestamp::MAX)
    }
}
