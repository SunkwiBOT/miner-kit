use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;

use reqwest::StatusCode;
use tokio::sync::mpsc::{self, error::TryRecvError};
use tokio::task::AbortHandle;
use tokio::time::Instant;

use super::{discord, Answer, Error, Layout, Notice, NotificationTarget, Result, Shared};
use crate::requests::RequestKind;

const QUEUE_MAX: usize = 500;
const ATTEMPTS: u32 = 6;
const BACKOFF: Duration = Duration::from_secs(2);
// ! A day's summary comes once: a cut at its hour is waited out, aside from the notices behind it.
const SUMMARY_PACE: Duration = Duration::from_secs(5 * 60);
const SUMMARY_PATIENCE: Duration = Duration::from_secs(6 * 60 * 60);
const RETRY_AFTER_MAX: Duration = Duration::from_secs(300);
const HOLD_MAX: Duration = Duration::from_secs(60 * 60);
// ! A burst (a "Claim all", several accounts at once) is gathered into one
// Discord message: it ends after a second without a new notification.
const GATHER_QUIET: Duration = Duration::from_secs(1);
const GATHER_MAX: Duration = Duration::from_secs(5);
// ! Telegram allows about one message a second in a chat.
const TELEGRAM_PACE: Duration = Duration::from_secs(1);
const LOSSES_SAID_AFTER: Duration = Duration::from_secs(60);

#[derive(Default)]
struct Counters {
    waiting: AtomicUsize,
    lost: AtomicUsize,
}

struct Queue {
    sender: mpsc::Sender<Notice>,
    counters: Arc<Counters>,
    task: AbortHandle,
}

// ! In the order of `NotificationTarget::ALL`, its declaration's.
pub(crate) struct Queues([Queue; NotificationTarget::ALL.len()]);

impl Queues {
    pub fn start<K: RequestKind>(shared: &Arc<Shared<K>>) -> Self {
        let open = |target: NotificationTarget| {
            let (sender, receiver) = mpsc::channel(QUEUE_MAX);
            let counters = Arc::new(Counters::default());
            let task = tokio::spawn(deliver(
                Arc::downgrade(shared),
                target,
                receiver,
                counters.clone(),
            ))
            .abort_handle();

            Queue {
                sender,
                counters,
                task,
            }
        };

        Self(NotificationTarget::ALL.map(open))
    }

    pub fn push(&self, target: NotificationTarget, notice: Notice) {
        let queue = &self.0[target as usize];

        queue.counters.waiting.fetch_add(1, Ordering::SeqCst);

        if queue.sender.try_send(notice).is_err() {
            lower(&queue.counters.waiting, 1);
            queue.counters.lost.fetch_add(1, Ordering::SeqCst);
        }
    }

    // ! Nothing is waited for: the tasks end and what they still held is counted.
    pub fn shutdown(&self) -> usize {
        self.0
            .iter()
            .map(|queue| {
                queue.task.abort();

                queue.counters.waiting.swap(0, Ordering::SeqCst)
                    + queue.counters.lost.swap(0, Ordering::SeqCst)
            })
            .sum()
    }
}

// ! An aborted task may still finish its batch after `shutdown` read the count.
fn lower(counter: &AtomicUsize, by: usize) {
    let mut count = counter.load(Ordering::SeqCst);

    while let Err(actual) = counter.compare_exchange_weak(
        count,
        count.saturating_sub(by),
        Ordering::SeqCst,
        Ordering::SeqCst,
    ) {
        count = actual;
    }
}

enum Next {
    Wait(Duration),
    Drop(Error),
    Hold(Error, Duration),
}

fn backoff(attempt: u32) -> Duration {
    BACKOFF * 2u32.pow(attempt - 1)
}

fn retry(target: NotificationTarget, attempt: u32, outcome: &Result<Answer>) -> Next {
    match outcome {
        Ok(answer) if answer.status == StatusCode::TOO_MANY_REQUESTS => {
            let wait = answer.retry_after.unwrap_or_else(|| backoff(attempt));

            // ! The service would refuse the next ones too: the target rests for the wait asked, up to an hour.
            if wait > RETRY_AFTER_MAX {
                return Next::Hold(
                    Error::failed(format!(
                        "{} asked to wait {} s",
                        target.name(),
                        wait.as_secs()
                    )),
                    wait.min(HOLD_MAX),
                );
            }

            Next::Wait(wait)
        }
        Ok(answer) if answer.status.is_server_error() => Next::Wait(backoff(attempt)),
        Ok(answer) => Next::Drop(refused(target, answer.status)),
        Err(Error::Network(_) | Error::Unreachable) => Next::Wait(backoff(attempt)),
        Err(error) => Next::Drop(error.clone()),
    }
}

fn refused(target: NotificationTarget, status: StatusCode) -> Error {
    Error::failed(format!("{} answered {}", target.name(), status.as_u16()))
}

fn last_error(target: NotificationTarget, outcome: Result<Answer>) -> Error {
    match outcome {
        Ok(answer) => refused(target, answer.status),
        Err(error) => error,
    }
}

fn pause_after(target: NotificationTarget, answer: &Answer) -> Duration {
    let pause = answer.pause.unwrap_or_default().min(RETRY_AFTER_MAX);

    if target == NotificationTarget::Telegram {
        return pause + TELEGRAM_PACE;
    }

    pause
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Unreachable {
    Retry,
    // ! A summary already set aside: it is tried again later, the queue goes on.
    Return,
}

async fn send_with_retries<K: RequestKind>(
    shared: &Shared<K>,
    target: NotificationTarget,
    notices: &[Notice],
    unreachable: Unreachable,
) -> (Result<()>, Duration) {
    let mut attempt = 1;

    loop {
        if !shared.enabled(target) {
            return (Ok(()), Duration::ZERO);
        }

        let outcome = shared.send(target, notices).await;

        if let Ok(answer) = &outcome {
            if answer.status.is_success() {
                return (Ok(()), pause_after(target, answer));
            }
        }

        if unreachable == Unreachable::Return && matches!(outcome, Err(Error::Unreachable)) {
            return (Err(Error::Unreachable), Duration::ZERO);
        }

        let wait = match retry(target, attempt, &outcome) {
            Next::Drop(error) => return (Err(error), Duration::ZERO),
            Next::Hold(error, pause) => return (Err(error), pause),
            Next::Wait(_) if attempt >= ATTEMPTS => {
                return (Err(last_error(target, outcome)), Duration::ZERO);
            }
            Next::Wait(wait) => wait,
        };

        tokio::time::sleep(wait).await;

        attempt += 1;
    }
}

async fn gather<K: RequestKind>(
    shared: &Weak<Shared<K>>,
    target: NotificationTarget,
    first: Notice,
    receiver: &mut mpsc::Receiver<Notice>,
) -> (Vec<Notice>, Option<Notice>) {
    let mut batch = vec![first];

    if target != NotificationTarget::Discord {
        return (batch, None);
    }

    let started = Instant::now();

    loop {
        if batch.len() == discord::EMBEDS_MAX {
            return (batch, None);
        }

        let next = match receiver.try_recv() {
            Ok(item) => item,
            Err(TryRecvError::Disconnected) => return (batch, None),
            Err(TryRecvError::Empty) => {
                let wait = GATHER_QUIET.min(GATHER_MAX.saturating_sub(started.elapsed()));

                match tokio::time::timeout(wait, receiver.recv()).await {
                    Ok(Some(item)) => item,
                    _ => return (batch, None),
                }
            }
        };

        batch.push(next);

        let Some(live) = shared.upgrade() else {
            return (batch, None);
        };

        if !discord::fits(&live, &batch) {
            let carried = batch.pop();

            return (batch, carried);
        }
    }
}

fn losses_due(drained: bool, since_first: Duration) -> bool {
    drained || since_first >= LOSSES_SAID_AFTER
}

fn say_losses(target: NotificationTarget, dropped: usize, failure: Option<Error>) {
    let reason = failure.map_or_else(|| "too many waiting".to_owned(), |error| error.to_string());

    tracing::warn!(
        "{dropped} {} {} dropped: {reason}",
        target.name(),
        if dropped == 1 {
            "notification"
        } else {
            "notifications"
        }
    );
}

// ! Summaries no connection could be made for. One the service answered, or may have read, never
// comes here: it would be sent again.
#[derive(Default)]
struct Aside {
    kept: VecDeque<(Notice, Instant)>,
    next: Option<Instant>,
}

impl Aside {
    fn keep(&mut self, batch: Vec<Notice>) -> usize {
        let now = Instant::now();
        let before = self.kept.len();

        self.kept.extend(
            batch
                .into_iter()
                .filter(|notice| matches!(notice.layout, Layout::Summary { .. }))
                .map(|notice| (notice, now + SUMMARY_PATIENCE)),
        );
        self.wait();

        self.kept.len() - before
    }

    fn wait(&mut self) {
        self.next = (!self.kept.is_empty()).then(|| Instant::now() + SUMMARY_PACE);
    }

    async fn due(&self) {
        match self.next {
            Some(next) => tokio::time::sleep_until(next).await,
            None => std::future::pending().await,
        }
    }
}

#[derive(Default)]
struct Losses {
    failure: Option<Error>,
    first: Option<Instant>,
}

impl Losses {
    fn settle(&mut self, counters: &Counters, sent: usize, outcome: Result<()>) {
        lower(&counters.waiting, sent);

        if let (Err(error), 1..) = (outcome, sent) {
            counters.lost.fetch_add(sent, Ordering::SeqCst);
            self.failure = Some(error);
        }
    }

    fn say(&mut self, target: NotificationTarget, counters: &Counters, drained: bool) {
        if counters.lost.load(Ordering::SeqCst) == 0 {
            return;
        }

        let since = *self.first.get_or_insert_with(Instant::now);

        if losses_due(drained, since.elapsed()) {
            say_losses(
                target,
                counters.lost.swap(0, Ordering::SeqCst),
                self.failure.take(),
            );
            self.first = None;
        }
    }
}

async fn deliver<K: RequestKind>(
    shared: Weak<Shared<K>>,
    target: NotificationTarget,
    mut receiver: mpsc::Receiver<Notice>,
    counters: Arc<Counters>,
) {
    let mut carried: Option<Notice> = None;
    let mut losses = Losses::default();
    let mut aside = Aside::default();

    loop {
        let first = match carried.take() {
            Some(item) => Some(item),
            None => tokio::select! {
                item = receiver.recv() => match item {
                    Some(item) => Some(item),
                    None => return,
                },
                () = aside.due() => None,
            },
        };

        let pause = if let Some(first) = first {
            let (batch, rest) = gather(&shared, target, first, &mut receiver).await;
            let Some(live) = shared.upgrade() else {
                return;
            };

            carried = rest;

            let (outcome, pause) =
                send_with_retries(&live, target, &batch, Unreachable::Retry).await;
            let sent = batch.len();

            // ! The network is back.
            if outcome.is_ok() && !aside.kept.is_empty() {
                aside.next = Some(Instant::now());
            }

            let kept = match outcome {
                Err(Error::Unreachable) => aside.keep(batch),
                _ => 0,
            };

            losses.settle(&counters, sent - kept, outcome);

            pause
        } else {
            let Some(live) = shared.upgrade() else {
                return;
            };
            let Some((notice, until)) = aside.kept.pop_front() else {
                continue;
            };
            let (outcome, pause) = send_with_retries(
                &live,
                target,
                std::slice::from_ref(&notice),
                Unreachable::Return,
            )
            .await;

            if matches!(outcome, Err(Error::Unreachable)) && Instant::now() < until {
                aside.kept.push_front((notice, until));
                aside.wait();
            } else {
                losses.settle(&counters, 1, outcome);
                aside.next = (!aside.kept.is_empty()).then(Instant::now);
            }

            pause
        };

        losses.say(target, &counters, carried.is_none() && receiver.is_empty());

        if !pause.is_zero() {
            tokio::time::sleep(pause).await;
        }
    }
}
