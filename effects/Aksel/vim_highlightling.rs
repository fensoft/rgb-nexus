// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Aksel
// Git repository: https://github.com/Norskeaksel/SignalRGBKeyboardEffects
// Git commit: ba48e1f3beca927e493db4f69e6d36131fd81a58
// Source: https://github.com/Norskeaksel/SignalRGBKeyboardEffects/blob/ba48e1f3beca927e493db4f69e6d36131fd81a58/VimHighlighting.html
// Source SHA-256: 9f74a80b18371c32d9fe1178070ad865b760edeedebe2e82885299abaa407720
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    non_snake_case
)]
use super::*;
pub(super) const INFO: Info = Info {
    key: "9f74a80b18371c32d9fe1178070ad865b760edeedebe2e82885299abaa407720",
    title: "Vim Highlightling",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

#[derive(Default)]
struct Kernel {
    phase: f64,
    last: f64,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        c.fill_rect(0.0, 0.0, 140.0, 50.0, "yellow");
        c.fill_rect(10.0, 0.0, 90.0, 10.0, "blue");
        c.fill_rect(100.0, 0.0, 10.0, 10.0, "green");
        c.fill_rect(20.0, 10.0, 20.0, 10.0, "green");
        c.fill_rect(50.0, 10.0, 10.0, 10.0, "green");
        c.fill_rect(110.0, 10.0, 20.0, 10.0, "green");
        c.fill_rect(40.0, 20.0, 90.0, 10.0, "green");
        c.fill_rect(60.0, 30.0, 20.0, 10.0, "green");
        c.fill_rect(110.0, 30.0, 10.0, 10.0, "green");
        c.fill_rect(40.0, 10.0, 10.0, 10.0, "red");
        c.fill_rect(60.0, 10.0, 50.0, 10.0, "red");
        c.fill_rect(10.0, 20.0, 30.0, 10.0, "red");
        c.fill_rect(30.0, 30.0, 20.0, 10.0, "red");
        c.fill_rect(90.0, 30.0, 20.0, 10.0, "red");
        c.fill_rect(0.0, 0.0, 10.0, 10.0, "purple");
        c.fill_rect(10.0, 10.0, 10.0, 10.0, "purple");
        c.fill_rect(10.0, 30.0, 20.0, 10.0, "purple");
        c.fill_rect(50.0, 30.0, 10.0, 10.0, "purple");
        c.fill_rect(80.0, 30.0, 10.0, 10.0, "purple");
        c.fill_rect(30.0, 40.0, 50.0, 10.0, "purple");
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let n = |key: &str| h.num(key);
        let dt = if self.last == 0. {
            0.
        } else {
            ((h.time - self.last) / 1000.).min(0.1)
        };
        let elapsed = (h.time - self.last) / 1000.;
        self.last = h.time;

        let t = self.phase;
    }
}
impl Snapshot for Kernel {}
