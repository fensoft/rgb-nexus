// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/KEY_EFFECT/Etincelles.html
// Source SHA-256: ec49ba1c6d2058dddb31104c9c919e12272bb6dda25ab572edb09be3db573b87
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: aaf31559e22807e392974cadf02c0faaa2356e8924fdc7f8d7360bb7df6e621f  interaction/sparks.rs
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
    key: "ec49ba1c6d2058dddb31104c9c919e12272bb6dda25ab572edb09be3db573b87",
    title: "Etincelles",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/sparks.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    sparks: Sparks,
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        self.sparks.tap(h, x, y);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        let dt = dt.min(0.05);
        let bg = if PACK {
            hex(h.text("colorBg"))
        } else {
            [(h.num("bgBrightness") * 2.55).round(); 3]
        };
        background(c, bg);
        self.sparks.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
