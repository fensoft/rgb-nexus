// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/KEY_EFFECT/CarteDeChaleur.html
// Source SHA-256: 1e91842b476fd3a8cc530ec76308a9cfadf8e599b41697de0ab8544c2a17fa14
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 6a3980b2c2b3251564fadde1f11e13a2a16af6006eaa185b3a40b4136f1aef3a  interaction/heatmap.rs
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
    key: "1e91842b476fd3a8cc530ec76308a9cfadf8e599b41697de0ab8544c2a17fa14",
    title: "Carte de chaleur",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/heatmap.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    heatmap: Heatmap,
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        self.heatmap.tap(h, x, y);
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
        self.heatmap.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
