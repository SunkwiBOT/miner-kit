// ! Holds the system awake while `Rule` says so, never against the user's own « Suspend ». Each hold ends with the process, however it ends: on Linux the
// bus connection or the file it lives on closes, Windows clears it with its thread and macOS with
// its process.

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use starship_battery::State;
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::keep_awake::{Farming, KeepAwakeSettings, KeepAwakeStatus, Power, Rule};

// ! A charger unplugged and the end of a gap between two streams are looked for this often.
const CHECK_EVERY: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Wanted {
    pub settings: KeepAwakeSettings,
    pub farming: Farming,
    // ! What the system shows beside the app's name as the reason it stays awake.
    pub reason: String,
}

trait System: Send + 'static {
    type Hold: Send + Sync;

    fn power(&self) -> impl Future<Output = Power> + Send;
    // ! Held until dropped.
    fn hold(&self, reason: &str) -> impl Future<Output = Result<Self::Hold, String>> + Send;
    // ! `false`: to ask for again, the hold being lost, a stopgap, or in the way of the user's own
    // suspend.
    fn stands(&self, hold: &Self::Hold) -> impl Future<Output = bool> + Send;
}

pub struct KeepAwake {
    wanted: watch::Sender<Wanted>,
    refused: Arc<AtomicBool>,
    stop: CancellationToken,
}

impl KeepAwake {
    // ! `answered` hears whether the system refused, each time it was asked.
    pub fn start(app: &'static str, answered: impl Fn(bool) + Send + 'static) -> Self {
        let (wanted, receiver) = watch::channel(Wanted::default());
        let refused = Arc::new(AtomicBool::new(false));
        let stop = CancellationToken::new();
        let told = {
            let refused = refused.clone();

            move |refusal: bool| {
                refused.store(refusal, Ordering::Relaxed);
                answered(refusal);
            }
        };

        tokio::spawn(
            stop.clone()
                .run_until_cancelled_owned(run(Computer { app }, receiver, told)),
        );

        Self {
            wanted,
            refused,
            stop,
        }
    }

    pub fn set(&self, wanted: Wanted) {
        self.wanted.send_if_modified(|current| {
            let changed = *current != wanted;

            *current = wanted;

            changed
        });
    }

    pub async fn status(&self) -> KeepAwakeStatus {
        KeepAwakeStatus {
            battery: power().await.battery,
            refused: self.refused.load(Ordering::Relaxed),
        }
    }

    // ! For good: an account still ending its work holds nothing any more.
    pub fn stop(&self) {
        self.stop.cancel();
    }
}

async fn run<S: System>(
    system: S,
    mut wanted: watch::Receiver<Wanted>,
    answered: impl Fn(bool) + Send,
) {
    let mut rule = Rule::default();
    let mut held: Option<S::Hold> = None;
    // ! A refusal stands until the hold is no longer wanted: the system is not asked again and again.
    let mut asked = false;

    loop {
        let now = wanted.borrow_and_update().clone();
        let running = now.settings.enabled && now.farming != Farming::Stopped;
        let power = if running && now.settings.not_on_battery {
            system.power().await
        } else {
            Power::default()
        };

        let holds = rule.holds(now.settings, now.farming, power, Instant::now().into_std());

        if !holds {
            held = None;
            asked = false;
        } else if let Some(hold) = &held {
            asked = system.stands(hold).await;
        }

        // ! The one held until now is let go only once the system has answered.
        if holds && !asked {
            asked = true;

            match system.hold(&now.reason).await {
                Ok(hold) => {
                    held = Some(hold);
                    answered(false);
                }
                Err(error) => {
                    held = None;
                    tracing::warn!("the system refused to stay awake: {error}");
                    answered(true);
                }
            }
        }

        tokio::select! {
            changed = wanted.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            () = tokio::time::sleep(CHECK_EVERY), if running => {}
        }
    }
}

struct Computer {
    app: &'static str,
}

impl System for Computer {
    type Hold = hold::Hold;

    fn power(&self) -> impl Future<Output = Power> + Send {
        power()
    }

    fn hold(&self, reason: &str) -> impl Future<Output = Result<Self::Hold, String>> + Send {
        hold::take(self.app, reason.to_owned())
    }

    fn stands(&self, hold: &Self::Hold) -> impl Future<Output = bool> + Send {
        hold.stands()
    }
}

async fn power() -> Power {
    tokio::task::spawn_blocking(|| match read_power() {
        Ok(power) => power,
        Err(error) => {
            tracing::debug!(%error, "battery not read");

            Power::default()
        }
    })
    .await
    .unwrap_or_default()
}

fn read_power() -> starship_battery::Result<Power> {
    let batteries = starship_battery::Manager::new()?.batteries()?;

    Ok(power_of(
        batteries.map(|battery| battery.map(|battery| battery.state())),
    ))
}

// ! One that cannot be read counts as in use: a computer is never kept awake until it is empty.
fn power_of(batteries: impl Iterator<Item = starship_battery::Result<State>>) -> Power {
    batteries.fold(Power::default(), |power, state| Power {
        battery: true,
        discharging: power.discharging
            | match state {
                Ok(state) => state == State::Discharging,
                Err(error) => {
                    tracing::debug!(%error, "a battery could not be read");

                    true
                }
            },
    })
}

#[cfg(all(unix, not(target_os = "macos")))]
mod hold {
    use std::collections::HashMap;
    use std::future::Future;
    use std::pin::Pin;
    use std::time::Duration;

    use zbus::export::futures_core::Stream;
    use zbus::{
        Connection, MatchRule, MessageStream, OwnedFd, OwnedObjectPath, OwnedVariant, Variant,
    };

    const BUS: &str = "org.freedesktop.DBus";
    const BUS_PATH: &str = "/org/freedesktop/DBus";
    const PORTAL: &str = "org.freedesktop.portal.Desktop";
    const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
    const LOGIND: &str = "org.freedesktop.login1";
    const LOGIND_PATH: &str = "/org/freedesktop/login1";
    const LOGIND_MANAGER: &str = "org.freedesktop.login1.Manager";
    const GNOME_SESSION: &str = "org.gnome.SessionManager";
    const XFCE_POWER_MANAGER: &str = "org.xfce.PowerManager";
    // ! The portal's « Suspend » flag alone: « Idle » would keep the screen on too.
    const SUSPEND: u32 = 4;
    const ANSWERED: u32 = 0;
    const NO_ANSWER: &str = "no answer";
    // ! For each service, its whole answer included: one that hangs gives way to the next.
    const ANSWER_WAIT: Duration = Duration::from_secs(3);
    // ! GNOME takes its own lock just after the portal's answer.
    const SETTLE: Duration = Duration::from_secs(1);

    // ! The portal lets go once the connection that asked closes, logind once its file does.
    pub enum Hold {
        Portal {
            connection: Connection,
            // ! The process that took it, by its own name on the bus: another one knows nothing of it.
            owner: String,
        },
        Logind {
            _lock: OwnedFd,
            // ! Only until the portal answers: GNOME looks at no other hold.
            stopgap: bool,
        },
    }

    impl Hold {
        pub async fn stands(&self) -> bool {
            let (connection, owner) = match self {
                Self::Portal { connection, owner } => (connection, owner),
                Self::Logind { stopgap, .. } => return !stopgap,
            };

            within(async {
                let current = ask_bus::<String>(connection, "GetNameOwner", PORTAL).await;

                current.as_ref() == Ok(owner) && !blocks_suspend(connection).await
            })
            .await
            .unwrap_or(false)
        }
    }

    pub async fn take(app: &'static str, reason: String) -> Result<Hold, String> {
        if within(xfce()).await == Some(true) {
            return Err("XFCE: a hold would keep the screen on too".to_owned());
        }

        let answer = within(portal(&reason)).await;
        let stopgap = answer.is_none();
        let refusal = match answer {
            // ! GNOME sleeps on its own terms: no other hold would keep it awake.
            Some(Ok(hold)) if !hold.stands().await => {
                return Err("desktop portal: its hold is lost or blocks the user's suspend".into());
            }
            Some(Ok(hold)) => return Ok(hold),
            Some(Err(error)) => error,
            None => NO_ANSWER.to_owned(),
        };

        within(logind(app, &reason))
            .await
            .unwrap_or_else(|| Err(NO_ANSWER.to_owned()))
            .map(|lock| Hold::Logind {
                _lock: lock,
                stopgap,
            })
            .map_err(|error| format!("desktop portal: {refusal}; logind: {error}"))
    }

    // ! `None`: no answer in time.
    async fn within<T>(attempt: impl Future<Output = T>) -> Option<T> {
        tokio::time::timeout(ANSWER_WAIT, attempt).await.ok()
    }

    // ! Its power manager knows one hold only, for the sleep, the screen and the screensaver alike.
    async fn xfce() -> bool {
        let Ok(session) = Connection::session().await else {
            return false;
        };

        ask_bus(&session, "NameHasOwner", XFCE_POWER_MANAGER)
            .await
            .unwrap_or(false)
    }

    fn failed(error: zbus::Error) -> String {
        error.to_string()
    }

    async fn portal(reason: &str) -> Result<Hold, String> {
        let connection = Connection::session().await.map_err(failed)?;
        let rule = MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface("org.freedesktop.portal.Request")
            .member("Response")
            .build()
            .map_err(failed)?;
        // ! Listening before asking: the answer can come before the call returns.
        let mut answers = MessageStream::for_match_rule(rule, &connection, None)
            .await
            .map_err(failed)?;
        let options = HashMap::from([("reason", Variant::from(reason))]);
        let reply = connection
            .call_method(
                Some(PORTAL),
                PORTAL_PATH,
                Some("org.freedesktop.portal.Inhibit"),
                "Inhibit",
                &("", SUSPEND, options),
            )
            .await
            .map_err(failed)?;
        let request: OwnedObjectPath = reply.body().deserialize().map_err(failed)?;

        match answer(&mut answers, &request).await {
            Some(ANSWERED) => Ok(Hold::Portal {
                owner: reply
                    .header()
                    .sender()
                    .map(|sender| sender.to_string())
                    .unwrap_or_default(),
                connection,
            }),
            Some(code) => Err(format!("refused (response {code})")),
            None => Err("connection lost".to_owned()),
        }
    }

    async fn answer(answers: &mut MessageStream, request: &OwnedObjectPath) -> Option<u32> {
        loop {
            let next = std::future::poll_fn(|cx| Pin::new(&mut *answers).poll_next(cx)).await?;
            let Ok(message) = next else {
                return None;
            };

            if message.header().path().map(|path| path.as_str()) != Some(request.as_str()) {
                continue;
            }

            let body = message.body();
            let (code, _) = body
                .deserialize::<(u32, HashMap<String, OwnedVariant>)>()
                .ok()?;

            return Some(code);
        }
    }

    // ! Where no portal answers: « idle » stops the system's own sleep, never the
    // user's.
    async fn logind(app: &str, reason: &str) -> Result<OwnedFd, String> {
        let connection = Connection::system().await.map_err(failed)?;
        let reply = connection
            .call_method(
                Some(LOGIND),
                LOGIND_PATH,
                Some(LOGIND_MANAGER),
                "Inhibit",
                &("idle", app, reason, "block"),
            )
            .await
            .map_err(failed)?;

        reply.body().deserialize().map_err(failed)
    }

    // ! GNOME before 50 turns the portal's hold into a « sleep » lock of logind's, which since
    // systemd 257 (the first to know weak locks) stops the user's own « Suspend » too.
    async fn blocks_suspend(session: &Connection) -> bool {
        let Ok(gnome) = ask_bus::<u32>(session, "GetConnectionUnixProcessID", GNOME_SESSION).await
        else {
            return false;
        };

        tokio::time::sleep(SETTLE).await;

        strong_sleep_lock(gnome).await.unwrap_or(false)
    }

    async fn strong_sleep_lock(process: u32) -> zbus::Result<bool> {
        let system = Connection::system().await?;

        if system
            .call_method(
                Some(LOGIND),
                LOGIND_PATH,
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(LOGIND_MANAGER, "BlockWeakInhibited"),
            )
            .await
            .is_err()
        {
            return Ok(false);
        }

        let reply = system
            .call_method(
                Some(LOGIND),
                LOGIND_PATH,
                Some(LOGIND_MANAGER),
                "ListInhibitors",
                &(),
            )
            .await?;
        let locks: Vec<(String, String, String, String, u32, u32)> = reply.body().deserialize()?;

        Ok(locks.iter().any(|(what, _, _, mode, _, holder)| {
            *holder == process && mode == "block" && what.split(':').any(|what| what == "sleep")
        }))
    }

    async fn ask_bus<T>(connection: &Connection, method: &str, name: &str) -> Result<T, String>
    where
        T: serde::de::DeserializeOwned + zbus::Type,
    {
        let reply = connection
            .call_method(Some(BUS), BUS_PATH, Some(BUS), method, &(name,))
            .await
            .map_err(failed)?;

        reply.body().deserialize_ignore_signature().map_err(failed)
    }
}

#[cfg(any(windows, target_os = "macos"))]
mod hold {
    use std::sync::mpsc;

    use tokio::sync::oneshot;

    // ! Windows ties the hold to the thread that asked for it: one thread takes it, waits for this
    // sender to go, and lets go.
    pub struct Hold {
        _release: mpsc::Sender<()>,
    }

    impl Hold {
        pub async fn stands(&self) -> bool {
            true
        }
    }

    pub async fn take(app: &'static str, reason: String) -> Result<Hold, String> {
        let (release, released) = mpsc::channel();
        let (answer, answered) = oneshot::channel();

        std::thread::Builder::new()
            .name("keep-awake".to_owned())
            .spawn(move || {
                let taken = keepawake::Builder::default()
                    .idle(true)
                    .app_name(app)
                    .reason(reason)
                    .create();
                let (awake, outcome) = match taken {
                    Ok(awake) => (Some(awake), Ok(())),
                    Err(error) => (None, Err(error.to_string())),
                };

                if answer.send(outcome).is_ok() && awake.is_some() {
                    let _ = released.recv();
                }
            })
            .map_err(|error| error.to_string())?;

        answered
            .await
            .map_err(|_| "the thread that holds the system ended".to_owned())?
            .map(|()| Hold { _release: release })
    }
}
