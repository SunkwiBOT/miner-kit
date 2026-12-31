// ! The dashboard's front door over axum: admission (host, proxy,
// cross-site writes), the password, cookie, trusted-header and `mkt_…` token sign-ins with their throttling,
// the per-route permission and lock check, sign-in and sign-out, and the
// request body and query extractors. The app hands its own error codes,
// route rules, translations and token check through `Gate`.

use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Once};
use std::time::Duration;

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{ConnectInfo, FromRequest, FromRequestParts, MatchedPath, Request, State};
use axum::http::request::Parts;
use axum::http::{header, HeaderMap, HeaderName, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::access::{Access, Refusal};
use super::attempts::{SignIn, SignInAttempts};
use super::password::{ChoiceStore, PasswordProof, PasswordRefusal, CHOOSE_FILE};
use super::sessions::{SessionLease, Sessions, SESSION_MAX_AGE};
use crate::local_api::{Permission, Permissions, LOCAL_TOKEN_PREFIX};

pub const WRONG_PASSWORD_DELAY: Duration = Duration::from_millis(500);
// ! What a try is told when too many already wait to be hashed.
const HASHING_RETRY: Duration = Duration::from_secs(2);
pub const API_CACHE_CONTROL: &str = "no-store";

// ! The dashboard's own sign-in (password, cookie or trusted proxy header)
// always holds every permission; only a `mkt_…` token is ever narrower.
const DASHBOARD_GRANT: Permissions = Permissions::empty().with(Permission::Admin);

const SEC_FETCH_MODE: HeaderName = HeaderName::from_static("sec-fetch-mode");
const NAVIGATE: &[u8] = b"navigate";
const HTML: &str = "text/html";
const HTML_CONTENT_TYPE: &str = "text/html; charset=utf-8";

static PLAIN_HTTP_WARNING: Once = Once::new();
static UNKNOWN_VISITOR_WARNING: Once = Once::new();
static DIRECT_VISITOR_WARNING: Once = Once::new();
static CROSS_SITE_NOTICE: Once = Once::new();
static UNKNOWN_PROXY_WARNING: Once = Once::new();
static UNKNOWN_HOST_WARNING: Once = Once::new();
static OUTSIDE_VISITOR_WARNING: Once = Once::new();

#[derive(Serialize)]
struct ErrorBody<C> {
    code: C,
}

// ! The app's error answer: its code as JSON, with the code's status. The
// one shape of every refusal (`{ "code": … }`, nothing else): the router's
// own 404 and 405, an unreadable body or query and a refused websocket
// upgrade all answer through it.
pub fn failure<G: Gate>(code: G::Code) -> Response {
    (G::status(code), Json(ErrorBody { code })).into_response()
}

// ! The router's `method_not_allowed_fallback`: a known path asked with
// another method is a route that does not exist, never axum's empty 405.
pub async fn method_not_allowed<G: Gate>() -> Response {
    failure::<G>(G::NOT_FOUND)
}

// ! Who may call an API path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Callers {
    // ! The app's own sign-in, or a `mkt_…` token holding this permission.
    Holding(Permission),
    // ! The app's own sign-in only (the desktop window reaches the same
    // actions without HTTP): a token is refused whatever it holds, `admin`
    // included, so a stolen one can neither list, mint nor revoke tokens nor
    // send the events to an address of its own.
    App,
    // ! Any valid credential, no permission asked: a token acting on itself.
    Anyone,
}

// ! What an API path asks: `None` for a path that is not one (the page and
// its files).
#[derive(Clone, Copy)]
pub struct RouteRule {
    pub callers: Callers,
    // ! Reachable while the app password locks the vault: the reduced
    // snapshot, unlocking or cancelling a sign-in, and the push channels.
    pub while_locked: bool,
}

pub struct TokenGrant {
    pub id: String,
    pub permissions: Permissions,
    pub expires_at: Option<Timestamp>,
}

pub enum TokenRefusal<C> {
    // ! Unknown, expired or outside its allowlist: a guess worth throttling,
    // answered with the generic "signed out".
    Rejected,
    // ! A real token without the route's permission: its holder is
    // authenticated, so the exact reason.
    Denied(C),
}

// ! `ChoiceStore`: what choosing the password changes in the app.
pub trait Gate: ChoiceStore {
    // ! The app's error codes, as its dashboard reads them.
    type Code: Copy + Serialize + From<Refusal> + Send + Sync + 'static;

    const UNAUTHORIZED: Self::Code;
    const WRONG_PASSWORD: Self::Code;
    const TOO_MANY_ATTEMPTS: Self::Code;
    const CROSS_SITE_REQUEST: Self::Code;
    const INVALID_REQUEST: Self::Code;
    const NOT_FOUND: Self::Code;
    const VAULT_LOCKED: Self::Code;
    // ! A `mkt_…` token on a route of `Callers::App`.
    const APP_ONLY: Self::Code;
    // ! Nobody chose the dashboard's password yet: every route but the two below.
    const PASSWORD_NOT_CHOSEN: Self::Code;
    const PASSWORD_ALREADY_CHOSEN: Self::Code;
    // ! Too short, or an example of the documentation.
    const PASSWORD_TOO_WEAK: Self::Code;
    // ! Changing a password set where the server is started.
    const NOT_SUPPORTED: Self::Code;
    const STORAGE_ERROR: Self::Code;

    // ! What the page that asks for the first password calls: `GET` the state, `POST` the choice.
    const AUTH_PATH: &'static str;
    const CHOOSE_PASSWORD_PATH: &'static str;

    fn status(code: Self::Code) -> StatusCode;

    fn access(&self) -> &Access;

    fn sessions(&self) -> &Sessions;

    fn attempts(&self) -> &SignInAttempts;

    // ! Bad `mkt_…` tokens are throttled apart from the dashboard password: a
    // script with a stale token must not lock the owner out.
    fn token_attempts(&self) -> &SignInAttempts;

    fn cookie_name(&self) -> &str;

    // ! `MINER_FRAME_ANCESTORS` lists another site: the cookie may cross.
    fn framed_elsewhere(&self) -> bool;

    fn idle_limit(&self) -> impl Future<Output = Option<Duration>> + Send;

    fn unlocked(&self) -> impl Future<Output = bool> + Send;

    fn authenticate_token(
        &self,
        given: &str,
        visitor: IpAddr,
        required: Option<Permission>,
    ) -> Result<TokenGrant, TokenRefusal<Self::Code>>;

    fn route_rule(&self, path: &str) -> Option<RouteRule>;

    // ! The refusal in the browser's language, with that language's tag.
    fn refusal_text(
        &self,
        accept_language: Option<&str>,
        code: Self::Code,
    ) -> Option<(&'static str, String)>;

    fn app_name(&self) -> &str;

    fn redact(&self, text: &str) -> String;

    // ! A server for local API tokens alone (the desktop app's own port): the
    // dashboard's password, its cookie and a trusted header sign nobody in.
    fn tokens_only(&self) -> bool {
        false
    }

    // ! The local API's own switch: off, every `mkt_…` token answers as an
    // unknown route would, valid or not, and the dashboard's own sign-in
    // keeps working.
    fn local_api_enabled(&self) -> impl Future<Output = bool> + Send;
}

// ! How the extractors reach the app's `Gate` from the router's state.
pub trait GateState: Send + Sync {
    type Gate: Gate;

    fn gate(&self) -> &Self::Gate;
}

impl<G: Gate> GateState for Arc<G> {
    type Gate = G;

    fn gate(&self) -> &G {
        self
    }
}

// ! What the request may do, for the handlers whose answer depends on it
// (`/api/command`'s body, secrets in the snapshot): the route itself was
// already checked.
#[derive(Clone, Copy)]
pub struct Grant(pub Permissions);

#[derive(Clone, Copy)]
pub struct ClientAddress {
    pub visitor: IpAddr,
    pub connection: IpAddr,
    // ! From `admit`: the socket was inside the explicit `MINER_PROXY_NETWORKS`
    // (not merely loopback) and `Host` matched `MINER_PUBLIC_URL`.
    pub header_trusted: bool,
}

pub fn cookie_session(headers: &HeaderMap, name: &str) -> Option<String> {
    let prefix = format!("{name}=");

    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .map(str::trim)
        .find_map(|pair| pair.strip_prefix(&prefix).map(str::to_owned))
}

pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
}

enum Tried {
    Right(PasswordProof),
    Wrong,
    LockedOut(Duration),
}

// ! One try of the dashboard's password, from its form or a bearer. The lockout comes before the
// hash: a visitor locked out, or one too many in the queue, is answered without the password being
// looked at nor hashed.
async fn try_password<G: Gate>(gate: &G, client: ClientAddress, given: &str) -> Tried {
    let password = gate.access().password();
    let alone = if password.needs_hashing() {
        Some(gate.attempts().alone(client.visitor).await)
    } else {
        None
    };

    if let Some(retry_after) = gate.attempts().locked_out(client.visitor) {
        return Tried::LockedOut(retry_after);
    }

    let Some(turn) = password.turn().await else {
        return Tried::LockedOut(HASHING_RETRY);
    };
    let proof = password.matches(given, turn).await;
    let tried = gate
        .attempts()
        .attempt(client.visitor, client.connection, proof.is_some())
        .await;

    drop(alone);

    match (tried, proof) {
        (SignIn::LockedOut { retry_after }, _) => Tried::LockedOut(retry_after),
        (SignIn::Accepted, Some(proof)) => Tried::Right(proof),
        (SignIn::Accepted | SignIn::Refused, _) => {
            tokio::time::sleep(WRONG_PASSWORD_DELAY).await;

            Tried::Wrong
        }
    }
}

pub enum Verdict<C> {
    Allowed(SessionLease, Permissions),
    Refused,
    LockedOut(Duration),
    Denied(C),
}

pub async fn authorize<G: Gate>(
    gate: &G,
    headers: &HeaderMap,
    client: ClientAddress,
    required: Option<Permission>,
) -> Verdict<G::Code> {
    if gate.tokens_only() {
        return bearer_verdict(gate, headers, client, required)
            .await
            .unwrap_or(Verdict::Refused);
    }

    if gate.access().password().to_choose() {
        return Verdict::Refused;
    }

    // ! Admission already checked the trusted-proxy path (socket, HTTPS,
    // `X-Forwarded-For`, `Host`): a non-empty, allowed value here needs no
    // password, and no idle limit either: the header is checked again on
    // every request through its own short session.
    if let Some(value) = gate
        .access()
        .trusted_header_value(headers, client.header_trusted)
    {
        return Verdict::Allowed(gate.sessions().header(value).await, DASHBOARD_GRANT);
    }

    if let Some(verdict) = bearer_verdict(gate, headers, client, required).await {
        return verdict;
    }

    let Some(session) = cookie_session(headers, gate.cookie_name()) else {
        return Verdict::Refused;
    };

    match gate
        .sessions()
        .find(&session, gate.idle_limit().await)
        .await
    {
        Some(lease) => Verdict::Allowed(lease, DASHBOARD_GRANT),
        None => Verdict::Refused,
    }
}

// ! A bearer value is a sign-in try like the form's, or scripts would be a
// way around the lockout. Kept apart from the header path so a request
// carrying both never has an untested bearer treated as valid just because
// the header happened to admit it.
async fn bearer_verdict<G: Gate>(
    gate: &G,
    headers: &HeaderMap,
    client: ClientAddress,
    required: Option<Permission>,
) -> Option<Verdict<G::Code>> {
    let given = bearer(headers)?;

    if given.starts_with(LOCAL_TOKEN_PREFIX) {
        return Some(token_verdict(gate, given, client, required).await);
    }

    if gate.tokens_only() {
        return Some(Verdict::Refused);
    }

    Some(match try_password(gate, client, given).await {
        Tried::Right(proof) => {
            let lease = gate.sessions().bearer().await;

            // ! Looked at again once the session exists, like a token below: a change that ended
            // the sessions just before this one was added would otherwise leave it open.
            if gate.access().password().holds(proof) {
                Verdict::Allowed(lease, DASHBOARD_GRANT)
            } else {
                gate.sessions().revoke_bearer().await;

                Verdict::Refused
            }
        }
        Tried::Wrong => Verdict::Refused,
        Tried::LockedOut(retry_after) => Verdict::LockedOut(retry_after),
    })
}

async fn token_verdict<G: Gate>(
    gate: &G,
    given: &str,
    client: ClientAddress,
    required: Option<Permission>,
) -> Verdict<G::Code> {
    if !gate.local_api_enabled().await {
        return Verdict::Denied(G::NOT_FOUND);
    }

    let outcome = gate.authenticate_token(given, client.visitor, required);
    let known = !matches!(outcome, Err(TokenRefusal::Rejected));

    match gate
        .token_attempts()
        .attempt(client.visitor, client.connection, known)
        .await
    {
        SignIn::Accepted => match outcome {
            Ok(token) => {
                let lease = gate.sessions().token(&token.id, token.expires_at).await;

                // ! Checked again once the session exists: a revocation that
                // ended the token's sessions before this one was added
                // would otherwise leave it open, its stream included.
                match gate.authenticate_token(given, client.visitor, required) {
                    Ok(_) => Verdict::Allowed(lease, token.permissions),
                    Err(refusal) => {
                        gate.sessions().revoke_token(&token.id).await;

                        match refusal {
                            TokenRefusal::Rejected => Verdict::Refused,
                            TokenRefusal::Denied(code) => Verdict::Denied(code),
                        }
                    }
                }
            }
            Err(TokenRefusal::Rejected) => Verdict::Refused,
            Err(TokenRefusal::Denied(code)) => Verdict::Denied(code),
        },
        SignIn::Refused => {
            tokio::time::sleep(WRONG_PASSWORD_DELAY).await;

            Verdict::Refused
        }
        SignIn::LockedOut { retry_after } => Verdict::LockedOut(retry_after),
    }
}

pub fn locked_out<G: Gate>(retry_after: Duration) -> Response {
    let seconds = retry_after.as_millis().div_ceil(1000);

    (
        StatusCode::TOO_MANY_REQUESTS,
        [(header::RETRY_AFTER, seconds.to_string())],
        Json(ErrorBody {
            code: G::TOO_MANY_ATTEMPTS,
        }),
    )
        .into_response()
}

pub async fn admit<G: Gate>(
    State(gate): State<Arc<G>>,
    ConnectInfo(socket): ConnectInfo<SocketAddr>,
    mut request: Request,
    next: Next,
) -> Response {
    let connection = socket.ip();
    let access = gate.access();

    if access.behind_unknown_proxy(request.headers(), connection) {
        UNKNOWN_PROXY_WARNING.call_once(|| {
            tracing::warn!(
                "a request came through a proxy (X-Forwarded-*) but MINER_PUBLIC_URL is not set: sign-in tries are counted on the proxy's address, so one visitor's wrong passwords lock everyone out; set MINER_PUBLIC_URL to the dashboard's https:// address"
            );
        });
    }

    match access.admit(request.headers(), connection) {
        Ok(_) if !access.allows_write(request.method(), request.headers()) => {
            CROSS_SITE_NOTICE.call_once(|| {
                tracing::info!("refused a write sent by a page of another site or port");
            });

            failure::<G>(G::CROSS_SITE_REQUEST)
        }
        Ok(_) if access.password().to_choose() && !answers_before_the_choice::<G>(&request) => {
            failure::<G>(G::PASSWORD_NOT_CHOSEN)
        }
        Ok((visitor, header_trusted)) => {
            request.extensions_mut().insert(ClientAddress {
                visitor,
                connection,
                header_trusted,
            });

            next.run(request).await
        }
        Err(refusal) => {
            warn_once(refusal);

            let code = G::Code::from(refusal);

            refusal_page(&*gate, request.headers(), request.uri().path(), code)
                .unwrap_or_else(|| failure::<G>(code))
        }
    }
}

// ! Until the password is chosen, a route is closed unless named here, so one added later is too.
// No matched route: the page and its files, the same for everyone, or an address that is none.
fn answers_before_the_choice<G: Gate>(request: &Request) -> bool {
    let method = request.method();

    match request.extensions().get::<MatchedPath>() {
        None => method.is_safe(),
        Some(route) if route.as_str() == G::AUTH_PATH => {
            matches!(*method, Method::GET | Method::HEAD)
        }
        Some(route) => route.as_str() == G::CHOOSE_PASSWORD_PATH && method == Method::POST,
    }
}

// ! A browser opening the dashboard itself (not the app's own API calls,
// which read the JSON): nothing of the page loads past the same refusal, so
// the reason is rendered here, in the browser's language.
fn refusal_page<G: Gate>(
    gate: &G,
    headers: &HeaderMap,
    path: &str,
    code: G::Code,
) -> Option<Response> {
    let navigating = match headers.get(SEC_FETCH_MODE) {
        Some(mode) => mode.as_bytes() == NAVIGATE,
        None => headers
            .get(header::ACCEPT)
            .and_then(|accept| accept.to_str().ok())
            .is_some_and(|accept| accept.contains(HTML)),
    };

    if !navigating || gate.route_rule(path).is_some() {
        return None;
    }

    let accept_language = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok());
    let (language, text) = gate.refusal_text(accept_language, code)?;
    let text = escape_html(&text);
    let title = escape_html(gate.app_name());
    let body = format!(
        "<!doctype html><html lang=\"{language}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta name=\"color-scheme\" content=\"dark light\"><title>{title}</title><style>body{{font-family:system-ui,sans-serif;max-width:32rem;margin:15vh auto;padding:0 1.5rem;line-height:1.5}}</style></head><body><h1>{title}</h1><p>{text}</p></body></html>"
    );

    Some(
        (
            G::status(code),
            [
                (header::CONTENT_TYPE, HTML_CONTENT_TYPE),
                (header::CACHE_CONTROL, API_CACHE_CONTROL),
            ],
            body,
        )
            .into_response(),
    )
}

pub fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());

    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }

    out
}

fn warn_once(refusal: Refusal) {
    match refusal {
        Refusal::HttpsRequired => PLAIN_HTTP_WARNING.call_once(|| {
            tracing::warn!(
                "refused a request that did not arrive over HTTPS: open the dashboard at MINER_PUBLIC_URL, through a proxy that sends X-Forwarded-Proto"
            );
        }),
        Refusal::ProxyNotLocal => DIRECT_VISITOR_WARNING.call_once(|| {
            tracing::warn!(
                "refused a request from a public address that reached the port directly: with MINER_PUBLIC_URL, only the HTTPS proxy on this machine or its local network may connect"
            );
        }),
        Refusal::HostNotAllowed => UNKNOWN_HOST_WARNING.call_once(|| {
            tracing::warn!(
                "refused a request for a host name that is not an IP address, a name without a dot, a local-only name (.local, .home.arpa, .internal) or listed in MINER_ALLOWED_HOSTS: add the name the dashboard is opened at to MINER_ALLOWED_HOSTS"
            );
        }),
        Refusal::ForwardedForRequired => UNKNOWN_VISITOR_WARNING.call_once(|| {
            tracing::warn!(
                "refused a request without the visitor's address: the HTTPS proxy must send X-Forwarded-For (and MINER_TRUSTED_HOPS must not exceed the proxies that add to it)"
            );
        }),
        Refusal::PeerNotLocal => OUTSIDE_VISITOR_WARNING.call_once(|| {
            tracing::warn!(
                "refused a local API request from an address outside the local network"
            );
        }),
    }
}

// ! Runs before any body is read, so an anonymous request never gets parsed.
// A path that is not a known route asks for `admin`.
pub async fn require_session<G: Gate>(
    State(gate): State<Arc<G>>,
    Extension(client): Extension<ClientAddress>,
    mut request: Request,
    next: Next,
) -> Response {
    let rule = gate.route_rule(request.uri().path());
    let callers = rule.map_or(Callers::Holding(Permission::Admin), |rule| rule.callers);
    let required = match callers {
        Callers::Holding(permission) => Some(permission),
        Callers::App | Callers::Anyone => None,
    };

    match authorize(&*gate, request.headers(), client, required).await {
        Verdict::Allowed(lease, granted) => {
            if callers == Callers::App && lease.token_id().is_some() {
                return failure::<G>(G::APP_ONLY);
            }

            if !rule.is_some_and(|rule| rule.while_locked) && !gate.unlocked().await {
                return failure::<G>(G::VAULT_LOCKED);
            }

            request.extensions_mut().insert(lease);
            request.extensions_mut().insert(Grant(granted));

            next.run(request).await
        }
        Verdict::Refused => failure::<G>(G::UNAUTHORIZED),
        Verdict::LockedOut(retry_after) => locked_out::<G>(retry_after),
        Verdict::Denied(code) => failure::<G>(code),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PasswordSignIn {
    pub password: String,
}

pub async fn login<G: Gate>(
    State(gate): State<Arc<G>>,
    Extension(client): Extension<ClientAddress>,
    headers: HeaderMap,
    Body(body): Body<PasswordSignIn>,
) -> Response {
    if gate.tokens_only() {
        return failure::<G>(G::UNAUTHORIZED);
    }

    match try_password(&*gate, client, &body.password).await {
        Tried::Right(proof) => open_session(&*gate, client, &headers, proof).await,
        Tried::Wrong => failure::<G>(G::WRONG_PASSWORD),
        Tried::LockedOut(retry_after) => locked_out::<G>(retry_after),
    }
}

async fn open_session<G: Gate>(
    gate: &G,
    client: ClientAddress,
    headers: &HeaderMap,
    proof: PasswordProof,
) -> Response {
    if let Some(previous) = cookie_session(headers, gate.cookie_name()) {
        gate.sessions().revoke(&previous).await;
    }

    let session = gate.sessions().create().await;

    if !gate.access().password().holds(proof) {
        gate.sessions().revoke(&session).await;

        return failure::<G>(G::WRONG_PASSWORD);
    }

    let cookie = gate.access().session_cookie(
        gate.cookie_name(),
        &session,
        SESSION_MAX_AGE,
        headers,
        client.connection,
        gate.framed_elsewhere(),
    );

    (StatusCode::NO_CONTENT, [(header::SET_COOKIE, cookie)]).into_response()
}

// ! The first visitor chooses the password and is signed in with it. A refused try counts like a
// wrong password: nobody makes the server hash or compare for free.
pub async fn choose_password<G: Gate>(
    State(gate): State<Arc<G>>,
    Extension(client): Extension<ClientAddress>,
    headers: HeaderMap,
    Body(body): Body<PasswordSignIn>,
) -> Response {
    if gate.tokens_only() {
        return failure::<G>(G::UNAUTHORIZED);
    }

    if let Some(retry_after) = gate.attempts().locked_out(client.visitor) {
        return locked_out::<G>(retry_after);
    }

    match gate
        .access()
        .password()
        .choose(body.password, gate.clone())
        .await
    {
        Ok(proof) => {
            tracing::warn!(
                target: "miner_server",
                "the dashboard password was just chosen from {}. If it was not you, whoever did it may have left more than a password. New server: stop it and delete its whole data folder. Accounts in it: create an empty file named {CHOOSE_FILE} in the data folder, start again, choose yours at once (it revokes every local API token), then check the webhooks, the proxies, the notification targets and the site sign-in",
                client.visitor.to_canonical()
            );

            open_session(&*gate, client, &headers, proof).await
        }
        Err(refusal @ (PasswordRefusal::AlreadyChosen | PasswordRefusal::TooWeak)) => {
            match gate
                .attempts()
                .attempt(client.visitor, client.connection, false)
                .await
            {
                SignIn::LockedOut { retry_after } => locked_out::<G>(retry_after),
                SignIn::Accepted | SignIn::Refused => failure::<G>(password_refusal::<G>(refusal)),
            }
        }
        Err(refusal) => failure::<G>(password_refusal::<G>(refusal)),
    }
}

fn password_refusal<G: Gate>(refusal: PasswordRefusal) -> G::Code {
    match refusal {
        PasswordRefusal::AlreadyChosen => G::PASSWORD_ALREADY_CHOSEN,
        PasswordRefusal::TooWeak => G::PASSWORD_TOO_WEAK,
        PasswordRefusal::Replaced => G::WRONG_PASSWORD,
        PasswordRefusal::Given => G::NOT_SUPPORTED,
        PasswordRefusal::Storage(error) => {
            tracing::error!("the dashboard password could not be kept: {error}");

            G::STORAGE_ERROR
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PasswordChange {
    pub current: String,
    pub next: String,
}

// ! Before what a session alone must not do, a dashboard left open being enough to hold one: its
// password is given again, its tries counted like a sign-in's.
pub async fn confirm_password<G: Gate>(
    gate: &G,
    client: ClientAddress,
    lease: &SessionLease,
    given: Option<&str>,
) -> Result<(), Response> {
    if !lease.by_cookie() {
        return Ok(());
    }

    match try_password(gate, client, given.unwrap_or_default()).await {
        Tried::Right(_) => Ok(()),
        Tried::Wrong => Err(failure::<G>(G::WRONG_PASSWORD)),
        Tried::LockedOut(retry_after) => Err(locked_out::<G>(retry_after)),
    }
}

// ! Behind `require_session`. Every other sign-in ends: whoever knew the former password signs in
// again with the new one.
pub async fn change_password<G: Gate>(
    State(gate): State<Arc<G>>,
    Extension(client): Extension<ClientAddress>,
    headers: HeaderMap,
    Body(body): Body<PasswordChange>,
) -> Response {
    let password = gate.access().password();

    if password.given().is_some() {
        return failure::<G>(G::NOT_SUPPORTED);
    }

    let proof = match try_password(&*gate, client, &body.current).await {
        Tried::Right(proof) => proof,
        Tried::Wrong => return failure::<G>(G::WRONG_PASSWORD),
        Tried::LockedOut(retry_after) => return locked_out::<G>(retry_after),
    };

    if let Err(refusal) = password.change(proof, body.next).await {
        return failure::<G>(password_refusal::<G>(refusal));
    }

    // ! Its own target keeps the visitor's address out of the logs the dashboard shows and copies.
    tracing::info!(
        target: "miner_server",
        "the dashboard password was changed from {}: every other session was signed out",
        client.visitor.to_canonical()
    );
    gate.sessions()
        .end_signed_in(cookie_session(&headers, gate.cookie_name()).as_deref())
        .await;

    StatusCode::NO_CONTENT.into_response()
}

pub async fn logout<G: Gate>(
    State(gate): State<Arc<G>>,
    Extension(client): Extension<ClientAddress>,
    headers: HeaderMap,
) -> Response {
    // ! Checked first, and on its own (not through `authorize`): anyone
    // could otherwise cut the connections of a script that holds the
    // password, and a request carrying both a wrong bearer and a trusted
    // header must not have the header's admission read back as "the bearer
    // was valid" and revoke the scripts' shared session. Any valid
    // credential: every token may sign its own session out.
    if let Some(verdict) = bearer_verdict(&*gate, &headers, client, None).await {
        match verdict {
            Verdict::Allowed(..) => {}
            Verdict::Refused => return failure::<G>(G::UNAUTHORIZED),
            Verdict::Denied(code) => return failure::<G>(code),
            Verdict::LockedOut(retry_after) => return locked_out::<G>(retry_after),
        }

        // ! A `mkt_…` token signing itself out ends only its own session,
        // never the dashboard password's shared bearer session other
        // scripts still hold.
        match bearer(&headers).filter(|given| given.starts_with(LOCAL_TOKEN_PREFIX)) {
            Some(given) => {
                if let Ok(token) = gate.authenticate_token(given, client.visitor, None) {
                    gate.sessions().revoke_token(&token.id).await;
                }
            }
            None => gate.sessions().revoke_bearer().await,
        }
    }

    if let Some(session) = cookie_session(&headers, gate.cookie_name()) {
        gate.sessions().revoke(&session).await;
    }

    let cleared = gate.access().session_cookie(
        gate.cookie_name(),
        "",
        Duration::ZERO,
        &headers,
        client.connection,
        gate.framed_elsewhere(),
    );

    (StatusCode::NO_CONTENT, [(header::SET_COOKIE, cleared)]).into_response()
}

pub async fn activity(Extension(lease): Extension<SessionLease>) -> StatusCode {
    lease.touch();

    StatusCode::NO_CONTENT
}

pub struct Body<T>(pub T);

impl<S, T> FromRequest<S> for Body<T>
where
    T: DeserializeOwned,
    S: GateState,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(request, state).await {
            Ok(Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(invalid_request(state.gate(), &rejection)),
        }
    }
}

pub struct Params<T>(pub T);

impl<S, T> FromRequestParts<S> for Params<T>
where
    T: DeserializeOwned,
    S: GateState,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match axum::extract::Query::<T>::from_request_parts(parts, state).await {
            Ok(axum::extract::Query(value)) => Ok(Self(value)),
            Err(rejection) => Err(invalid_query(state.gate(), &rejection)),
        }
    }
}

// ! Serde's own refusal text can quote the offending value back (`invalid
// type: string "…", expected …`): a secret sent in the wrong shape is
// redacted before the refusal reaches the log.
fn invalid_request<G: Gate>(gate: &G, rejection: &JsonRejection) -> Response {
    tracing::debug!(
        "request body refused: {}",
        gate.redact(&rejection.to_string())
    );
    failure::<G>(G::INVALID_REQUEST)
}

fn invalid_query<G: Gate>(gate: &G, rejection: &QueryRejection) -> Response {
    tracing::debug!("query refused: {}", gate.redact(&rejection.to_string()));
    failure::<G>(G::INVALID_REQUEST)
}

// ! A websocket route's upgrade: a plain request (no `Upgrade` header, a
// wrong version) is an invalid request as `{ code }`, never axum's text.
pub struct Socket(pub WebSocketUpgrade);

impl<S> FromRequestParts<S> for Socket
where
    S: GateState,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match WebSocketUpgrade::from_request_parts(parts, state).await {
            Ok(upgrade) => Ok(Self(upgrade)),
            Err(rejection) => {
                tracing::debug!("websocket upgrade refused: {rejection}");
                Err(failure::<S::Gate>(<S::Gate as Gate>::INVALID_REQUEST))
            }
        }
    }
}
