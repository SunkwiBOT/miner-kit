// ! The picture a user draws for an account, shown inside the app and in its notifications in place
// of the platform's, which it never overwrites. Only its seed is kept: the app draws it itself, with
// no request. DiceBear's « Identicon » (CC0 1.0), as the product sites draw their accounts': the same
// seed gives the same picture there. `ui/src/lib/accounts/chosen-avatar.ts` draws it for the page.

use std::fmt::Write;

use base64::Engine;
use serde::{Deserialize, Serialize};

const SEED_LENGTH: usize = 32;
const GRID: usize = 5;
const BACKGROUNDS: [&str; 3] = ["#e3d4ff", "#efe6ff", "#f4eefe"];
const COLORS: [&str; 19] = [
    "#1499da", "#159fbf", "#15a2a9", "#15a594", "#15a876", "#40a843", "#448ef4", "#7681f5",
    "#7a9f12", "#9975ea", "#9b9312", "#b18911", "#b46bd6", "#c67c11", "#ca62bb", "#d95c9a",
    "#de6811", "#e25a75", "#e45e4d",
];
// ! `x` a filled cell; in the order the drawing picks them, as the colours above.
const ROWS: [&[u8; GRID]; 7] = [
    b"ooxoo", b"oxoxo", b"oxxxo", b"xooox", b"xoxox", b"xxoxx", b"xxxxx",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the picture's seed is not {SEED_LENGTH} lowercase hexadecimal characters")]
pub struct InvalidSeed;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "ChosenAvatarType"))]
pub struct ChosenAvatar {
    pub seed: String,
    // ! The picture itself, a `data:` address any page can show.
    pub image: String,
}

impl ChosenAvatar {
    pub fn new(seed: &str) -> Result<Self, InvalidSeed> {
        let svg = Drawing::new(seed)?.svg();

        Ok(Self {
            seed: seed.to_owned(),
            image: format!(
                "data:image/svg+xml;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(svg)
            ),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawing {
    background: &'static str,
    color: &'static str,
    rows: [&'static [u8; GRID]; GRID],
}

impl Drawing {
    pub fn new(seed: &str) -> Result<Self, InvalidSeed> {
        let hexadecimal = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');

        if seed.len() != SEED_LENGTH || !seed.bytes().all(hexadecimal) {
            return Err(InvalidSeed);
        }

        let row = |number| {
            let draw = Draws::new(seed, &format!("row0{number}Variant")).next();

            ROWS[index(draw, ROWS.len())]
        };

        Ok(Self {
            background: first_shuffled(seed, "backgroundColor", BACKGROUNDS),
            color: first_shuffled(seed, "rowColor", COLORS),
            rows: [row(1), row(2), row(3), row(4), row(5)],
        })
    }

    pub fn svg(&self) -> String {
        let mut cells = String::new();

        for (y, row) in self.rows.iter().enumerate() {
            for (x, _) in row.iter().enumerate().filter(|(_, cell)| **cell == b'x') {
                let _ = write!(cells, "M{x} {y}h1v1h-1z");
            }
        }

        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {GRID} {GRID}\" \
             shape-rendering=\"crispEdges\"><path fill=\"{}\" d=\"M0 0h{GRID}v{GRID}H0z\"/>\
             <path fill=\"{}\" d=\"{cells}\"/></svg>",
            self.background, self.color
        )
    }

    // ! For what shows no SVG, Discord first: `GRID * scale` pixels a side.
    pub fn png(&self, scale: usize) -> Vec<u8> {
        let side = GRID * scale;
        let mut pixels = Vec::with_capacity(side * side);

        for row in self.rows {
            let line: Vec<u8> = row
                .iter()
                .flat_map(|cell| std::iter::repeat_n(u8::from(*cell == b'x'), scale))
                .collect();

            for _ in 0..scale {
                pixels.extend_from_slice(&line);
            }
        }

        let palette: Vec<u8> = [self.background, self.color]
            .into_iter()
            .flat_map(channels)
            .collect();
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, side as u32, side as u32);

        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_palette(palette);

        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&pixels))
            .expect("a whole picture is written to memory");

        bytes
    }
}

fn channels(color: &str) -> [u8; 3] {
    let value = u32::from_str_radix(&color[1..], 16).expect("the colours above");

    [(value >> 16) as u8, (value >> 8) as u8, value as u8]
}

// ! DiceBear's draws (`@dicebear/core`): Mulberry32 seeded by the FNV-1a hash of `seed:key`.
struct Draws(u32);

impl Draws {
    fn new(seed: &str, key: &str) -> Self {
        let hash = [seed, ":", key]
            .into_iter()
            .flat_map(str::bytes)
            .fold(0x811c_9dc5_u32, |hash, byte| {
                (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
            });

        Self(hash)
    }

    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);

        let mut mixed = (self.0 ^ (self.0 >> 15)).wrapping_mul(self.0 | 1);

        mixed ^= mixed.wrapping_add((mixed ^ (mixed >> 7)).wrapping_mul(mixed | 61));
        mixed ^ (mixed >> 14)
    }
}

// ! `floor(draw / 2^32 * count)`, exactly.
fn index(draw: u32, count: usize) -> usize {
    ((u64::from(draw) * count as u64) >> 32) as usize
}

fn first_shuffled<const N: usize>(
    seed: &str,
    key: &str,
    mut colors: [&'static str; N],
) -> &'static str {
    let mut draws = Draws::new(seed, key);

    for last in (1..N).rev() {
        colors.swap(last, index(draws.next(), last + 1));
    }

    colors[0]
}
