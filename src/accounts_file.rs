// ! The file that moves accounts with their sign-in to another computer: the settings as the
// dashboard writes them (`ui/src/lib/accounts/settings-file.ts`), then each account's sign-in and
// proxy. With a password, all of it is sealed the way the vault seals with the app password, the
// same key derivation and cipher; only what opening it takes stays readable. A settings file alone
// keeps the version before this one: an older app refuses this one as a file it does not know,
// before it reads any of it.

use std::collections::HashSet;

use jiff::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::Value;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::vault::{random_salt, PasswordKdf, Row, Sealed, Vault, VaultError};

pub const VERSION: u32 = 3;
// ! Read whole in memory, by whoever holds the dashboard. A file is never written past it either.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
// ! It leaves this computer, where nothing slows down who tries passwords on it: the dashboard's
// own minimum.
pub const PASSWORD_MIN_CHARS: usize = crate::server::access::PASSWORD_MIN_CHARS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "AccountsFileProblem", repr(enum = name))
)]
pub enum Problem {
    #[error("the file is not JSON")]
    NotJson,
    #[error("the file is not an accounts file of this app")]
    NotOurs,
    #[error("the file comes from a newer version of the app")]
    Newer,
    #[error("the file is damaged")]
    Damaged,
    #[error("the file is too large")]
    TooLarge,
    #[error("the file asks for its password")]
    PasswordRequired,
    #[error("wrong password for this file")]
    WrongPassword,
}

// ! `T`: what signs the account in on its platform.
#[derive(Clone, Serialize, Deserialize)]
pub struct SignIn<T> {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_seed: Option<String>,
    // ! Its address may hold a password: it goes with the sign-in, never with the settings.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub proxy: String,
    pub token: T,
}

#[derive(Serialize)]
struct Written<'a, T> {
    kind: &'a str,
    version: u32,
    exported_at: Timestamp,
    accounts: &'a Value,
    sign_ins: &'a [SignIn<T>],
}

// ! `accounts` stays the text it is in the file, however deep or long its lists: the dashboard reads
// it, and only what it makes of it comes back here.
#[derive(Deserialize)]
pub struct Contents<T> {
    pub accounts: Box<RawValue>,
    pub sign_ins: Vec<SignIn<T>>,
}

#[derive(Deserialize)]
struct Envelope {
    kind: String,
    version: u64,
    protection: Option<Box<RawValue>>,
}

#[derive(Serialize)]
struct Protected<'a> {
    kind: &'a str,
    version: u32,
    protection: Protection,
}

#[derive(Serialize, Deserialize)]
struct Protection {
    kdf: PasswordKdf,
    salt: String,
    nonce: String,
    ciphertext: String,
    // ! Tells a file damaged on its way from a wrong password, which the cipher alone cannot. It
    // proves nothing against someone who rewrites the file: the cipher does.
    checksum: String,
}

impl Protection {
    fn sum(&self) -> String {
        let mut hash = Sha256::new();

        for part in [&self.salt, &self.nonce, &self.ciphertext] {
            hash.update(part.as_bytes());
            hash.update(b"\0");
        }

        hex::encode(hash.finalize())
    }
}

// ! Sealed to the app and the version named beside it.
fn row<'a>(kind: &'a str, version: &'a str) -> Row<'a> {
    Row {
        table: "accounts-file",
        column: kind,
        key: version,
    }
}

// ! An empty password is none: the file is then readable by whoever has it.
pub fn write<T: Serialize>(
    kind: &str,
    accounts: &Value,
    sign_ins: &[SignIn<T>],
    password: Option<&str>,
) -> Result<String, WriteError> {
    let plain = Zeroizing::new(serde_json::to_string(&Written {
        kind,
        version: VERSION,
        exported_at: Timestamp::now(),
        accounts,
        sign_ins,
    })?);

    let content = match password.filter(|password| !password.is_empty()) {
        None => plain.to_string(),
        Some(password) => {
            let salt = random_salt();
            let Sealed { nonce, ciphertext } = Vault::from_passphrase(password, &salt)?
                .seal(row(kind, &VERSION.to_string()), plain.as_bytes())?;
            let mut protection = Protection {
                kdf: PasswordKdf::CURRENT,
                salt,
                nonce,
                ciphertext,
                checksum: String::new(),
            };

            protection.checksum = protection.sum();

            serde_json::to_string(&Protected {
                kind,
                version: VERSION,
                protection,
            })?
        }
    };

    if content.len() > MAX_BYTES {
        return Err(WriteError::TooLarge);
    }

    Ok(content)
}

#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    #[error("the accounts do not fit in one file of {MAX_BYTES} bytes")]
    TooLarge,
    #[error("the accounts could not be written: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the accounts could not be sealed: {0}")]
    Seal(#[from] VaultError),
}

// ! Nothing here trusts the file: its size, then its version, its key derivation (only the one
// this app writes, or a crafted file would choose the memory and the time taken) and its checksum
// are looked at before any key is derived.
pub fn read<T: DeserializeOwned>(
    kind: &str,
    content: &str,
    password: Option<&str>,
) -> Result<Contents<T>, Problem> {
    if content.len() > MAX_BYTES {
        return Err(Problem::TooLarge);
    }

    let envelope: Envelope = serde_json::from_str(content).map_err(|error| {
        if error.is_data() {
            Problem::NotOurs
        } else if content.contains(kind) {
            Problem::Damaged
        } else {
            Problem::NotJson
        }
    })?;

    if envelope.kind != kind || envelope.version < u64::from(VERSION) {
        return Err(Problem::NotOurs);
    }

    if envelope.version > u64::from(VERSION) {
        return Err(Problem::Newer);
    }

    let Some(protection) = envelope.protection else {
        return contents(content.as_bytes());
    };
    let protection: Protection =
        serde_json::from_str(protection.get()).map_err(|_| Problem::Damaged)?;

    if protection.kdf != PasswordKdf::CURRENT || protection.sum() != protection.checksum {
        return Err(Problem::Damaged);
    }

    let password = password
        .filter(|password| !password.is_empty())
        .ok_or(Problem::PasswordRequired)?;
    let plain = Vault::from_passphrase(password, &protection.salt)
        .map_err(|_| Problem::Damaged)?
        .open(
            row(kind, &VERSION.to_string()),
            &Sealed {
                nonce: protection.nonce,
                ciphertext: protection.ciphertext,
            },
        )
        .map_err(|_| Problem::WrongPassword)?;

    contents(&plain)
}

fn contents<T: DeserializeOwned>(plain: &[u8]) -> Result<Contents<T>, Problem> {
    let contents: Contents<T> = serde_json::from_slice(plain).map_err(|_| Problem::Damaged)?;
    let mut seen = HashSet::new();

    if contents
        .sign_ins
        .iter()
        .any(|sign_in| sign_in.id.is_empty() || !seen.insert(sign_in.id.as_str()))
    {
        return Err(Problem::Damaged);
    }

    Ok(contents)
}

// ! `accounts`: the settings chosen for the file, as the dashboard writes them. `current_password`:
// the dashboard's or the app's own, asked again before any sign-in leaves.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "ExportAccountsRequestType")
)]
pub struct ExportRequest {
    #[cfg_attr(feature = "ts", ts(type = "unknown"))]
    pub accounts: Value,
    pub account_ids: Vec<String>,
    pub password: Option<String>,
    pub current_password: Option<String>,
}

#[derive(Clone, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "ExportAccountsResponseType")
)]
pub struct ExportResponse {
    pub content: String,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "OpenAccountsFileRequestType")
)]
pub struct OpenRequest {
    pub content: String,
    pub password: Option<String>,
}

// ! An account of the file, without what signs it in.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "FileSignInType"))]
pub struct FoundSignIn {
    pub id: String,
    pub login: String,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub avatar_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub nickname: Option<String>,
    pub has_proxy: bool,
}

impl<T> From<&SignIn<T>> for FoundSignIn {
    fn from(sign_in: &SignIn<T>) -> Self {
        Self {
            id: sign_in.id.clone(),
            login: sign_in.login.clone(),
            display_name: sign_in.display_name.clone(),
            avatar_url: sign_in.avatar_url.clone(),
            nickname: sign_in.nickname.clone(),
            has_proxy: !sign_in.proxy.is_empty(),
        }
    }
}

// ! `S`: the app's settings of an account; `new_account`: what one starts with.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "AccountsFileOpeningType")
)]
pub enum Opening<S> {
    Opened {
        #[cfg_attr(feature = "ts", ts(type = "unknown"))]
        accounts: Box<RawValue>,
        sign_ins: Vec<FoundSignIn>,
        new_account: S,
    },
    Refused {
        problem: Problem,
    },
}

// ! Only the accounts it names are taken from the file. `settings`: what a new one starts with; one
// already here keeps its own.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "ImportAccountsRequestType")
)]
pub struct ImportRequest<S> {
    pub content: String,
    pub password: Option<String>,
    pub accounts: Vec<ChosenAccount<S>>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "ChosenAccountType"))]
pub struct ChosenAccount<S> {
    pub id: String,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub settings: Option<S>,
}
