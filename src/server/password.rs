// ! The dashboard's password: the one the server is started with (its variable, a remote-access
// session), or the one its first visitor chose, kept hashed in the data folder.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use argon2::password_hash::phc::PasswordHash;
use argon2::{PasswordHasher, PasswordVerifier, ARGON2ID_IDENT};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use zeroize::Zeroizing;

use super::access::PASSWORD_MIN_CHARS;
use crate::sync::locked;

pub const PASSWORD_FILE: &str = "dashboard-password";
// ! Created by hand in the data folder, it asks for a new password at the next start, whatever the
// folder holds: only someone who can write there may open that page on a folder already in use.
pub const CHOOSE_FILE: &str = "choose-password";
// ! How many passwords may wait to be hashed, the one under way included: beyond, a try is told to
// come back rather than make the others wait.
pub const HASHING_PLACES: usize = 8;
// ! How every example password of the documentation starts, past and present: anyone who read it
// knows them.
pub const PASSWORD_EXAMPLE: &str = "change-me";

pub fn is_example(password: &str) -> bool {
    password.trim().starts_with(PASSWORD_EXAMPLE)
}

// ! Hashed first: two values of one length, so the time taken tells nothing,
// not even the password's length. An empty password (a token-only server)
// matches nothing.
pub fn password_matches(expected: &str, given: &str) -> bool {
    let set = !expected.is_empty();

    set & bool::from(digest(expected).ct_eq(&digest(given)))
}

fn digest(password: &str) -> [u8; 32] {
    Sha256::digest(password.as_bytes()).into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "PasswordOrigin", repr(enum = name))
)]
pub enum PasswordOrigin {
    // ! Nobody chose it yet: only the page that asks for it answers.
    ToChoose,
    // ! Chosen on the dashboard, and changed there.
    Chosen,
    // ! Set where the server is started.
    Given,
    // ! Set there while the data folder still holds a chosen one, unused meanwhile.
    GivenOverChosen,
}

// ! What the dashboard says of its password, signed in or not: never the password nor its hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "PasswordStatusType"))]
pub struct PasswordStatus {
    pub origin: PasswordOrigin,
    pub min_chars: u32,
    // ! `CHOOSE_FILE`, its name alone: the folder is told to a signed-in visitor only.
    pub file: String,
    // ! That file asks for the choice: making it revokes the local API tokens.
    pub resets: bool,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum PasswordRefusal {
    #[error("the dashboard password is already chosen")]
    AlreadyChosen,
    #[error("the password is too short or an example value")]
    TooWeak,
    // ! Another change came first: the password this one was allowed with is no longer the one.
    #[error("the password changed meanwhile")]
    Replaced,
    #[error("the password is set where the server is started")]
    Given,
    #[error("the password could not be kept: {0}")]
    Storage(String),
}

#[derive(Debug, thiserror::Error)]
pub enum PasswordFileError {
    #[error("{} could not be read ({source}). To choose a new password on the dashboard, create an empty file named {CHOOSE_FILE} beside it, start again and open the dashboard at once", path.display())]
    Unreadable {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{} holds no password hash of this app. To choose a new password on the dashboard, create an empty file named {CHOOSE_FILE} beside it, start again and open the dashboard at once", .0.display())]
    Damaged(PathBuf),
}

#[derive(Debug, thiserror::Error)]
#[error("this data folder is already in use, but neither MINER_PASSWORD nor its file {PASSWORD_FILE} is there: the first person who opens the dashboard would get what it holds. Set MINER_PASSWORD (or MINER_PASSWORD_FILE) again. Or, to choose a password on the dashboard, create an empty file named {CHOOSE_FILE} in {}, start again and open the dashboard at once", .0.display())]
pub struct PasswordMissing(PathBuf);

// ! Which password a request proved to know: a session opened with one that changed meanwhile is
// closed (`DashboardPassword::holds`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasswordProof(u64);

// ! One password hashed at a time: each takes 64 MiB, and anyone may ask for one. Its place in the
// queue goes with it.
#[derive(Default)]
pub struct HashingTurn(Option<[OwnedSemaphorePermit; 2]>);

// ! What the app keeps beside the password, called with the choice whatever becomes of the request.
pub trait ChoiceStore: Send + Sync + 'static {
    // ! Before the new password counts: whoever had the former one may have left a token.
    fn revoke_tokens(&self) -> Result<(), String>;

    fn password_kept(&self);
}

pub enum DashboardPassword {
    Given {
        password: Zeroizing<String>,
        over_chosen: bool,
    },
    Chosen(ChosenPassword),
}

impl From<String> for DashboardPassword {
    fn from(password: String) -> Self {
        Self::Given {
            password: Zeroizing::new(password),
            over_chosen: false,
        }
    }
}

impl From<&str> for DashboardPassword {
    fn from(password: &str) -> Self {
        password.to_owned().into()
    }
}

impl DashboardPassword {
    // ! The server's own variable, which wins over a password chosen on the dashboard.
    pub fn given_to_server(password: String, data_dir: &Path) -> Self {
        Self::Given {
            password: Zeroizing::new(password),
            over_chosen: data_dir.join(PASSWORD_FILE).exists(),
        }
    }

    pub fn given(&self) -> Option<&str> {
        match self {
            Self::Given { password, .. } => Some(password),
            Self::Chosen(_) => None,
        }
    }

    pub fn origin(&self) -> PasswordOrigin {
        match self {
            Self::Given {
                over_chosen: true, ..
            } => PasswordOrigin::GivenOverChosen,
            Self::Given { .. } => PasswordOrigin::Given,
            Self::Chosen(chosen) if chosen.to_choose() => PasswordOrigin::ToChoose,
            Self::Chosen(_) => PasswordOrigin::Chosen,
        }
    }

    pub fn to_choose(&self) -> bool {
        self.origin() == PasswordOrigin::ToChoose
    }

    pub fn status(&self) -> PasswordStatus {
        PasswordStatus {
            origin: self.origin(),
            min_chars: PASSWORD_MIN_CHARS as u32,
            file: CHOOSE_FILE.to_owned(),
            resets: self.asked(),
        }
    }

    // ! `None`: too many already wait for theirs.
    pub async fn turn(&self) -> Option<HashingTurn> {
        match self {
            Self::Chosen(chosen) if self.needs_hashing() => {
                let place = chosen.places.clone().try_acquire_owned().ok()?;
                let hashing = chosen.hashing.clone().acquire_owned().await.ok()?;

                Some(HashingTurn(Some([place, hashing])))
            }
            Self::Given { .. } | Self::Chosen(_) => Some(HashingTurn::default()),
        }
    }

    fn asked(&self) -> bool {
        matches!(self, Self::Chosen(chosen) if chosen.asked && chosen.to_choose())
    }

    pub fn needs_hashing(&self) -> bool {
        matches!(self, Self::Chosen(chosen) if chosen.shared.unproven())
    }

    pub async fn matches(&self, given: &str, turn: HashingTurn) -> Option<PasswordProof> {
        match self {
            Self::Given { password, .. } => {
                password_matches(password, given).then_some(PasswordProof(0))
            }
            Self::Chosen(chosen) => chosen.matches(given, turn).await,
        }
    }

    pub fn holds(&self, proof: PasswordProof) -> bool {
        match self {
            Self::Given { .. } => true,
            Self::Chosen(chosen) => chosen.shared.number() == Some(proof.0),
        }
    }

    // ! The first one wins, for good: every later one is `AlreadyChosen`.
    pub async fn choose(
        &self,
        next: String,
        store: Arc<impl ChoiceStore>,
    ) -> Result<PasswordProof, PasswordRefusal> {
        let Self::Chosen(chosen) = self else {
            return Err(PasswordRefusal::AlreadyChosen);
        };

        if !chosen.to_choose() {
            return Err(PasswordRefusal::AlreadyChosen);
        }

        chosen
            .keep(next, move |shared, next| shared.choose(next, &*store))
            .await
    }

    pub async fn change(
        &self,
        proof: PasswordProof,
        next: String,
    ) -> Result<PasswordProof, PasswordRefusal> {
        match self {
            Self::Given { .. } => Err(PasswordRefusal::Given),
            Self::Chosen(chosen) => {
                chosen
                    .keep(next, move |shared, next| shared.change(next, proof))
                    .await
            }
        }
    }

    // ! Decided at each start, before anything listens: the page that asks for a password opens on a
    // folder nobody uses yet, or where `CHOOSE_FILE` asks for it; never because one got lost.
    pub fn settle(&self, data_dir: &Path, in_use: bool) -> Result<(), PasswordMissing> {
        if self.given().is_some() {
            // ! Left there, it would open the page the day the variable is lost.
            drop_the_ask(data_dir);
        }

        if self.to_choose() && !self.asked() && in_use {
            return Err(PasswordMissing(data_dir.to_owned()));
        }

        Ok(())
    }

    pub fn log_state(&self, accounts: usize) {
        match self.origin() {
            PasswordOrigin::ToChoose if self.asked() => tracing::warn!(
                "the file {CHOOSE_FILE} in the data folder asks for a new dashboard password: the first person who opens the dashboard chooses it and controls what this miner holds, {accounts} account(s) included. Open it at once. The accounts keep farming; the choice revokes every local API token"
            ),
            PasswordOrigin::ToChoose => tracing::warn!(
                "no dashboard password yet: the first person who opens the dashboard chooses it. Open it at once, before exposing it to the Internet; until then only that page answers"
            ),
            PasswordOrigin::GivenOverChosen => tracing::info!(
                "MINER_PASSWORD decides: the password chosen on the dashboard ({PASSWORD_FILE} in the data folder) is not used while it is set"
            ),
            PasswordOrigin::Chosen | PasswordOrigin::Given => {}
        }
    }
}

struct Stored {
    hash: String,
    // ! Once proven, compared like a given password: a script gives it with every request, and
    // hashing it each time would take the miner's memory and processor.
    proven: Option<[u8; 32]>,
    number: u64,
}

struct Shared {
    path: PathBuf,
    ask: Option<PathBuf>,
    stored: Mutex<Option<Stored>>,
}

pub struct ChosenPassword {
    shared: Arc<Shared>,
    asked: bool,
    places: Arc<Semaphore>,
    hashing: Arc<Semaphore>,
}

impl ChosenPassword {
    pub fn open(data_dir: &Path) -> Result<Self, PasswordFileError> {
        let path = data_dir.join(PASSWORD_FILE);
        let ask = data_dir.join(CHOOSE_FILE);
        let asked = std::fs::metadata(&ask).is_ok_and(|found| found.is_file());
        // ! The former one, readable or not, is replaced by the choice.
        let stored = if asked { None } else { read(&path)? };

        Ok(Self {
            shared: Arc::new(Shared {
                path,
                ask: asked.then_some(ask),
                stored: Mutex::new(stored),
            }),
            asked,
            places: Arc::new(Semaphore::new(HASHING_PLACES)),
            hashing: Arc::new(Semaphore::new(1)),
        })
    }

    fn to_choose(&self) -> bool {
        self.shared.number().is_none()
    }

    async fn matches(&self, given: &str, turn: HashingTurn) -> Option<PasswordProof> {
        let wanted = digest(given);

        if let Some(answer) = self.shared.already_proven(&wanted) {
            return answer;
        }

        // ! Without its turn it was already proven when it was looked at, so answered just above.
        let turn = turn.0?;
        let shared = self.shared.clone();
        let given = Zeroizing::new(given.to_owned());

        // ! The turn ends with the hashing, not with the request: a visitor who leaves starts no
        // second one beside it.
        tokio::task::spawn_blocking(move || {
            let _turn = turn;

            shared.verify(&given, wanted)
        })
        .await
        .ok()
        .flatten()
    }

    // ! Hashed, written and taken up in one piece, whatever becomes of the request: the file and
    // the password in use never differ.
    async fn keep(
        &self,
        next: String,
        write: impl FnOnce(&Shared, &str) -> Result<PasswordProof, PasswordRefusal> + Send + 'static,
    ) -> Result<PasswordProof, PasswordRefusal> {
        let next = Zeroizing::new(next);

        if next.trim().chars().count() < PASSWORD_MIN_CHARS || is_example(&next) {
            return Err(PasswordRefusal::TooWeak);
        }

        let hashing = self.hashing.clone().acquire_owned().await.ok();
        let shared = self.shared.clone();

        tokio::task::spawn_blocking(move || {
            let _hashing = hashing;

            write(&shared, &next)
        })
        .await
        .unwrap_or_else(|error| Err(PasswordRefusal::Storage(error.to_string())))
    }
}

impl Shared {
    fn number(&self) -> Option<u64> {
        locked(&self.stored).as_ref().map(|stored| stored.number)
    }

    fn unproven(&self) -> bool {
        locked(&self.stored)
            .as_ref()
            .is_some_and(|stored| stored.proven.is_none())
    }

    // ! `None`: only its hash can tell.
    fn already_proven(&self, wanted: &[u8; 32]) -> Option<Option<PasswordProof>> {
        let stored = locked(&self.stored);
        let Some(stored) = stored.as_ref() else {
            return Some(None);
        };
        let proven = stored.proven?;

        Some(bool::from(proven.ct_eq(wanted)).then_some(PasswordProof(stored.number)))
    }

    fn verify(&self, given: &str, wanted: [u8; 32]) -> Option<PasswordProof> {
        if let Some(answer) = self.already_proven(&wanted) {
            return answer;
        }

        let hash = locked(&self.stored).as_ref()?.hash.clone();

        crate::vault::password_kdf()
            .verify_password(given.as_bytes(), hash.as_str())
            .ok()?;

        let mut stored = locked(&self.stored);
        let stored = stored.as_mut()?;

        stored.proven = Some(wanted);

        Some(PasswordProof(stored.number))
    }

    fn choose(
        &self,
        next: &str,
        store: &impl ChoiceStore,
    ) -> Result<PasswordProof, PasswordRefusal> {
        if self.number().is_some() {
            return Err(PasswordRefusal::AlreadyChosen);
        }

        let hash = hashed(next)?;
        let content = file_content(&hash);

        if let Some(ask) = &self.ask {
            store.revoke_tokens().map_err(PasswordRefusal::Storage)?;
            // ! The file that asks becomes the password: one rename answers it and replaces the
            // former one, so a crash leaves the page asked for or the choice made.
            crate::fs::replace_private(ask, content.as_bytes())
                .and_then(|()| std::fs::rename(ask, &self.path))
                .map_err(storage)?;
            crate::fs::sync_parent(&self.path);
        } else if let Err(error) = crate::fs::write_private(&self.path, content.as_bytes()) {
            if error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(storage(error));
            }

            // ! Put there since the start, by a restored backup: that one is the password.
            *locked(&self.stored) =
                read(&self.path).map_err(|error| PasswordRefusal::Storage(error.to_string()))?;

            return Err(PasswordRefusal::AlreadyChosen);
        }

        store.password_kept();

        Ok(self.take_up(next, hash, 0))
    }

    fn change(&self, next: &str, proof: PasswordProof) -> Result<PasswordProof, PasswordRefusal> {
        if self.number() != Some(proof.0) {
            return Err(PasswordRefusal::Replaced);
        }

        let hash = hashed(next)?;

        crate::fs::replace_private(&self.path, file_content(&hash).as_bytes()).map_err(storage)?;

        Ok(self.take_up(next, hash, proof.0 + 1))
    }

    fn take_up(&self, password: &str, hash: String, number: u64) -> PasswordProof {
        *locked(&self.stored) = Some(Stored {
            hash,
            proven: Some(digest(password)),
            number,
        });

        PasswordProof(number)
    }
}

fn hashed(password: &str) -> Result<String, PasswordRefusal> {
    crate::vault::password_kdf()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|error| PasswordRefusal::Storage(error.to_string()))
}

fn file_content(hash: &str) -> String {
    format!("{hash}\n")
}

fn storage(error: std::io::Error) -> PasswordRefusal {
    PasswordRefusal::Storage(error.to_string())
}

fn drop_the_ask(data_dir: &Path) {
    let path = data_dir.join(CHOOSE_FILE);

    match std::fs::remove_file(&path) {
        Ok(()) => tracing::warn!(
            "{} was ignored and deleted: MINER_PASSWORD decides. Remove the variable first, then create the file again",
            path.display()
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(
            "delete {}: once MINER_PASSWORD is gone, it opens the page that chooses a password ({error})",
            path.display()
        ),
    }
}

fn read(path: &Path) -> Result<Option<Stored>, PasswordFileError> {
    let content = match std::fs::read(path) {
        Ok(content) => content,
        // ! A link to a missing file is a password out of reach, not one never chosen.
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && std::fs::symlink_metadata(path).is_err() =>
        {
            return Ok(None)
        }
        Err(source) => {
            return Err(PasswordFileError::Unreadable {
                path: path.to_owned(),
                source,
            })
        }
    };
    let hash = std::str::from_utf8(&content)
        .ok()
        .map(str::trim)
        .filter(|hash| {
            PasswordHash::new(hash)
                .is_ok_and(|parsed| parsed.algorithm == ARGON2ID_IDENT && parsed.hash.is_some())
        })
        .ok_or_else(|| PasswordFileError::Damaged(path.to_owned()))?;

    Ok(Some(Stored {
        hash: hash.to_owned(),
        proven: None,
        number: 0,
    }))
}
