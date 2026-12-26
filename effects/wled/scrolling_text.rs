// Rust port of https://github.com/wled/WLED at cfd79d91833149bd5f35764eff814a64296c2ccd.
// Copyright (c) 2016-present Christian Schwinne and individual WLED contributors.
// EUPL-1.2-or-later; see LICENSE.upstream.
// wled00/FX.cpp: mode_2Dscrollingtext, WLED contributors.
// Empty-message preset: "#TIME0", horizontal, 24-hour time, Rainbow palette, no trail.
// Public-domain Tom Thumb by Robey Pointer, wled00/src/font/font_tom_thumb_6px.h.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "wled:scrolling_text",
    name: "Scrolling Text",
    source: "WLED",
    sha256: Some("dbec6f7c100bc8ecefd50ea1d75e455e9b1e78c970d208c4d0dfd281901e19db"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("speed", "Speed", "number", 0, 255, 128),
        Parameter::new("offset", "Y Offset", "number", 0, 255, 128),
        Parameter::new("reverse", "Reverse", "boolean", 0, 1, 0),
        Parameter::new("text", "Message", "text", 0, 0, 0),
    ],
    create: || Box::<Scroll>::default(),
};
use crate::compiled::text::{ascii, dot};
use crate::compiled::upstream_wled::rainbow;
use chrono::{Datelike, Local, Timelike};

struct Scroll {
    template: String,
    message: Vec<u8>,
    hour: Option<u8>,
    clock: Option<[u8; 3]>,
    last: u64,
    offset: i32,
    color: u8,
    interval: u64,
    y: i32,
    offset_y: i32,
    reverse: bool,
    vertical_period: u64,
}
impl Default for Scroll {
    fn default() -> Self {
        Self {
            template: String::new(),
            message: Vec::new(),
            hour: None,
            clock: None,
            last: 0,
            offset: 0,
            color: 0,
            interval: 150,
            y: 0,
            offset_y: 128,
            reverse: false,
            vertical_period: 2993,
        }
    }
}
impl Scroll {
    fn expand(&mut self, clock: [u8; 2]) {
        let local = Local::now();
        let h = self.hour.unwrap_or_else(|| local.hour() as u8) % 24;
        let [s, m] = clock.map(|v| v % 60);
        if self.clock == Some([h, m, s]) {
            return;
        }
        self.clock = Some([h, m, s]);
        let mut rest = if self.template.is_empty() {
            "#TIME0"
        } else {
            self.template.as_str()
        };
        self.message.clear();
        // WLED segment names accept case-insensitive date and time placeholders.
        while !rest.is_empty() && self.message.len() < 64 {
            let code = [
                "#DATE", "#DDMM", "#MMDD", "#TIME", "#HHMM", "#YYYY", "#MONL", "#DDDD", "#MON",
                "#DAY", "#YY", "#HH", "#MM", "#SS", "#MO", "#DD",
            ]
            .into_iter()
            .find(|code| {
                rest.get(..code.len())
                    .is_some_and(|p| p.eq_ignore_ascii_case(code))
            });
            let Some(code) = code else {
                let ch = rest.chars().next().unwrap();
                self.message.push(ascii(ch));
                rest = &rest[ch.len_utf8()..];
                continue;
            };
            rest = &rest[code.len()..];
            let zero = rest.starts_with('0');
            if zero {
                rest = &rest[1..];
            }
            let width = if zero { 2 } else { 1 };
            let (day, month, year) = (local.day(), local.month(), local.year());
            let token = match code {
                "#TIME" if !zero => format!("{h:2}:{m:02}:{s:02}"),
                "#TIME" => format!("{h:02}:{m:02}:{s:02}"),
                "#HHMM" => format!("{h:0width$}:{m:02}"),
                "#HH" => format!("{h:0width$}"),
                "#MM" => format!("{m:0width$}"),
                "#SS" => format!("{s:0width$}"),
                "#DATE" => format!("{day:0width$}.{month:0width$}.{year}"),
                "#DDMM" => format!("{day:0width$}.{month:0width$}"),
                "#MMDD" => format!("{month:0width$}/{day:0width$}"),
                "#YYYY" => format!("{year:04}"),
                "#YY" => format!("{:02}", year % 100),
                "#DD" => format!("{day:0width$}"),
                "#MO" => format!("{month:0width$}"),
                "#MONL" => local.format("%B").to_string(),
                "#MON" => local.format("%b").to_string(),
                "#DDDD" => local.format("%A").to_string(),
                "#DAY" => local.format("%a").to_string(),
                _ => unreachable!(),
            };
            if self.message.len() + token.len() <= 64 {
                self.message.extend(token.chars().map(ascii));
            }
        }
    }
}
impl Effect for Scroll {
    fn configure_pattern(&mut self, p: &[f64], _: Option<u32>) {
        self.interval = 250 - p[0] as u64 * 200 / 255;
        self.vertical_period = 5000 - p[0] as u64 * 4000 / 255;
        self.offset_y = p[1] as i32;
        self.reverse = p[2] != 0.;
    }
    fn set_text(&mut self, text: &str) {
        self.template = text.chars().take(64).collect();
        self.clock = None;
        self.offset = 0;
    }
    fn set_calendar(&mut self, hour: u8, _: u8) {
        self.hour = Some(hour);
    }
    fn update(&mut self, ctx: &Context) {
        self.expand(ctx.clock);
        let width = (self.message.len() as i32 * 4 - 1).max(0);
        let now = ctx.now_ms as u64;
        self.y = self.offset_y * 6 / 255 - 3;
        if width <= 22 && (self.offset_y == 0 || self.offset_y == 255) {
            let pos = (12 * (now % self.vertical_period + 1) / self.vertical_period) as i32 - 6;
            self.y = if self.offset_y == 255 { pos } else { -pos };
        }
        if now.saturating_sub(self.last) >= self.interval {
            self.offset = if width <= 22 {
                (22 + width) / 2
            } else {
                (self.offset + if self.reverse { -1 } else { 1 }).rem_euclid(22 + width)
            };
            self.color = self.color.wrapping_add(1);
            self.last = now;
        }
    }
    fn render(&self, p: Point) -> Color {
        if dot(
            &self.message,
            p.col as i32 - 22 + self.offset,
            p.row as i32 - self.y,
        ) {
            rainbow(self.color)
        } else {
            [0; 3]
        }
    }
}

#[test]
fn time_enters_from_the_right_with_an_unlit_spacer() {
    use crate::compiled::grid_points;
    let mut fx = Scroll::default();
    fx.set_calendar(12, 1);
    let ctx = Context {
        now_ms: 0.,
        clock: [56, 34],
        audio: &serde_json::Value::Null,
    };
    fx.update(&ctx);
    assert_eq!(fx.message, b"12:34:56");
    assert!(grid_points().iter().all(|&p| fx.render(p) == [0; 3]));
    for step in 1..=4 {
        fx.update(&Context {
            now_ms: 150. * step as f64,
            ..ctx
        });
    }
    assert_eq!(fx.render(grid_points()[18]), [0; 3]);
    assert_ne!(fx.render(grid_points()[19]), [0; 3]);
    assert_eq!(fx.render(grid_points()[21]), [0; 3]);
}

#[test]
fn custom_message_centers_when_short_and_supports_clock_tokens() {
    use crate::compiled::grid_points;
    let ctx = Context {
        now_ms: 150.,
        clock: [5, 9],
        audio: &serde_json::Value::Null,
    };
    let mut fx = Scroll::default();
    fx.set_text("A");
    fx.update(&ctx);
    assert_ne!(fx.render(grid_points()[11]), [0; 3]);
    assert_eq!(fx.render(grid_points()[10]), [0; 3]);
    fx.set_calendar(7, 2);
    fx.set_text("RGB #HHMM0 #SS");
    fx.update(&ctx);
    assert_eq!(fx.message, b"RGB 07:09 5");
    fx.set_text("");
    fx.update(&ctx);
    assert_eq!(fx.message, b"07:09:05");
}

#[test]
fn reverse_scroll_starts_with_the_last_glyph_at_left() {
    use crate::compiled::grid_points;
    let mut fx = Scroll::default();
    fx.configure_pattern(&[128., 128., 1.], None);
    fx.set_text("HELLO T");
    fx.update(&Context {
        now_ms: 150.,
        clock: [0; 2],
        audio: &serde_json::Value::Null,
    });
    assert_ne!(fx.render(grid_points()[0]), [0; 3]);
    assert_eq!(fx.render(grid_points()[1]), [0; 3]);
}
