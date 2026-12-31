// ! The summary of a day: when it is due (`schedule`), what it says, as a line for the channels that
// take text and as a picture this app draws itself for the others. The app counts the day; its
// texts, colours and maker come with it (`Look`).

mod day;
mod draw;
mod lettering;
mod pictures;
pub mod schedule;
mod words;

use std::sync::LazyLock;

use bytes::Bytes;
use jiff::civil::Date;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Semaphore;

use crate::chosen_avatar::ChosenAvatar;
use crate::notifications::format::{Line, Mark, Segment, Style};
use crate::notifications::{Context, ImageCache, Layout, Notice};
use crate::predictions::bets::SummaryPick;
use crate::requests::RequestKind;
use crate::text::category_slug;

// ! How many rewards the picture shows; the others are counted.
pub const REWARDS_SHOWN: usize = 4;
// ! How many lines « to look at » has; the others are counted.
pub const ATTENTION_SHOWN: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SummaryFormat {
    #[default]
    Picture,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SummaryStyle {
    // ! The app's own cards.
    #[default]
    App,
    Strip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "SummarySettingsType"))]
#[serde(default)]
pub struct SummarySettings {
    pub enabled: bool,
    // ! Minutes since local midnight, in `time_zone`: a resolved IANA zone, as the daily pause's.
    pub minutes: u16,
    pub time_zone: String,
    pub format: SummaryFormat,
    pub style: SummaryStyle,
    // ! A summary for each account, at the same hour, instead of one for them all.
    pub per_account: bool,
    // ! The bets of the picked strategies with virtual points, in a part of their own.
    pub virtual_bets: bool,
    // ! None for every strategy, those to come included.
    pub virtual_picks: Option<Vec<SummaryPick>>,
}

impl Default for SummarySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            minutes: 21 * 60,
            time_zone: "UTC".to_owned(),
            format: SummaryFormat::default(),
            style: SummaryStyle::default(),
            per_account: false,
            virtual_bets: false,
            virtual_picks: None,
        }
    }
}

impl SummarySettings {
    pub fn valid(&self) -> bool {
        self.minutes < schedule::MINUTES_OF_DAY && crate::tz::parse(&self.time_zone).is_some()
    }
}

// ! What the page asks to see: its form's own choice, saved or not.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "SummaryPreviewRequestType")
)]
#[serde(deny_unknown_fields)]
pub struct SummaryPreviewRequest {
    pub format: SummaryFormat,
    pub style: SummaryStyle,
    pub language: String,
    pub time_zone: String,
    pub per_account: bool,
    pub virtual_bets: bool,
    pub virtual_picks: Option<Vec<SummaryPick>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "SummaryTestRequestType")
)]
#[serde(deny_unknown_fields)]
pub struct SummaryTestRequest {
    pub summary: SummaryPreviewRequest,
    pub target: crate::notifications::NotificationTestRequest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bets {
    pub won: u32,
    pub settled: u32,
}

// ! What the picked strategies won or lost with virtual points: never in the day's own figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualBets {
    pub net: i64,
    pub won: u32,
    pub settled: u32,
}

// ! An account or a channel, with its picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Portrait {
    // ! The nickname of an account that has one.
    pub name: String,
    // ! Written when no letter of the name can be drawn.
    pub login: String,
    pub avatar: Option<String>,
    pub chosen_avatar: Option<ChosenAvatar>,
    // ! A person's picture is round, a channel's square.
    pub channel: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attention {
    // ! The text's key: what this account or channel waits for.
    pub text: &'static str,
    pub of: Portrait,
}

// ! A reward got in the day, and the category it was got for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claimed {
    pub category: Option<String>,
    pub category_slug: Option<String>,
    // ! Its address on the platform's CDN.
    pub picture: Option<String>,
}

impl Claimed {
    fn of(&self, category: &str) -> bool {
        let category = category.trim();

        self.category
            .as_deref()
            .is_some_and(|name| name.trim().to_lowercase() == category.to_lowercase())
            || self
                .category_slug
                .as_deref()
                .is_some_and(|slug| !slug.is_empty() && slug == category_slug(category))
    }
}

// ! The pictures worth showing: those of the priority categories first, in the order of the
// accounts' lists (a category of several lists takes its best place), then the latest. `claimed`
// comes the latest first.
pub fn rewards_shown(claimed: Vec<Claimed>, priorities: &[Vec<&str>]) -> Vec<Option<String>> {
    let mut placed: Vec<(usize, Option<String>)> = claimed
        .into_iter()
        .map(|claim| {
            let place = priorities
                .iter()
                .filter_map(|list| list.iter().position(|category| claim.of(category)))
                .min();

            (place.unwrap_or(usize::MAX), claim.picture)
        })
        .collect();

    placed.sort_by_key(|(place, _)| *place);
    placed.truncate(REWARDS_SHOWN);
    placed.into_iter().map(|(_, picture)| picture).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Day {
    pub date: Date,
    pub accounts: u32,
    // ! The one account it is about, named in place of the count: a summary per account.
    pub account: Option<Portrait>,
    pub points: i64,
    pub minutes: i64,
    pub bets: Bets,
    // ! None while the part is off: with no bet settled, it says so.
    pub virtual_bets: Option<VirtualBets>,
    pub drops: u32,
    // ! The text's key: what the platform counts as one, and how many there are.
    pub drops_label: &'static str,
    // ! The addresses of the drops' pictures, in the order of `rewards_shown`; a drawing of the
    // app's own stands for one without.
    pub rewards: Vec<Option<String>>,
    pub attention: Vec<Attention>,
}

impl Day {
    // ! Something happened in it, whatever waits for its user now.
    pub fn earned(&self) -> bool {
        self.points != 0
            || self.minutes != 0
            || self.bets.settled != 0
            || self.drops != 0
            || self.virtual_bets.is_some_and(|bets| bets.settled != 0)
    }

    pub fn empty(&self) -> bool {
        !self.earned() && self.attention.is_empty()
    }

    // ! The cat sleeps.
    fn quiet(&self) -> bool {
        self.drops == 0 && self.attention.is_empty()
    }
}

pub struct Theme {
    // ! The coloured band the cat sits on, and what is written on it.
    pub band: &'static str,
    pub on_band: &'static str,
    pub background: &'static str,
    pub card: &'static str,
    pub border: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub points: &'static str,
    pub success: &'static str,
    pub drops: &'static str,
    pub warning: &'static str,
    pub warning_card: &'static str,
}

// ! The app's own colours and words, and who makes it.
pub struct Look {
    pub theme: Theme,
    pub maker: &'static str,
    // ! SVG.
    pub maker_logo: &'static [u8],
    pub site: &'static str,
    pub text: fn(&str, &str, &[(&str, &str)]) -> String,
    pub number: fn(&str, i64) -> String,
    pub accent: u32,
}

// ! Every text of a day, written once for the line and the picture.
struct Told {
    title: String,
    date: String,
    accounts: String,
    points: String,
    points_label: String,
    watched: String,
    watched_label: String,
    bets: String,
    bets_label: String,
    virtual_title: String,
    virtual_note: String,
    summary_virtual_net: String,
    virtual_net_label: String,
    virtual_bets: String,
    drops: String,
    drops_label: String,
    no_drops: String,
    all_well: String,
    to_look_at: String,
}

impl Look {
    fn told(&self, day: &Day, language: &str) -> Told {
        let text = |key: &str| (self.text)(language, key, &[]);
        let number = |value: i64| (self.number)(language, value);
        let signed = |value: i64| {
            let sign = if value > 0 { "+" } else { "" };

            format!("{sign}{}", number(value))
        };
        let won = |won: u32, settled: u32| {
            if settled == 0 {
                return number(0);
            }

            (self.text)(
                language,
                "summary_bets_count",
                &[
                    ("won", &number(i64::from(won))),
                    ("total", &number(i64::from(settled))),
                ],
            )
        };
        let tried = day.virtual_bets.unwrap_or(VirtualBets {
            net: 0,
            won: 0,
            settled: 0,
        });

        Told {
            title: text("summary_title"),
            date: day::date(language, day.date),
            accounts: match &day.account {
                Some(account) => account.name.clone(),
                None => (self.text)(
                    language,
                    "common_accounts_count",
                    &[("accountCount", &number(i64::from(day.accounts)))],
                ),
            },
            points: signed(day.points),
            points_label: text("stats_tile_points"),
            watched: day::duration(language, day.minutes, self.number),
            watched_label: text("summary_watched"),
            bets: won(day.bets.won, day.bets.settled),
            bets_label: text("summary_bets"),
            virtual_title: text("summary_virtual_title"),
            virtual_note: text("summary_virtual_note"),
            summary_virtual_net: signed(tried.net),
            virtual_net_label: text("summary_virtual_net"),
            virtual_bets: won(tried.won, tried.settled),
            drops: number(i64::from(day.drops)),
            drops_label: text(day.drops_label),
            no_drops: text("summary_no_drops"),
            all_well: text("summary_all_well"),
            to_look_at: text("summary_to_look_at"),
        }
    }

    fn attention(&self, language: &str, key: &str, name: &str) -> String {
        let name = (self.text)(language, "common_label", &[("label", name)]);

        format!("{name} {}", (self.text)(language, key, &[]))
    }

    fn powered_by(&self, language: &str) -> String {
        (self.text)(language, "summary_powered_by", &[("maker", self.maker)])
    }
}

// ! The day in lines, each figure bold: Discord, Telegram and any other channel write its marks
// their own way.
fn line(look: &Look, told: &Told, day: &Day, language: &str) -> Line {
    let bold = || Mark::Style(Style::Bold);
    let figure = |segments: &mut Vec<Segment>, value: &str, label: &str| {
        let label = (look.text)(language, "common_label", &[("label", label)]);

        segments.push(Segment::Text(format!("\n{label} ")));
        segments.push(Segment::Open(bold()));
        segments.push(Segment::Text(value.to_owned()));
        segments.push(Segment::Close(bold()));
    };
    let mut segments = vec![Segment::Text(format!("{} · {}", told.date, told.accounts))];

    figure(&mut segments, &told.points, &told.points_label);
    figure(&mut segments, &told.watched, &told.watched_label);

    if day.bets.settled > 0 {
        figure(&mut segments, &told.bets, &told.bets_label);
    }

    if day.drops > 0 {
        figure(&mut segments, &told.drops, &told.drops_label);
    }

    if day.attention.is_empty() {
        segments.push(Segment::Text(format!("\n{}", told.all_well)));
    } else {
        segments.push(Segment::Text("\n\n".to_owned()));
        segments.push(Segment::Open(bold()));
        segments.push(Segment::Text(told.to_look_at.clone()));
        segments.push(Segment::Close(bold()));

        for item in &day.attention {
            segments.push(Segment::Text(format!(
                "\n{}",
                look.attention(language, item.text, &item.of.name)
            )));
        }
    }

    if day.virtual_bets.is_some() {
        segments.push(Segment::Text("\n\n".to_owned()));
        segments.push(Segment::Open(bold()));
        segments.push(Segment::Text(told.virtual_title.clone()));
        segments.push(Segment::Close(bold()));
        segments.push(Segment::Text(format!(" · {}", told.virtual_note)));
        figure(
            &mut segments,
            &told.summary_virtual_net,
            &told.virtual_net_label,
        );
        figure(&mut segments, &told.virtual_bets, &told.bets_label);
    }

    Line(segments)
}

fn plain(line: &Line) -> String {
    line.0
        .iter()
        .filter_map(|segment| match segment {
            Segment::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

// ! One picture decoded or drawn at a time, off the app's own threads: a page asking for previews never takes
// more than one core.
static DRAWING: LazyLock<Semaphore> = LazyLock::new(|| Semaphore::new(1));

// ! The day as a notice about no account. A picture that cannot be drawn leaves its text.
pub async fn notice<K: RequestKind>(
    look: &'static Look,
    images: Option<&ImageCache<K>>,
    day: Day,
    format: SummaryFormat,
    style: SummaryStyle,
    language: &'static str,
) -> Notice {
    let told = look.told(&day, language);
    let line = line(look, &told, &day, language);
    let detail = plain(&line);
    let title = told.title.clone();
    let event = json!({
        "kind": "DAILY_SUMMARY",
        "at": Timestamp::now(),
        "title": title,
        "detail": detail,
        "context": {
            "date": day.date,
            "accounts": day.accounts,
            "points": day.points,
            "minutes": day.minutes,
            "bets_won": day.bets.won,
            "bets_settled": day.bets.settled,
            "account": day.account.as_ref().map(|account| account.login.as_str()),
            "virtual_bets": day.virtual_bets.map(|bets| json!({
                "net": bets.net,
                "won": bets.won,
                "settled": bets.settled,
            })),
            "drops": day.drops,
        },
    });
    let picture = match format {
        SummaryFormat::Text => None,
        SummaryFormat::Picture => picture(look, images, told, day, style, language).await,
    };

    Notice {
        title: title.clone(),
        detail: Some(detail),
        quote: None,
        label: title,
        color: look.accent,
        at: Timestamp::now(),
        account_id: String::new(),
        account_login: String::new(),
        context: Context::default(),
        language,
        lead: None,
        event,
        layout: Layout::Summary { line, picture },
        page_url: None,
        group_key: None,
        merged: Vec::new(),
        mentions: Vec::new(),
    }
}

async fn picture<K: RequestKind>(
    look: &'static Look,
    images: Option<&ImageCache<K>>,
    mut told: Told,
    mut day: Day,
    style: SummaryStyle,
    language: &'static str,
) -> Option<Bytes> {
    let drops = day.drops as usize;
    let more = day.attention.len().saturating_sub(ATTENTION_SHOWN);

    // ! Only what the picture shows is read; the last tile of a longer row counts the others.
    day.rewards.resize(
        if drops > REWARDS_SHOWN {
            REWARDS_SHOWN - 1
        } else {
            drops
        },
        None,
    );
    day.attention.truncate(ATTENTION_SHOWN);

    if let Some(account) = &day.account {
        told.accounts = lettering::legible(&account.name).unwrap_or_else(|| account.login.clone());
    }

    let images = pictures::read(images, &day).await;
    let _turn = DRAWING.acquire().await.ok()?;
    let drawn = tokio::task::spawn_blocking(move || {
        draw::Drawing {
            look,
            told,
            day,
            more,
            images,
            language,
        }
        .png(style)
    })
    .await;

    match drawn {
        Ok(Some(bytes)) => Some(Bytes::from(bytes)),
        _ => {
            tracing::warn!("the day's summary goes out as text: its picture was not drawn");

            None
        }
    }
}
