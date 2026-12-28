// ! The summary picture's letters: its fonts are embedded (a server's image holds none), each
// piece of a text takes the first one that draws it, and a text is measured as it will be drawn.

use std::fmt::Write;
use std::sync::{Arc, LazyLock};

use resvg::usvg::{self, fontdb, FontdbResolver, Options, Resolvers, Tree};
use skrifa::{charmap::Charmap, FontRef, MetadataProvider};

const INTER: &[u8] = include_bytes!("fonts/inter-regular.ttf");
const INTER_BOLD: &[u8] = include_bytes!("fonts/inter-bold.ttf");
const ARABIC: &[u8] = include_bytes!("fonts/noto-sans-arabic.ttf");
const THAI: &[u8] = include_bytes!("fonts/noto-sans-thai.ttf");
const JAPANESE: &[u8] = include_bytes!("fonts/noto-sans-jp.otf");
const CJK: &[u8] = include_bytes!("fonts/noto-sans-cjk.otf");

// ! A capital's height, of the text's size (Inter's own).
pub(super) const CAPITAL: f32 = 0.727;
// ! The faces other than Inter come in one weight: their bold is a stroke this wide, of the size.
const DRAWN_BOLD: f32 = 0.035;

pub(super) struct Face {
    family: &'static str,
    letters: Charmap<'static>,
    has_bold: bool,
}

impl Face {
    fn draws(&self, letter: char) -> bool {
        self.letters.map(letter).is_some()
    }
}

struct Fonts {
    faces: Vec<Face>,
    resolver: FontdbResolver,
}

static FONTS: LazyLock<Fonts> = LazyLock::new(|| {
    let mut database = fontdb::Database::new();

    for bytes in [INTER, INTER_BOLD, ARABIC, THAI, JAPANESE, CJK] {
        database.load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
    }

    let face = |family, bytes: &'static [u8], has_bold| Face {
        family,
        letters: FontRef::new(bytes).expect("an embedded font").charmap(),
        has_bold,
    };
    let database = Arc::new(database);

    Fonts {
        // ! In the order they are tried.
        faces: vec![
            face("Inter Variable", INTER, true),
            face("Noto Sans Arabic", ARABIC, false),
            face("Noto Sans Thai", THAI, false),
            face("Noto Sans CJK JP", JAPANESE, false),
            face("Noto Sans CJK SC", CJK, false),
        ],
        resolver: FontdbResolver::new(move || database),
    }
});

// ! The Japanese shapes of the characters Chinese writes otherwise: for the app's Japanese texts.
const JAPANESE_FACE: usize = 3;

pub(super) fn read(svg: &str) -> Result<Tree, usvg::Error> {
    let resolvers = Resolvers {
        font: &FONTS.resolver,
        ..Resolvers::default()
    };

    Tree::from_str(svg, &Options::default(), &resolvers)
}

fn drawn(letter: char) -> bool {
    FONTS.faces.iter().any(|face| face.draws(letter))
}

// ! A name without the emoji and signs no embedded font has; `None` when one of its letters or
// digits is missing too: what is left would name nobody.
pub(super) fn legible(name: &str) -> Option<String> {
    if name
        .chars()
        .any(|letter| letter.is_alphanumeric() && !drawn(letter))
    {
        return None;
    }

    let kept: String = name.chars().filter(|letter| drawn(*letter)).collect();
    let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");

    kept.chars().any(char::is_alphanumeric).then_some(kept)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lettering {
    pub size: f32,
    pub bold: bool,
    pub color: &'static str,
    pub japanese: bool,
}

// ! From the start of its line and its baseline: how wide, and how far its ink goes up (negative)
// and down.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Extent {
    pub width: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Lettering {
    pub fn sized(self, size: f32) -> Self {
        Self { size, ..self }
    }

    // ! An Arabic or Japanese name inside a French sentence: with one font family for the whole
    // text, the letters it lacks are silently left out.
    fn pieces<'a>(&self, text: &'a str) -> Vec<(&'static Face, &'a str)> {
        let mut pieces: Vec<(usize, usize, usize)> = Vec::new();

        for (at, letter) in text.char_indices() {
            let end = at + letter.len_utf8();
            let face = (0..FONTS.faces.len())
                .filter(|face| self.japanese || *face != JAPANESE_FACE)
                .find(|face| FONTS.faces[*face].draws(letter))
                .unwrap_or(0);

            match pieces.last_mut() {
                Some((known, _, until)) if *known == face => *until = end,
                _ => pieces.push((face, at, end)),
            }
        }

        pieces
            .into_iter()
            .map(|(face, from, until)| (&FONTS.faces[face], &text[from..until]))
            .collect()
    }

    pub fn write(&self, body: &mut String, text: &str, x: f32, y: f32, anchor: &str) {
        let weight = if self.bold { 700 } else { 400 };
        let _ = write!(
            body,
            "<text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"{:.2}\" font-weight=\"{weight}\" \
             fill=\"{}\" text-anchor=\"{anchor}\" xml:space=\"preserve\">",
            self.size, self.color
        );

        for (face, piece) in self.pieces(text) {
            let _ = write!(body, "<tspan font-family=\"'{}'\"", face.family);

            if self.bold && !face.has_bold {
                let _ = write!(
                    body,
                    " stroke=\"{}\" stroke-width=\"{:.2}\" stroke-linejoin=\"round\"",
                    self.color,
                    self.size * DRAWN_BOLD
                );
            }

            let _ = write!(body, ">{}</tspan>", escaped(piece));
        }

        body.push_str("</text>");
    }

    pub fn measure(&self, text: &str) -> Extent {
        let mut svg = String::from(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4000\" height=\"4000\">",
        );

        self.write(&mut svg, text, 0.0, 2000.0, "start");
        svg.push_str("</svg>");

        let tree = read(&svg).ok();
        let written = tree.as_ref().and_then(|tree| {
            tree.root().children().iter().find_map(|node| match node {
                usvg::Node::Text(text) => Some(text),
                _ => None,
            })
        });

        written
            .and_then(|written| {
                let ink = written.flattened().abs_bounding_box()?;

                Some(Extent {
                    width: written.abs_bounding_box().right(),
                    top: ink.top() - 2000.0,
                    bottom: ink.bottom() - 2000.0,
                })
            })
            .unwrap_or_default()
    }

    // ! As large as it fits in that width, its own size at most.
    pub fn fitted(self, text: &str, width: f32) -> Self {
        let wide = self.measure(text).width;

        if wide <= width {
            self
        } else {
            self.sized(self.size * width / wide)
        }
    }

    // ! A text that names someone, on one line: smaller down to `smallest`, then its name cut.
    pub fn named(
        self,
        name: &str,
        width: f32,
        smallest: f32,
        sentence: impl Fn(&str) -> String,
    ) -> (Self, String) {
        let whole = sentence(name);
        let fitted = self.fitted(&whole, width);

        if fitted.size >= smallest {
            return (fitted, whole);
        }

        let small = self.sized(smallest);
        let letters: Vec<char> = name.chars().collect();

        (1..letters.len())
            .rev()
            .map(|kept| {
                let start: String = letters[..kept].iter().collect();

                sentence(&format!("{}…", start.trim_end()))
            })
            .find(|text| small.measure(text).width <= width)
            .map_or_else(|| (fitted, whole), |text| (small, text))
    }
}

pub(super) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
