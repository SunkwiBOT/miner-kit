use jiff::civil::Date;

use super::words::{Words, WORDS};

const FALLBACK: &str = "en";

fn words(language: &str) -> &'static Words {
    WORDS
        .iter()
        .find(|words| words.language == language)
        .or_else(|| WORDS.iter().find(|words| words.language == FALLBACK))
        .unwrap_or(&WORDS[0])
}

// ! "Wednesday, December 9": the line it opens starts with a capital in every language.
pub(super) fn date(language: &str, day: Date) -> String {
    let words = words(language);
    let weekday = words.weekdays[day.weekday().to_monday_zero_offset() as usize];
    let month = words.months[day.month() as usize - 1];
    let text = words
        .date
        .replace("{weekday}", weekday)
        .replace("{day}", &day.day().to_string())
        .replace("{month}", month);
    let mut letters = text.chars();

    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

// ! "9 hr 20 min", "35 min", as the dashboard's `shortDuration` writes hours.
pub(super) fn duration(
    language: &str,
    minutes: i64,
    number: impl Fn(&str, i64) -> String,
) -> String {
    let words = words(language);
    let unit = |forms: &[&str; 2], count: i64| {
        forms[usize::from(count != 1)].replace("{count}", &number(language, count))
    };
    let (hours, minutes) = (minutes / 60, minutes % 60);

    match (hours, minutes) {
        (0, minutes) => unit(&words.minutes, minutes),
        (hours, 0) => unit(&words.hours, hours),
        (hours, minutes) => format!(
            "{} {}",
            unit(&words.hours, hours),
            unit(&words.minutes, minutes)
        ),
    }
}
