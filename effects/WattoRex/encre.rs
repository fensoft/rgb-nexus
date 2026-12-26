// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/KEY_EFFECT/Encre.html
// Source SHA-256: 5b7499cfdf2fd8e62e5cc163db76e57354cfe553247761b6c30e7162eb1ad839
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 087a502c8f746de675e72e40243f632bc7443725941adf0308529db529f0eac7  interaction/ink.rs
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
    key: "5b7499cfdf2fd8e62e5cc163db76e57354cfe553247761b6c30e7162eb1ad839",
    title: "Encre",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/ink.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    ink: Ink,
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        self.ink.tap(h, x, y);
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
        self.ink.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
