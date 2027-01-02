use std::collections::BTreeSet;
use std::sync::LazyLock;

use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
use regex::Regex;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum TitleMatch {
    // ! The whole title: « Win » is not « No win ».
    #[default]
    Equals,
    // ! One of the title's words, or several in a row.
    Contains,
}

// ! One title of an outcome the user bets on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "OutcomeTitleType"))]
pub struct OutcomeTitle {
    pub title: String,
    #[serde(rename = "match", default)]
    pub matched: TitleMatch,
    #[serde(default = "on")]
    pub enabled: bool,
}

// ! One text the title of a prediction may hold to be bet on, anywhere in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "TitleFilterType"))]
pub struct TitleFilter {
    pub text: String,
    #[serde(default = "on")]
    pub enabled: bool,
}

const fn on() -> bool {
    true
}

impl From<String> for OutcomeTitle {
    fn from(title: String) -> Self {
        Self {
            title,
            matched: TitleMatch::Equals,
            enabled: true,
        }
    }
}

impl From<String> for TitleFilter {
    fn from(text: String) -> Self {
        Self {
            text,
            enabled: true,
        }
    }
}

// ! A list, or the one text settings held before the lists: empty, it asked for nothing.
pub fn list_or_text<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + From<String>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored<T> {
        Text(String),
        List(Vec<T>),
    }

    Ok(match Stored::deserialize(deserializer)? {
        Stored::List(list) => list,
        Stored::Text(text) if text.trim().is_empty() => Vec::new(),
        Stored::Text(text) => vec![T::from(text)],
    })
}

#[expect(
    clippy::unwrap_used,
    reason = "the patterns are constants, read by the tests"
)]
fn pattern(source: &str) -> Regex {
    Regex::new(source).unwrap()
}

// ! Direction marks, zero-width characters and the signs that choose how an emoji is drawn.
static UNSEEN: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\p{Cf}\u{fe0e}\u{fe0f}]"));

static PICTURES: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"[\p{Extended_Pictographic}\p{Emoji_Modifier}\p{Regional_Indicator}\u{20e3}]")
});

// ! What a word goes on by, from the end of one part of a title to the start of the next. « 1.5 » is
// one number. The scripts left out are written without spaces: no word is told apart by its letters.
static JOINTS: LazyLock<[(Regex, Regex); 4]> = LazyLock::new(|| {
    const SPACED_LETTER: &str =
        r"[\p{L}\p{N}\p{M}--[\p{Han}\p{Hiragana}\p{Katakana}\p{Thai}\p{Lao}\p{Khmer}\p{Myanmar}]]";

    [
        (pattern(r".$"), pattern(r"^[\p{M}\p{Emoji_Modifier}]")),
        (pattern(r"\p{Nd}$"), pattern(r"^[.,]\p{Nd}")),
        (pattern(r"\p{Nd}[.,]$"), pattern(r"^\p{Nd}")),
        (
            pattern(&format!("{SPACED_LETTER}$")),
            pattern(&format!("^{SPACED_LETTER}")),
        ),
    ]
});

fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ! One title, ready to be compared, from the closest reading to the loosest. The dashboard's field
// that tries a title reads it the same way (`accepted-titles.ts`): both change together.
struct Reading {
    // ! Case and spaces alone left out.
    written: String,
    // ! Accents, look-alike letters and what cannot be seen left out too.
    plain: String,
    // ! Emoji and end punctuation left out too: nothing may be left.
    said: String,
}

impl Reading {
    fn of(title: &str) -> Self {
        let plain = plain(title);
        let bare = spaced(&PICTURES.replace_all(&plain, " "));
        let said = bare
            .trim_start_matches(|letter: char| {
                matches!(letter, '¿' | '¡') || letter.is_whitespace()
            })
            .trim_end_matches(|letter: char| {
                matches!(letter, '.' | '!' | '?' | ',' | ';' | ':' | '。' | '、')
                    || letter.is_whitespace()
            })
            .to_owned();

        Self {
            written: spaced(title).to_lowercase(),
            plain,
            said,
        }
    }
}

fn plain(title: &str) -> String {
    let seen = UNSEEN.replace_all(title, "");
    let apart = DecomposingNormalizerBorrowed::new_nfkd()
        .normalize(&seen)
        .to_lowercase();
    let mut plain = String::with_capacity(apart.len());
    let mut before = None;

    for letter in apart.chars() {
        match letter {
            // ! « й » is a letter of its own, not an accented « и ».
            '\u{300}'..='\u{36f}' if before != Some('и') => {}
            'ı' => plain.push('i'),
            'ł' => plain.push('l'),
            'ø' => plain.push('o'),
            'đ' => plain.push('d'),
            'ß' => plain.push_str("ss"),
            'ς' => plain.push('σ'),
            _ => plain.push(letter),
        }

        before = Some(letter);
    }

    // ! Put together again: « は » is no part of « ば ».
    ComposingNormalizerBorrowed::new_nfc()
        .normalize(&spaced(&plain))
        .into_owned()
}

fn joined(head: &str, tail: &str) -> bool {
    JOINTS
        .iter()
        .any(|(end, start)| end.is_match(head) && start.is_match(tail))
}

// ! `word` as whole words of `title`: « no » is in « No way », never in « Nobody ».
fn holds_word(title: &str, word: &str) -> bool {
    title.char_indices().any(|(from, _)| {
        let (head, tail) = title.split_at(from);

        tail.starts_with(word) && !joined(head, tail) && {
            let (head, tail) = title.split_at(from + word.len());

            !joined(head, tail)
        }
    })
}

impl TitleMatch {
    fn holds(self, title: &str, wanted: &str) -> bool {
        !wanted.is_empty()
            && match self {
                Self::Equals => title == wanted,
                Self::Contains => holds_word(title, wanted),
            }
    }
}

impl OutcomeTitle {
    // ! The outcomes this title takes: those that have it as it is written, else those that say the
    // same. « Win 🔵 » is never « Win 🔴 » while both are there.
    fn taken(&self, outcomes: &[Reading]) -> Vec<usize> {
        let wanted = Reading::of(&self.title);
        let those = |takes: &dyn Fn(&Reading) -> bool| -> Vec<usize> {
            outcomes
                .iter()
                .enumerate()
                .filter(|(_, outcome)| takes(outcome))
                .map(|(index, _)| index)
                .collect()
        };
        let as_written = those(&|outcome| self.matched.holds(&outcome.written, &wanted.written));

        if as_written.is_empty() {
            those(&|outcome| self.says_the_same(outcome, &wanted))
        } else {
            as_written
        }
    }

    // ! The looser comparison, and the only place it is made for an outcome. A title made of emoji or
    // punctuation alone says nothing without them.
    fn says_the_same(&self, outcome: &Reading, wanted: &Reading) -> bool {
        if wanted.said.is_empty() {
            self.matched.holds(&outcome.plain, &wanted.plain)
        } else {
            self.matched.holds(&outcome.said, &wanted.said)
        }
    }
}

// ! The places of the outcomes with an accepted title, in order.
pub fn accepted<'a>(
    titles: &[OutcomeTitle],
    outcomes: impl IntoIterator<Item = &'a str>,
) -> Vec<usize> {
    let outcomes: Vec<Reading> = outcomes.into_iter().map(Reading::of).collect();
    let taken: BTreeSet<usize> = titles
        .iter()
        .filter(|title| title.enabled)
        .flat_map(|title| title.taken(&outcomes))
        .collect();

    taken.into_iter().collect()
}

// ! A filter with nothing to look for lets every prediction through. One looks for a piece of the
// title: its emoji and its punctuation are part of it, its accents are not.
pub fn passes(filters: &[TitleFilter], prediction: &str) -> bool {
    let mut filters = filters
        .iter()
        .filter(|filter| filter.enabled)
        .map(|filter| Reading::of(&filter.text))
        .filter(|filter| !filter.written.is_empty())
        .peekable();

    if filters.peek().is_none() {
        return true;
    }

    let title = Reading::of(prediction);

    filters.any(|filter| {
        title.written.contains(&filter.written)
            || (!filter.plain.is_empty() && title.plain.contains(&filter.plain))
    })
}
