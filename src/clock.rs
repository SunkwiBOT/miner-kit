// ! This machine's clock measured against the servers' own: every answer's
// `Date` header refines one estimate of the drift, applied wherever a
// comparison is against a value a server itself stamped (a live list's read
// time, a claim's award time) instead of a silently drifting local clock.
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use jiff::{SignedDuration, Timestamp};

use crate::sync::locked;

// ! Past this mismatch, the local clock is wrong enough to tell the user
// about once: a live list always judged stale, a channel flip-flopping
// live/offline, a claim never confirmed within its tolerance.
pub const SKEW_WARN: SignedDuration = SignedDuration::from_mins(2);

// ! A farming loop runs at least every few tens of seconds: a wall-clock gap
// past this between two of its passes means the process did not run in
// between (the machine slept, or the loop was held up), not that it was slow.
pub const SLEEP_JUMP: SignedDuration = SignedDuration::from_mins(2);

const HEADER_RESOLUTION: SignedDuration = SignedDuration::from_secs(1);

pub struct Clock {
    offset_ms: AtomicI64,
    // ! The device's drift is told once per episode, by whichever caller
    // notices it first, and cleared once the clock is close again.
    skew_told: AtomicBool,
}

static SHARED: Clock = Clock::new();

// ! The machine's one clock: every account and every server answer share it.
pub fn shared() -> &'static Clock {
    &SHARED
}

impl Clock {
    pub const fn new() -> Self {
        Self {
            offset_ms: AtomicI64::new(0),
            skew_told: AtomicBool::new(false),
        }
    }

    // ! Fed an answer's raw `Date` header; one the server did not send, or
    // one this build cannot parse, leaves the last known offset untouched.
    pub fn observe_date_header(&self, header: &str) {
        self.observe_date_header_at(header, Timestamp::now());
    }

    fn observe_date_header_at(&self, header: &str, local_now: Timestamp) {
        let Some(offset) = skew_from_header(header, local_now) else {
            return;
        };

        let millis = i64::try_from(offset.as_millis()).unwrap_or(i64::MAX);

        self.offset_ms.store(millis, Ordering::Relaxed);
    }

    // ! The measured skew: added to `Timestamp::now()`, it lands on the servers' time.
    pub fn offset(&self) -> SignedDuration {
        SignedDuration::from_millis(self.offset_ms.load(Ordering::Relaxed))
    }

    // ! `Timestamp::now()` corrected by the measured skew: use this wherever
    // the comparison is against a value a server itself stamped.
    pub fn corrected_now(&self) -> Timestamp {
        Timestamp::now() + self.offset()
    }

    // ! The latest the servers' time can be now: a `Date` header is cut to the
    // second and read a moment after it was written. For a deadline a server
    // enforces (a prediction's close), better early than late.
    pub fn latest_now(&self) -> Timestamp {
        self.corrected_now() + HEADER_RESOLUTION
    }

    // ! `Some` once per drift episode, to the first caller only: the device
    // has one clock, so its drift is one alert, however many accounts see it.
    pub fn skew_to_tell(&self) -> Option<SignedDuration> {
        let offset = self.offset();

        if offset.abs() <= SKEW_WARN {
            self.skew_told.store(false, Ordering::Relaxed);

            return None;
        }

        (!self.skew_told.swap(true, Ordering::Relaxed)).then_some(offset)
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

// ! The skew a `Date` header reveals against the local clock at the time it
// was read: `None` for a header the server did not send, or one this build
// cannot parse.
fn skew_from_header(header: &str, local_now: Timestamp) -> Option<SignedDuration> {
    let server = jiff::fmt::rfc2822::parse(header).ok()?;

    Some(server.timestamp().duration_since(local_now))
}

// ! Detects a suspend from the wall clock alone: the monotonic clock keeps
// counting through sleep on some systems (Windows) and stops on others, so
// only the wall-clock gap between two passes of a loop that runs every few
// seconds tells, everywhere, that the process did not run in between.
#[derive(Debug, Default)]
pub struct SleepWatch {
    last: Option<Timestamp>,
}

impl SleepWatch {
    // ! Called once per pass with the wall clock: `Some(gap)` when the time
    // since the previous pass is past `SLEEP_JUMP`.
    pub fn woke(&mut self, now: Timestamp) -> Option<SignedDuration> {
        let gap = self.last.map(|last| now.duration_since(last));

        self.last = Some(now);

        gap.filter(|gap| *gap > SLEEP_JUMP)
    }
}

// ! Windows counts the time asleep in its monotonic clock, the other systems do not.
const MONOTONIC_COUNTS_SLEEP: bool = cfg!(windows);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sleep {
    pub from: Timestamp,
    pub to: Timestamp,
}

#[derive(Debug, Default)]
struct Noticed {
    last: Option<(Timestamp, Instant)>,
    sleeps: Vec<Sleep>,
}

// ! The times this machine slept since the app started, one list for the whole app. The wall clock
// against the monotonic one: unlike `SleepWatch`, a loop held up by a slow answer is no sleep.
// ! One loop that waits for nothing else must `look` often: on Windows only its own silence tells.
#[derive(Debug, Default)]
pub struct Sleeps(Mutex<Noticed>);

impl Sleeps {
    pub fn look(&self) {
        self.look_at(Timestamp::now(), Instant::now());
    }

    pub fn look_at(&self, wall: Timestamp, monotonic: Instant) {
        let mut noticed = locked(&self.0);
        let Some((last_wall, last_monotonic)) = noticed.last.replace((wall, monotonic)) else {
            return;
        };
        let slept = slept(
            wall.duration_since(last_wall),
            SignedDuration::try_from(monotonic.saturating_duration_since(last_monotonic))
                .unwrap_or(SignedDuration::MAX),
            MONOTONIC_COUNTS_SLEEP,
        );

        if slept > SLEEP_JUMP {
            noticed.sleeps.push(Sleep {
                from: last_wall,
                to: last_wall + slept,
            });
        }
    }

    pub fn count(&self) -> usize {
        locked(&self.0).sleeps.len()
    }

    // ! Those a reader that already knows the `seen` first ones has not read yet.
    pub fn after(&self, seen: usize) -> Vec<Sleep> {
        locked(&self.0)
            .sleeps
            .get(seen..)
            .unwrap_or_default()
            .to_vec()
    }
}

fn slept(
    wall: SignedDuration,
    monotonic: SignedDuration,
    monotonic_counts_sleep: bool,
) -> SignedDuration {
    if monotonic_counts_sleep && monotonic > SLEEP_JUMP {
        return wall;
    }

    wall.saturating_sub(monotonic)
}
