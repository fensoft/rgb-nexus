// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/KEY_EFFECT/Sonar.html
// Source SHA-256: 53578defbcb5fa5f9d8f4a014d9ef887ab98d0b4e038bd639c67441df2c0c9cc
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: b0dcfdaf6a134fb3ad0476d7247aba7fe3ce0d229deb1356af049558130b834b  interaction/sonar.rs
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
    key: "53578defbcb5fa5f9d8f4a014d9ef887ab98d0b4e038bd639c67441df2c0c9cc",
    title: "Sonar",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/sonar.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    sonar: Sonar,
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        self.sonar.tap(h, x, y);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        let bg = if PACK {
            hex(h.text("colorBg"))
        } else {
            [(h.num("bgBrightness") * 2.55).round(); 3]
        };
        background(c, bg);
        self.sonar.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
