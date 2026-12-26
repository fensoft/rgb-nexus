// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1
// Source: https://github.com/MrMoraleDev/Lightloom/blob/dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1/effects/marquee-text.html
// Source SHA-256: 9fe99546f16c04c05f5a4cd1b3aeed1910d7dbb48bfe47479bbda3f818736420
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
    key: "9fe99546f16c04c05f5a4cd1b3aeed1910d7dbb48bfe47479bbda3f818736420",
    title: "Marquee Text",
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
    hue: f64,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {}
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

        let text = match h.text("message") {
            "" => "Lightloom",
            v => v,
        };
        c.fill_rect(0., 0., 320., 200., h.text("background"));
        self.phase =
            (self.phase + dt * n("speed") * 4.) % (text.encode_utf16().count() as f64 * 7. + 320.);
        let mut x = 320. - self.phase;
        let font = "bold 150px sans-serif";
        if h.flag("rainbow") {
            self.hue = (self.hue + dt * 90.) % 360.;
            for (i, ch) in text.chars().enumerate() {
                c.text(
                    &ch.to_string(),
                    x,
                    100.,
                    &hsl((self.hue + i as f64 * 40.) % 360., 100., 55.),
                    font,
                    "",
                );
                x += 7.;
            }
        } else {
            c.text(text, x, 100., h.text("textColor"), font, "");
        }
    }
}
impl Snapshot for Kernel {}
