// ! An app accepts what either of its two keys signs: the usual one, of its `tauri.conf.json`,
// or the spare one, for the day the usual one is lost. The updater checks with one key only, so
// the one the signature names is picked here.

use base64::Engine;

// ! Anyone can write a key's number in a signature: it says which key to check with, nothing more.
pub(super) fn named_key<'a>(signature: &str, keys: [&'a str; 2]) -> Option<&'a str> {
    let number = key_number(signature)?;

    keys.into_iter().find(|key| key_number(key) == Some(number))
}

// ! In a key and in a signature alike: the second line holds two bytes for the algorithm, then
// the eight of the key's number.
fn key_number(encoded: &str) -> Option<[u8; 8]> {
    let line = decode(decode_text(encoded)?.lines().nth(1)?)?;

    line.get(2..10)?.try_into().ok()
}

pub(super) fn decode_text(encoded: &str) -> Option<String> {
    String::from_utf8(decode(encoded)?).ok()
}

fn decode(encoded: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()
}
