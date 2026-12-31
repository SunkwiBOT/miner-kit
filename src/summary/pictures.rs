// ! The small pictures inside the summary's: read through the notifications' own cache, which
// fetches from the platform's CDN only, and drawn as initials when one is missing or unreadable.

use base64::Engine;
use futures_util::future::join_all;
use resvg::tiny_skia::{Pixmap, Transform};
use tokio::time::timeout;

use super::lettering;
use super::{Day, Portrait, DRAWING};
use crate::notifications::ImageCache;
use crate::requests::RequestKind;

// ! Decoded, a picture takes 4 bytes a pixel: a small file can hold a huge one.
const SIDE_MAX: usize = 2048;
// ! Twice the largest place it is drawn at.
const SIDE_HELD: usize = 200;
// ! For them all: past it, those still missing are done without.
const WAIT: std::time::Duration = std::time::Duration::from_secs(10);
const HUES: u32 = 360;
const INITIALS_MAX: usize = 2;

// ! A `data:` address the drawing holds, or `None` for the initials.
pub(super) type Image = Option<String>;

pub(super) struct Images {
    pub rewards: Vec<Image>,
    pub attention: Vec<Image>,
}

pub(super) async fn read<K: RequestKind>(cache: Option<&ImageCache<K>>, day: &Day) -> Images {
    let rewards = join_all(
        day.rewards
            .iter()
            .map(|picture| fetched(cache, picture.as_deref())),
    );
    let attention = join_all(day.attention.iter().map(|item| portrait(cache, &item.of)));
    let (rewards, attention) = tokio::join!(rewards, attention);

    Images { rewards, attention }
}

async fn portrait<K: RequestKind>(cache: Option<&ImageCache<K>>, of: &Portrait) -> Image {
    match &of.chosen_avatar {
        Some(chosen) => Some(chosen.image.clone()),
        None => fetched(cache, of.avatar.as_deref()).await,
    }
}

async fn fetched<K: RequestKind>(cache: Option<&ImageCache<K>>, url: Option<&str>) -> Image {
    let (cache, url) = (cache?, url?);
    let bytes = timeout(WAIT, async {
        let path = cache.fetch(url).await.ok()?;

        tokio::fs::read(path).await.ok()
    })
    .await
    .ok()
    .flatten()?;

    drawn(bytes).await
}

async fn drawn(bytes: impl AsRef<[u8]> + Send + 'static) -> Image {
    let _turn = DRAWING.acquire().await.ok()?;

    tokio::task::spawn_blocking(move || embedded(bytes.as_ref()))
        .await
        .ok()
        .flatten()
}

// ! Drawn once, small, and held so: a platform gives pictures as large as their owner sent them, and
// the summary would decode them all together. One that cannot be decoded leaves nothing drawn.
pub(super) fn embedded(bytes: &[u8]) -> Image {
    let size = imagesize::blob_size(bytes).ok()?;
    let longest = size.width.max(size.height);

    if longest > SIDE_MAX {
        return None;
    }

    let media = match imagesize::image_type(bytes).ok()? {
        imagesize::ImageType::Png => "png",
        imagesize::ImageType::Jpeg => "jpeg",
        imagesize::ImageType::Gif => "gif",
        imagesize::ImageType::Webp => "webp",
        _ => return None,
    };
    let side =
        |side: usize| u32::try_from((side * SIDE_HELD.min(longest)).div_ceil(longest.max(1))).ok();
    let (width, height) = (side(size.width)?, side(size.height)?);
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\">\
         <image width=\"{width}\" height=\"{height}\" preserveAspectRatio=\"none\" \
         href=\"{}\"/></svg>",
        address(media, bytes)
    );
    let tree = lettering::read(&svg).ok()?;
    let mut map = Pixmap::new(width, height)?;

    resvg::render(&tree, Transform::identity(), &mut map.as_mut());

    if map.pixels().iter().all(|pixel| pixel.alpha() == 0) {
        return None;
    }

    Some(address("png", &map.encode_png().ok()?))
}

fn address(media: &str, bytes: &[u8]) -> String {
    format!(
        "data:image/{media};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

// ! As the dashboard writes a picture-less name (`initialsOf`, `avatarBackground`).
pub(super) fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().find(|letter| letter.is_alphanumeric()))
        .take(INITIALS_MAX)
        .flat_map(char::to_uppercase)
        .collect()
}

pub(super) fn background(name: &str) -> String {
    let hue = name
        .to_lowercase()
        .chars()
        .fold(0, |hash, letter| (hash * 31 + letter as u32) % HUES);

    oklch(0.5, 0.12, hue as f32)
}

fn oklch(lightness: f32, chroma: f32, hue: f32) -> String {
    let (sin, cos) = hue.to_radians().sin_cos();
    let (a, b) = (chroma * cos, chroma * sin);
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let channel = |linear: f32| {
        let linear = linear.clamp(0.0, 1.0);
        let encoded = if linear <= 0.003_130_8 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };

        (encoded * 255.0).round() as u8
    };

    format!(
        "#{:02x}{:02x}{:02x}",
        channel(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        channel(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s),
        channel(-0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s)
    )
}
