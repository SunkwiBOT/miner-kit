// ! A phone notification through ntfy (https://ntfy.sh), or a server of the user's: the event's
// kind as its title, its sentence as its text, its picture, and its page behind a tap.

use std::borrow::Cow;

use reqwest::header::{HeaderValue, AUTHORIZATION};
use reqwest::StatusCode;
use serde::Serialize;
use url::Url;

use super::clip::{clip, clip_line, LineTarget};
use super::format::{Mark, Mention, Style};
use super::{
    address, browser, channel_name, retry_after_header, Answer, Context, Error, Layout, Notice,
    NtfySettings, Result, Shared, NTFY_SERVER, NTFY_TOPIC_MAX_CHARS,
};
use crate::requests::RequestKind;

// ! The user's own server can name them: the requests list shows no target.
const TARGET: &str = "";
// ! ntfy turns a text over 4096 bytes into an attached file: kept under, in bytes.
const MESSAGE_MAX: usize = 3900;
const TITLE_MAX: usize = 250;

// ! The message as ntfy gets it, and as the settings page previews it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "NtfyMessageType"))]
pub struct NtfyMessage {
    pub title: String,
    pub text: String,
    // ! The picture, by address: the phone reads it itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub attach: Option<String>,
}

#[derive(Serialize)]
struct Publication<'a> {
    topic: &'a str,
    title: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    attach: Option<String>,
    icon: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    click: Option<&'a str>,
}

pub(super) async fn send<K: RequestKind>(
    shared: &Shared<K>,
    settings: &NtfySettings,
    notice: &Notice,
) -> Result<Answer> {
    let allow_private = shared.private_addresses_allowed(settings.allow_local);
    let url = server(&settings.server, allow_private)?;
    let topic = topic(&settings.topic)?;
    let token = token(&settings.token)?;
    let NtfyMessage {
        title,
        text,
        mut attach,
    } = message(shared, notice);

    if let Some(picture) = attach.as_mut() {
        if shared.test_picture(picture).is_some() {
            shared.brand.logo_url.clone_into(picture);
        }
    }

    // ! Published at the server's root as JSON: a header would hold no accent.
    let mut request = shared.client(allow_private).post(url).json(&Publication {
        topic,
        title,
        message: text,
        attach,
        icon: shared.brand.logo_url,
        click: notice.page_url.as_deref(),
    });

    if let Some(token) = token {
        request = request.header(AUTHORIZATION, token);
    }

    let response = shared
        .requests
        .start(shared.kinds.ntfy, TARGET)
        .account(notice.account())
        .send(request)
        .await?;
    let status = response.status();
    let retry_after = if status == StatusCode::TOO_MANY_REQUESTS {
        retry_after_header(&response)
    } else {
        None
    };

    Ok(Answer {
        status,
        retry_after,
        pause: None,
    })
}

// ! An emptied field is the official server. ntfy answers at the root of its address only: a
// path would be read as a topic, and get the raw JSON as its text.
pub(super) fn server(server: &str, allow_private: bool) -> Result<Url> {
    let server = Some(server.trim())
        .filter(|server| !server.is_empty())
        .unwrap_or(NTFY_SERVER);
    let url = address("ntfy server", server, allow_private)?;

    if url.path() != "/" || url.query().is_some() {
        return Err(Error::failed("the ntfy server's address must have no path"));
    }

    Ok(url)
}

pub(super) fn topic(topic: &str) -> Result<&str> {
    let topic = topic.trim();
    let valid = (1..=NTFY_TOPIC_MAX_CHARS).contains(&topic.len())
        && topic
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));

    valid
        .then_some(topic)
        .ok_or_else(|| Error::failed("ntfy topic is not valid"))
}

pub(super) fn token(token: &str) -> Result<Option<HeaderValue>> {
    let token = token.trim();

    if token.is_empty() {
        return Ok(None);
    }

    let mut header = HeaderValue::from_str(&format!("Bearer {token}"))
        .map_err(|_| Error::failed("ntfy token is not valid"))?;

    header.set_sensitive(true);

    Ok(Some(header))
}

struct NtfyLine<'a> {
    context: &'a Context,
}

// ! Plain text: the phone app shows no style everywhere, and a link is the notification's own tap.
impl LineTarget for NtfyLine<'_> {
    fn units(&self, written: &str) -> usize {
        written.len()
    }

    fn text(&self, part: &str, _code: Option<Style>, room: usize) -> (String, bool) {
        clip_bytes(part, room)
    }

    fn channel(&self, _code: bool, _link: bool) -> String {
        channel_name(self.context).unwrap_or_default().to_owned()
    }

    // ! Discord's alone: here it reads as typed.
    fn mention(&self, mention: &Mention) -> String {
        mention.to_string()
    }

    fn open<'a>(&self, _mark: &'a Mark) -> Cow<'a, str> {
        Cow::Borrowed("")
    }

    fn close<'a>(&self, _mark: &'a Mark) -> Cow<'a, str> {
        Cow::Borrowed("")
    }
}

pub(super) fn message<K: RequestKind>(shared: &Shared<K>, notice: &Notice) -> NtfyMessage {
    let text = match &notice.layout {
        Layout::Full => {
            clip_bytes(
                &browser::body_with(notice, notice.lead.as_deref()),
                MESSAGE_MAX,
            )
            .0
        }
        // ! The day in words: a file sent there is gone after a few hours, and a server of the
        // user's can refuse it.
        Layout::Line { line, .. } | Layout::Summary { line, .. } => {
            let target = NtfyLine {
                context: &notice.context,
            };

            clip_line(&notice.shown_line(line), MESSAGE_MAX, &target)
        }
    };

    NtfyMessage {
        title: clip_bytes(&notice.label, TITLE_MAX).0,
        text,
        attach: shared.shown_picture(notice).map(str::to_owned),
    }
}

fn clip_bytes(text: &str, max: usize) -> (String, bool) {
    clip(
        text.chars(),
        max,
        |ch| ch.len_utf8(),
        |clipped, ch| clipped.push(*ch),
    )
}
