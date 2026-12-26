// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Scanner.html
// Source SHA-256: 109a1ce28111c51bd94aeb9c3ef38d2bf93ee820e2e2ced02dc5db7ea28f406e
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
    key: "109a1ce28111c51bd94aeb9c3ef38d2bf93ee820e2e2ced02dc5db7ea28f406e",
    title: "Scanner",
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
        self.draw(c, h);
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
        self.phase += h.num("speed") / 1500.0;
        let t = self.phase;

        c.fill_rect(0., 0., 320., 200., h.text("background"));
        let vertical = h.flag("vertical");
        let pos = (0.5 - 0.5 * (t * PI * 2.).cos()) * if vertical { 200. } else { 320. };
        let stops = [
            (0., "transparent"),
            (0.5, h.text("color")),
            (1., "transparent"),
        ];
        let size = n("size");
        let g = if vertical {
            linear(0., pos - size, 0., pos + size, &stops)
        } else {
            linear(pos - size, 0., pos + size, 0., &stops)
        };
        c.fill_rect(0., 0., 320., 200., &g);
    }
}
impl Snapshot for Kernel {}
