use std::time::Instant;

use reqwest::StatusCode;

use super::log::Done;
use super::{RequestKind, RequestLog, RequestOutcome, SocketEvent};

// ! How an app's own error ended a request.
pub enum Failure {
    Answered(StatusCode),
    Timeout,
    Connect,
    Network(Option<String>),
    Graphql(String),
}

pub trait RequestFailure {
    fn failure(&self) -> Failure;
}

fn millis(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

#[must_use = "a request is recorded only once it is finished"]
pub struct Pending<K: RequestKind> {
    log: RequestLog<K>,
    account_id: Option<String>,
    kind: K,
    method: Option<String>,
    target: String,
    socket: Option<SocketEvent>,
    expected: &'static [StatusCode],
    started: Instant,
}

impl<K: RequestKind> Pending<K> {
    pub(super) fn new(log: RequestLog<K>, kind: K, target: String) -> Self {
        Self {
            log,
            account_id: None,
            kind,
            method: None,
            target,
            socket: None,
            expected: &[],
            started: Instant::now(),
        }
    }

    pub fn account(mut self, account_id: Option<&str>) -> Self {
        self.account_id = account_id.map(str::to_owned);

        self
    }

    // ! For a request not sent through `send`, which reads it from the request itself.
    pub fn method(mut self, method: &reqwest::Method) -> Self {
        self.method = Some(method.as_str().to_owned());

        self
    }

    pub fn socket(mut self, event: SocketEvent) -> Self {
        self.socket = Some(event);

        self
    }

    pub fn expecting(mut self, statuses: &'static [StatusCode]) -> Self {
        self.expected = statuses;

        self
    }

    pub fn finish(self, outcome: RequestOutcome, status: Option<u16>, detail: Option<String>) {
        let duration_ms = millis(self.started);

        self.log.record(Done {
            account_id: self.account_id,
            kind: self.kind,
            method: self.method,
            target: self.target,
            socket: self.socket,
            outcome,
            status,
            detail,
            duration_ms,
        });
    }

    pub fn succeeded(self, status: Option<StatusCode>) {
        self.finish(
            RequestOutcome::Ok,
            status.map(|status| status.as_u16()),
            None,
        );
    }

    pub fn answered(self, status: StatusCode) {
        let outcome = if status.is_success() || self.expected.contains(&status) {
            RequestOutcome::Ok
        } else {
            RequestOutcome::Status
        };

        self.finish(outcome, Some(status.as_u16()), None);
    }

    pub fn closed(self, reason: &str) {
        self.finish(RequestOutcome::Closed, None, Some(reason.to_owned()));
    }

    pub fn failed(self, error: &impl RequestFailure) {
        match error.failure() {
            Failure::Answered(status) => self.answered(status),
            Failure::Timeout => self.finish(RequestOutcome::Timeout, None, None),
            Failure::Connect => self.finish(RequestOutcome::Connect, None, None),
            Failure::Network(detail) => self.finish(RequestOutcome::Network, None, detail),
            Failure::Graphql(code) => self.finish(RequestOutcome::Graphql, None, Some(code)),
        }
    }

    pub fn sent(self, sent: &reqwest::Result<reqwest::Response>) {
        match sent {
            Ok(response) => self.answered(response.status()),
            Err(error) => match error.status() {
                Some(status) => self.answered(status),
                None if error.is_timeout() => self.finish(RequestOutcome::Timeout, None, None),
                None if error.is_connect() => self.finish(RequestOutcome::Connect, None, None),
                None => self.finish(RequestOutcome::Network, None, None),
            },
        }
    }

    pub async fn send(
        mut self,
        request: reqwest::RequestBuilder,
    ) -> reqwest::Result<reqwest::Response> {
        let (client, built) = request.build_split();
        let sent = match built {
            Ok(request) => {
                self.method = Some(request.method().as_str().to_owned());
                client.execute(request).await
            }
            Err(error) => Err(error),
        };

        self.sent(&sent);

        sent
    }
}
