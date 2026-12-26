// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/KEY_EFFECT/Foudre.html
// Source SHA-256: 56f26edb87b0a5fd7c18fef2723a97b0a9bb382b2c4647e84770e25a82d21b15
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 45bb6c6e258f6df390c310345f2640ff1c102f77f1fecb23b11c17446b7bbe31  interaction/lightning.rs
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
    key: "56f26edb87b0a5fd7c18fef2723a97b0a9bb382b2c4647e84770e25a82d21b15",
    title: "Foudre",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/lightning.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    lightning: Lightning,
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        self.lightning.tap(h, x, y);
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
        self.lightning.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
