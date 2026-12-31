// ! The summary's picture, as an SVG its own renderer turns into a PNG: the app's cards under a
// coloured band (`SummaryStyle::App`, 4:3, the tallest Discord shows whole), or a short strip.
// Discord shows either at a third of its size: no text under `SMALLEST`.

use std::fmt::Write;

use base64::Engine;
use resvg::tiny_skia::{Pixmap, Transform};

use super::lettering::{self, legible, Lettering, CAPITAL};
use super::pictures::{background, initials, Image, Images};
use super::{Attention, Day, Look, SummaryStyle, Told};

const WIDTH: f32 = 1200.0;
const MARGIN: f32 = 40.0;
const RIGHT: f32 = WIDTH - MARGIN;
const APP_HEIGHT: f32 = 900.0;
const STRIP_HEIGHT: f32 = 480.0;
// ! What the strip grows by for the virtual bets.
const STRIP_VIRTUAL: f32 = 116.0;

// ! Where each part of the cards stands. The picture keeps its height with the virtual bets in it:
// the others give them their room.
struct Rows {
    band: f32,
    title: (f32, f32),
    date: (f32, f32),
    cat: (f32, f32),
    tiles: (f32, f32),
    figure: f32,
    label: f32,
    // ! From a figure's baseline to its label's.
    label_below: f32,
    drops: (f32, f32),
    reward: f32,
    virtual_bets: (f32, f32),
    to_look_at: (f32, f32),
    all_well: (f32, f32),
    footer: f32,
}

const ROWS: Rows = Rows {
    band: 210.0,
    title: (60.0, 98.0),
    date: (38.0, 160.0),
    cat: (1030.0, 0.52),
    tiles: (250.0, 210.0),
    figure: 62.0,
    label: 36.0,
    label_below: 84.0,
    drops: (492.0, 150.0),
    reward: 116.0,
    virtual_bets: (0.0, 0.0),
    to_look_at: (668.0, 150.0),
    all_well: (692.0, 110.0),
    footer: 868.0,
};

// ! Without anything to look at, the drops take some of the room it leaves.
const ROWS_WELL: Rows = Rows {
    drops: (492.0, 170.0),
    ..ROWS
};

const ROWS_VIRTUAL: Rows = Rows {
    band: 168.0,
    title: (56.0, 80.0),
    date: (36.0, 134.0),
    cat: (1040.0, 0.42),
    tiles: (192.0, 166.0),
    figure: 50.0,
    label: 34.0,
    label_below: 62.0,
    drops: (380.0, 124.0),
    reward: 96.0,
    virtual_bets: (526.0, 138.0),
    to_look_at: (686.0, 136.0),
    all_well: (690.0, 120.0),
    footer: 872.0,
};

const TILE_GAP: f32 = 35.0;
const TILES_WIDTH: f32 = RIGHT - MARGIN - 2.0 * TILE_GAP;
// ! What a tile keeps beside its figure (the icon, the edges) and its label.
const FIGURE_EDGES: f32 = 104.0;
const LABEL_EDGES: f32 = 44.0;
// ! Of three figures side by side and their labels, the figures shrink first, down to this much of
// what the labels keep: a label is small already.
const FIGURES_LEAST: f32 = 0.8;
const SHRINK_STEP: f32 = 0.02;
const SHRINK_LEAST: f32 = 0.4;
// ! Three tiles side by side keep one line for their figures and one for their labels, each tile's
// text at most this far from the middle of its box.
const OFF_CENTRE: f32 = 0.25;

const REWARD_GAP: f32 = 14.0;
const PORTRAIT: f32 = 48.0;
const SMALLEST: f32 = 26.0;
const STRIP_GAP: f32 = 36.0;
const STRIP_GAP_MORE: f32 = 34.0;

// ! Lucide.
const COINS: &str = "<path d=\"M13.744 17.736a6 6 0 1 1-7.48-7.48\"/><path d=\"M15 6h1v4\"/><path d=\"m6.134 14.768.866-.5 2 3.464\"/><circle cx=\"16\" cy=\"8\" r=\"6\"/>";
const CLOCK: &str = "<circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"M12 6v6l4 2\"/>";
const TROPHY: &str = "<path d=\"M10 14.66V17a1 1 0 0 1-1 1 2 2 0 0 0-2 2v2\"/><path d=\"M14 14.66V17a1 1 0 0 0 1 1 2 2 0 0 1 2 2v2\"/><path d=\"M17.916 10H19.5A2.5 2.5 0 0 0 22 7.5V5a1 1 0 0 0-1-1h-3\"/><path d=\"M4 22h16\"/><path d=\"M6 9a6 6 0 0 0 12 0V3a1 1 0 0 0-1-1H7a1 1 0 0 0-1 1z\"/><path d=\"M6.084 10H4.5A2.5 2.5 0 0 1 2 7.5V5a1 1 0 0 1 1-1h3\"/>";
const GIFT: &str = "<path d=\"M12 7v14\"/><path d=\"M20 11v8a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2v-8\"/><path d=\"M7.5 7a1 1 0 0 1 0-5A4.8 8 0 0 1 12 7a4.8 8 0 0 1 4.5-5 1 1 0 0 1 0 5\"/><rect x=\"3\" y=\"7\" width=\"18\" height=\"4\" rx=\"1\"/>";
const CIRCLE_CHECK: &str = "<circle cx=\"12\" cy=\"12\" r=\"10\"/><path d=\"m16 9-5.5 5.5L8 12\"/>";

const CHART: &str = "<path d=\"M3 3v16a2 2 0 0 0 2 2h16\"/><path d=\"M18 17V9\"/><path d=\"M13 17V5\"/><path d=\"M8 17v-3\"/>";

pub(super) struct Drawing {
    pub look: &'static Look,
    pub told: Told,
    pub day: Day,
    // ! The lines « to look at » the picture has no room for.
    pub more: usize,
    pub images: Images,
    pub language: &'static str,
}

struct Tile<'a> {
    icon: &'static str,
    color: &'static str,
    value: &'a str,
    label: &'a str,
    empty: bool,
}

struct Card {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Card {
    fn middle(&self) -> f32 {
        self.y + self.height / 2.0
    }

    fn right(&self) -> f32 {
        self.x + self.width
    }
}

impl Drawing {
    pub fn png(&self, style: SummaryStyle) -> Option<Vec<u8>> {
        let tree = lettering::read(&self.svg(style)).ok()?;
        let size = tree.size().to_int_size();
        let mut map = Pixmap::new(size.width(), size.height())?;

        resvg::render(&tree, Transform::identity(), &mut map.as_mut());

        map.encode_png().ok()
    }

    fn svg(&self, style: SummaryStyle) -> String {
        let (height, body) = match style {
            SummaryStyle::App => (APP_HEIGHT, self.app()),
            SummaryStyle::Strip => {
                let grown = if self.day.virtual_bets.is_some() {
                    STRIP_VIRTUAL
                } else {
                    0.0
                };

                (STRIP_HEIGHT + grown, self.strip(grown))
            }
        };

        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{height}\" \
             viewBox=\"0 0 {WIDTH} {height}\"><rect width=\"{WIDTH}\" height=\"{height}\" \
             fill=\"{}\"/>{body}</svg>",
            self.look.theme.background
        )
    }

    fn lettering(&self, size: f32, bold: bool, color: &'static str) -> Lettering {
        Lettering {
            size,
            bold,
            color,
            japanese: self.language == "ja",
        }
    }

    fn app(&self) -> String {
        let theme = &self.look.theme;
        let day = &self.day;
        let rows = match (day.virtual_bets, day.attention.is_empty()) {
            (Some(_), _) => ROWS_VIRTUAL,
            (None, true) => ROWS_WELL,
            (None, false) => ROWS,
        };
        let band = rows.band;
        let mut body = format!(
            "<rect width=\"{WIDTH}\" height=\"{band}\" fill=\"{}\"/>",
            theme.band
        );
        let title = self.lettering(rows.title.0, true, theme.on_band);
        let date = self.lettering(rows.date.0, false, theme.on_band);
        let under = format!("{} · {}", self.told.date, self.told.accounts);

        title.fitted(&self.told.title, 850.0).write(
            &mut body,
            &self.told.title,
            MARGIN,
            rows.title.1,
            "start",
        );
        date.fitted(&under, 850.0)
            .write(&mut body, &under, MARGIN, rows.date.1, "start");

        // ! Its tail hangs below its seat: here the band ends there, and the tiles come next.
        let _ = write!(
            body,
            "<clipPath id=\"band\"><rect width=\"{WIDTH}\" height=\"{band}\"/></clipPath>\
             <g clip-path=\"url(#band)\">"
        );

        if day.quiet() {
            sleeping_cat(
                &mut body,
                920.0,
                band,
                0.95 * band / ROWS.band,
                theme.on_band,
                theme.band,
            );
            self.snore(&mut body, 1140.0, band - 118.0);
        } else {
            sitting_cat(&mut body, rows.cat.0, band, rows.cat.1, theme.on_band);
        }

        body.push_str("</g>");

        let row = |(y, height): (f32, f32)| Card {
            x: MARGIN,
            y,
            width: RIGHT - MARGIN,
            height,
        };

        self.tiles(&mut body, &rows);
        self.drops(&mut body, &row(rows.drops), rows.reward);

        if day.virtual_bets.is_some() {
            self.virtual_bets(&mut body, &row(rows.virtual_bets));
        }

        if !day.attention.is_empty() {
            self.to_look_at(&mut body, &row(rows.to_look_at));
        } else {
            let card = row(rows.all_well);

            boxed(&mut body, &card, theme.card, theme.border, 2.0, "");
            icon(
                &mut body,
                CIRCLE_CHECK,
                card.x + 28.0,
                card.middle() - 25.0,
                50.0,
                theme.success,
            );
            self.centred(
                &mut body,
                &self.told.all_well,
                self.lettering(40.0, false, theme.text),
                card.x + 104.0,
                card.middle(),
                card.width - 132.0,
            );
        }

        self.footer(&mut body, MARGIN, rows.footer);

        body
    }

    fn strip(&self, grown: f32) -> String {
        const TEXT: f32 = 345.0;

        let height = STRIP_HEIGHT + grown;
        let seat = 420.0 + grown;
        let theme = &self.look.theme;
        let day = &self.day;
        let mut body = format!(
            "<rect width=\"300\" height=\"{height}\" fill=\"{}\"/>\
             <path d=\"M0 {}H300\" stroke=\"{}\" stroke-width=\"10\"/>",
            theme.band,
            seat + 5.0,
            theme.on_band
        );
        let title = self.lettering(46.0, true, theme.text);
        let date = self.lettering(32.0, false, theme.muted);
        let under = format!("{} · {}", self.told.date, self.told.accounts);

        if day.quiet() {
            sleeping_cat(&mut body, 22.0, seat, 0.95, theme.on_band, theme.band);
            self.snore(&mut body, 205.0, seat - 130.0);
        } else {
            sitting_cat(&mut body, 140.0, seat, 0.95, theme.on_band);
        }

        title.fitted(&self.told.title, RIGHT - TEXT).write(
            &mut body,
            &self.told.title,
            TEXT,
            76.0,
            "start",
        );
        date.fitted(&under, RIGHT - TEXT)
            .write(&mut body, &under, TEXT, 126.0, "start");

        self.strip_figures(&mut body, TEXT);

        let card = Card {
            x: TEXT,
            y: 318.0,
            width: RIGHT - TEXT,
            height: 70.0,
        };

        match day.attention.first() {
            Some(item) => {
                boxed(&mut body, &card, theme.warning_card, "none", 0.0, "");

                let more = self.more + day.attention.len() - 1;

                self.attention_line(&mut body, item, 0, card.x + 22.0, card.middle(), 34.0, more);
            }
            None => self.centred(
                &mut body,
                &self.told.all_well,
                self.lettering(34.0, false, theme.text),
                TEXT,
                card.middle(),
                card.width,
            ),
        }

        if day.virtual_bets.is_some() {
            self.virtual_bets(
                &mut body,
                &Card {
                    x: TEXT,
                    y: 404.0,
                    width: RIGHT - TEXT,
                    height: grown - 16.0,
                },
            );
        }

        self.footer(&mut body, TEXT, 445.0 + grown);

        body
    }

    // ! Three columns as wide as their texts.
    fn strip_figures(&self, body: &mut String, start: f32) {
        let theme = &self.look.theme;
        let columns = [
            (&self.told.points, &self.told.points_label, theme.points),
            (&self.told.watched, &self.told.watched_label, theme.success),
            (&self.told.drops, &self.told.drops_label, theme.drops),
        ];
        let value = self.lettering(66.0, true, theme.text);
        let label = self.lettering(32.0, false, theme.muted);
        let measured = columns
            .map(|(figure, name, _)| (value.measure(figure).width, label.measure(name).width));
        let room = RIGHT - start - 2.0 * STRIP_GAP;
        let (figures, labels, widths) = fitted_together(measured, (0.0, 0.0), room);
        let gap = STRIP_GAP + ((room - widths.iter().sum::<f32>()) / 2.0).min(STRIP_GAP_MORE);
        let mut x = start;

        for ((figure, name, color), width) in columns.into_iter().zip(widths) {
            Lettering {
                color,
                ..value.sized(value.size * figures)
            }
            .write(body, figure, x, 232.0, "start");
            label
                .sized(label.size * labels)
                .write(body, name, x, 282.0, "start");
            x += width + gap;
        }
    }

    // ! Dashed, its figures in the text's own colour: nothing here was earned nor lost.
    fn virtual_bets(&self, body: &mut String, card: &Card) {
        const ICON: f32 = 52.0;
        const EDGE: f32 = 28.0;
        const GAP: f32 = 36.0;

        let theme = &self.look.theme;
        let middle = card.middle();
        let scale = (card.height / ROWS_VIRTUAL.virtual_bets.1).max(0.8);
        let title = self.lettering(40.0 * scale, true, theme.text);
        let value = self.lettering(48.0 * scale, true, theme.text);
        let label = self.lettering(32.0 * scale, false, theme.muted);
        let (above, below) = (middle - 8.0 * scale, middle + 38.0 * scale);
        let start = card.x + EDGE + ICON + 24.0;
        let columns = [
            (&self.told.virtual_bets, &self.told.bets_label),
            (&self.told.summary_virtual_net, &self.told.virtual_net_label),
        ];
        // ! The figures' side never takes more than this much of the card.
        let room = (card.right() - EDGE - start) * 0.6;
        let widths = columns
            .map(|(figure, name)| value.measure(figure).width.max(label.measure(name).width));
        let share = ((room - GAP) / widths.iter().sum::<f32>()).min(1.0);
        let mut right = card.right() - EDGE;

        boxed(
            body,
            card,
            "none",
            theme.muted,
            3.0,
            " stroke-dasharray=\"12 10\"",
        );
        icon(
            body,
            CHART,
            card.x + EDGE,
            middle - ICON / 2.0,
            ICON,
            theme.muted,
        );

        for ((figure, name), width) in columns.into_iter().zip(widths) {
            let width = width * share;

            value
                .fitted(figure, width)
                .write(body, figure, right, above, "end");
            label
                .fitted(name, width)
                .write(body, name, right, below, "end");
            right -= width + GAP;
        }

        title.fitted(&self.told.virtual_title, right - start).write(
            body,
            &self.told.virtual_title,
            start,
            above,
            "start",
        );
        label.fitted(&self.told.virtual_note, right - start).write(
            body,
            &self.told.virtual_note,
            start,
            below,
            "start",
        );
    }

    fn tiles(&self, body: &mut String, rows: &Rows) {
        let theme = &self.look.theme;
        let no_bet = self.day.bets.settled == 0;
        let tiles = [
            Tile {
                icon: COINS,
                color: theme.points,
                value: &self.told.points,
                label: &self.told.points_label,
                empty: false,
            },
            Tile {
                icon: CLOCK,
                color: theme.success,
                value: &self.told.watched,
                label: &self.told.watched_label,
                empty: false,
            },
            Tile {
                icon: TROPHY,
                color: theme.warning,
                value: &self.told.bets,
                label: &self.told.bets_label,
                empty: no_bet,
            },
        ];
        // ! One size for the three figures, one for the three labels, the tiles as wide as they need.
        let value = self.lettering(rows.figure, true, theme.text);
        let label = self.lettering(rows.label, false, theme.muted);
        let measured = tiles.each_ref().map(|tile| {
            (
                value.measure(tile.value).width,
                label.measure(tile.label).width,
            )
        });
        let (figures, labels, needs) =
            fitted_together(measured, (FIGURE_EDGES, LABEL_EDGES), TILES_WIDTH);
        let widths = evened(needs, TILES_WIDTH);
        let value = value.sized(value.size * figures);
        let label = label.sized(label.size * labels);
        let (top, height) = rows.tiles;
        let middle = top + height / 2.0;
        let centred = tiles.each_ref().map(|tile| {
            let top = value.measure(tile.value).top;
            let bottom = rows.label_below + label.measure(tile.label).bottom;

            middle - (top + bottom) / 2.0
        });
        let highest = centred.iter().copied().fold(f32::INFINITY, f32::min);
        let lowest = centred.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let shared = (highest + lowest) / 2.0;

        let mut x = MARGIN;

        for ((tile, centred), width) in tiles.iter().zip(centred).zip(widths) {
            let card = Card {
                x,
                y: top,
                width,
                height,
            };
            x += width + TILE_GAP;

            let line = shared.clamp(centred - OFF_CENTRE, centred + OFF_CENTRE);
            let (fill, dashes, color, text) = if tile.empty {
                (
                    "none",
                    " stroke-dasharray=\"10 10\"",
                    theme.muted,
                    theme.muted,
                )
            } else {
                (theme.card, "", tile.color, theme.text)
            };

            boxed(body, &card, fill, theme.border, 2.0, dashes);
            icon(
                body,
                tile.icon,
                card.x + 28.0,
                line - value.size * CAPITAL / 2.0 - 22.0,
                44.0,
                color,
            );
            Lettering {
                color: text,
                ..value
            }
            .write(body, tile.value, card.x + 88.0, line, "start");
            label.write(
                body,
                tile.label,
                card.x + 28.0,
                line + rows.label_below,
                "start",
            );
        }
    }

    fn drops(&self, body: &mut String, card: &Card, reward: f32) {
        let theme = &self.look.theme;
        let none = self.day.drops == 0;
        let middle = card.middle();

        boxed(body, card, theme.card, theme.border, 2.0, "");
        icon(
            body,
            GIFT,
            card.x + 28.0,
            middle - 26.0,
            52.0,
            if none { theme.muted } else { theme.drops },
        );

        if none {
            self.centred(
                body,
                &self.told.no_drops,
                self.lettering(42.0, false, theme.muted),
                card.x + 104.0,
                middle,
                card.width - 132.0,
            );

            return;
        }

        let hidden = self.day.drops as usize - self.images.rewards.len();
        let tiles = self.images.rewards.len() + usize::from(hidden > 0);
        let row = tiles as f32 * (reward + REWARD_GAP) - REWARD_GAP;
        let left = card.right() - 28.0 - row;
        let top = middle - reward / 2.0;

        for index in 0..tiles {
            let tile = Card {
                x: left + index as f32 * (reward + REWARD_GAP),
                y: top,
                width: reward,
                height: reward,
            };

            boxed(body, &tile, theme.background, theme.border, 2.0, "");

            match self.images.rewards.get(index) {
                Some(Some(address)) => image(
                    body,
                    address,
                    tile.x + 10.0,
                    tile.y + 10.0,
                    reward - 20.0,
                    "",
                ),
                Some(None) => icon(
                    body,
                    GIFT,
                    tile.x + (reward - 48.0) / 2.0,
                    tile.y + (reward - 48.0) / 2.0,
                    48.0,
                    theme.muted,
                ),
                None => {
                    let text = format!("+{hidden}");
                    let count = self
                        .lettering(40.0, true, theme.text)
                        .fitted(&text, reward - 24.0);

                    count.write(
                        body,
                        &text,
                        tile.x + reward / 2.0,
                        middle + count.size * CAPITAL / 2.0,
                        "middle",
                    );
                }
            }
        }

        let count = self
            .lettering(62.0, true, theme.text)
            .fitted(&self.told.drops, 160.0);
        let start = card.x + 100.0;
        let after = start + count.measure(&self.told.drops).width + 16.0;
        let line = middle + count.size * CAPITAL / 2.0;

        count.write(body, &self.told.drops, start, line, "start");
        self.lettering(40.0, false, theme.text)
            .fitted(&self.told.drops_label, left - 24.0 - after)
            .write(body, &self.told.drops_label, after, line, "start");
    }

    fn to_look_at(&self, body: &mut String, card: &Card) {
        let theme = &self.look.theme;
        let lines = self.day.attention.len() as f32;
        let step = PORTRAIT + 14.0;

        boxed(body, card, theme.warning_card, theme.warning, 3.0, "");
        self.lettering(80.0, true, theme.warning).write(
            body,
            "!",
            card.x + 52.0,
            card.middle() + 80.0 * CAPITAL / 2.0,
            "middle",
        );

        for (index, item) in self.day.attention.iter().enumerate() {
            let last = index + 1 == self.day.attention.len();

            self.attention_line(
                body,
                item,
                index,
                card.x + 92.0,
                card.middle() + (index as f32 - (lines - 1.0) / 2.0) * step,
                40.0,
                if last { self.more } else { 0 },
            );
        }
    }

    // ! The picture of the account or the channel, then what it waits for; `more` counts the lines
    // left out, at the end of the last one.
    #[allow(clippy::too_many_arguments)]
    fn attention_line(
        &self,
        body: &mut String,
        item: &Attention,
        index: usize,
        x: f32,
        middle: f32,
        size: f32,
        more: usize,
    ) {
        let warning = self.look.theme.warning;
        let lettering = self.lettering(size, true, warning);
        let name = legible(&item.of.name).unwrap_or_else(|| item.of.login.clone());
        let mut right = RIGHT - 28.0;

        if more > 0 {
            let text = format!("+{more}");

            lettering.write(body, &text, right, middle + size * CAPITAL / 2.0, "end");
            right -= lettering.measure(&text).width + 24.0;
        }

        self.portrait(
            body,
            self.images.attention.get(index).and_then(Image::as_deref),
            &name,
            item.of.channel,
            x,
            middle - PORTRAIT / 2.0,
        );

        let start = x + PORTRAIT + 18.0;
        let (fitted, text) = lettering.named(&name, right - start, SMALLEST, |name| {
            self.look.attention(self.language, item.text, name)
        });

        fitted.write(
            body,
            &text,
            start,
            middle + fitted.size * CAPITAL / 2.0,
            "start",
        );
    }

    fn portrait(
        &self,
        body: &mut String,
        address: Option<&str>,
        name: &str,
        channel: bool,
        x: f32,
        y: f32,
    ) {
        let corners = if channel { 8.0 } else { PORTRAIT / 2.0 };

        match address {
            Some(address) => {
                let clip = format!("clip-{x:.0}-{y:.0}");
                let _ = write!(
                    body,
                    "<clipPath id=\"{clip}\"><rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{PORTRAIT}\" \
                     height=\"{PORTRAIT}\" rx=\"{corners}\"/></clipPath>"
                );

                image(
                    body,
                    address,
                    x,
                    y,
                    PORTRAIT,
                    &format!(" preserveAspectRatio=\"xMidYMid slice\" clip-path=\"url(#{clip})\""),
                );
            }
            None => {
                let _ = write!(
                    body,
                    "<rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{PORTRAIT}\" height=\"{PORTRAIT}\" \
                     rx=\"{corners}\" fill=\"{}\"/>",
                    background(name)
                );
                let letters = self.lettering(PORTRAIT * 0.42, true, "#ffffff");

                letters.write(
                    body,
                    &initials(name),
                    x + PORTRAIT / 2.0,
                    y + PORTRAIT / 2.0 + letters.size * CAPITAL / 2.0,
                    "middle",
                );
            }
        }
    }

    // ! Its own ink in the middle, whatever its letters: a line alone in its card.
    fn centred(
        &self,
        body: &mut String,
        text: &str,
        lettering: Lettering,
        x: f32,
        middle: f32,
        width: f32,
    ) {
        let lettering = lettering.fitted(text, width);
        let extent = lettering.measure(text);

        lettering.write(
            body,
            text,
            x,
            middle - (extent.top + extent.bottom) / 2.0,
            "start",
        );
    }

    fn footer(&self, body: &mut String, x: f32, line: f32) {
        const MARK: f32 = 48.0;

        let lettering = self.lettering(34.0, true, self.look.theme.muted);
        let site = lettering.measure(self.look.site).width;
        let maker = self.look.powered_by(self.language);
        let start = x + MARK + 16.0;
        let logo = format!(
            "data:image/svg+xml;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(self.look.maker_logo)
        );

        image(
            body,
            &logo,
            x,
            line - lettering.size * CAPITAL / 2.0 - MARK / 2.0,
            MARK,
            "",
        );
        lettering
            .fitted(&maker, RIGHT - site - 24.0 - start)
            .write(body, &maker, start, line, "start");
        lettering.write(body, self.look.site, RIGHT, line, "end");
    }

    fn snore(&self, body: &mut String, x: f32, y: f32) {
        let color = self.look.theme.on_band;

        self.lettering(44.0, true, color)
            .write(body, "z", x, y, "start");
        self.lettering(34.0, true, color)
            .write(body, "z", x + 34.0, y - 34.0, "start");
    }
}

// ! How much of its size each figure, then each label, keeps for the three columns to fit side by side,
// and the width of each column then.
fn fitted_together(
    measured: [(f32, f32); 3],
    (figure_edges, label_edges): (f32, f32),
    room: f32,
) -> (f32, f32, [f32; 3]) {
    let mut figures = 1.0;
    let mut labels = 1.0;

    loop {
        let widths = measured.map(|(figure, label)| {
            (figure * figures + figure_edges).max(label * labels + label_edges)
        });

        if widths.iter().sum::<f32>() <= room || labels <= SHRINK_LEAST {
            return (figures, labels, widths);
        }

        if figures > labels * FIGURES_LEAST {
            figures -= SHRINK_STEP;
        } else {
            labels -= SHRINK_STEP;
            // ! Smaller labels can leave the figures more room than they had.
            figures = labels;
        }
    }
}

// ! The room shared equally, but for the ones that need more than their share.
fn evened(needs: [f32; 3], room: f32) -> [f32; 3] {
    let mut sorted = needs;

    sorted.sort_by(|one, other| other.total_cmp(one));

    let mut left = room;
    let mut share = 0.0;

    for (index, need) in sorted.into_iter().enumerate() {
        share = left / (3 - index) as f32;

        if need <= share {
            break;
        }

        left -= need;
    }

    needs.map(|need| need.max(share))
}

fn boxed(body: &mut String, card: &Card, fill: &str, border: &str, border_width: f32, extra: &str) {
    let _ = write!(
        body,
        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"8\" fill=\"{fill}\" \
         stroke=\"{border}\" stroke-width=\"{border_width}\"{extra}/>",
        card.x, card.y, card.width, card.height
    );
}

fn icon(body: &mut String, paths: &str, x: f32, y: f32, size: f32, color: &str) {
    let _ = write!(
        body,
        "<g transform=\"translate({x:.2} {y:.2}) scale({:.4})\" fill=\"none\" stroke=\"{color}\" \
         stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{paths}</g>",
        size / 24.0
    );
}

fn image(body: &mut String, address: &str, x: f32, y: f32, side: f32, extra: &str) {
    let _ = write!(
        body,
        "<image x=\"{x:.2}\" y=\"{y:.2}\" width=\"{side}\" height=\"{side}\" \
         href=\"{address}\"{extra}/>"
    );
}

fn sitting_cat(body: &mut String, x: f32, seat: f32, scale: f32, color: &str) {
    let _ = write!(
        body,
        "<g fill=\"{color}\" stroke=\"{color}\" stroke-linecap=\"round\" stroke-linejoin=\"round\" \
         transform=\"translate({x} {seat}) scale({scale}) translate(-210 -366)\">\
         <path d=\"M170 344c-36 0-52 22-52 54v44\" fill=\"none\" stroke-width=\"28\"/>\
         <path d=\"M138 366C122 294 156 226 232 198l60 2c14 46 16 124 8 166z\" stroke-width=\"0\"/>\
         <path d=\"M200 78l4 66c-8 20-4 64 58 68 62-4 66-48 58-68l4-66-42 28q-20-6-40 0z\" \
         stroke-width=\"10\"/></g>"
    );
}

fn sleeping_cat(body: &mut String, x: f32, seat: f32, scale: f32, color: &str, line: &str) {
    let _ = write!(
        body,
        "<g transform=\"translate({x} {seat}) scale({scale})\">\
         <path d=\"M15 0C-7-10-2-43 22-64c31-30 92-37 134-17 23 11 37 27 44 50L194 0Z\" fill=\"{color}\"/>\
         <path d=\"M154-37l28-55 16 35q9-3 16-1l27-20 1 33c19 7 26 15 25 28-1 11-13 17-30 17h-60c-25-2-33-20-23-37z\" fill=\"{color}\"/>\
         <path d=\"M35-6c-24 5-41 14-33 37 5 14 20 17 32 9\" fill=\"none\" stroke=\"{color}\" stroke-linecap=\"round\" stroke-width=\"18\"/>\
         <path d=\"M218-26q8 7 16 0 M28-20q14 8 29 6\" fill=\"none\" stroke=\"{line}\" stroke-linecap=\"round\" stroke-width=\"3.1\"/></g>"
    );
}
