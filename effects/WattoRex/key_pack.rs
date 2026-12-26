// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/KeyPack.html
// Source SHA-256: 40339ab7c0a8220ab01b0cf9a21cdf7db69f02afd09700de406c3e27ebeb1bb3
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: c7ce0e4d38824a026324c18cd661ed8bab7bc7adf80a22509c13bce78f868612  interaction/shockwave.rs
// Kernel SHA-256: 45bb6c6e258f6df390c310345f2640ff1c102f77f1fecb23b11c17446b7bbe31  interaction/lightning.rs
// Kernel SHA-256: 087a502c8f746de675e72e40243f632bc7443725941adf0308529db529f0eac7  interaction/ink.rs
// Kernel SHA-256: aaf31559e22807e392974cadf02c0faaa2356e8924fdc7f8d7360bb7df6e621f  interaction/sparks.rs
// Kernel SHA-256: 6a3980b2c2b3251564fadde1f11e13a2a16af6006eaa185b3a40b4136f1aef3a  interaction/heatmap.rs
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
    key: "40339ab7c0a8220ab01b0cf9a21cdf7db69f02afd09700de406c3e27ebeb1bb3",
    title: "Key Pack",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = true;

light_kernel!("interaction/shockwave.rs");

light_kernel!("interaction/lightning.rs");

light_kernel!("interaction/ink.rs");

light_kernel!("interaction/sparks.rs");

light_kernel!("interaction/heatmap.rs");

light_kernel!("interaction/sonar.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    shockwave: Shockwave,
    lightning: Lightning,
    ink: Ink,
    sparks: Sparks,
    heatmap: Heatmap,
    sonar: Sonar,
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        match h.text("keyMode") {
            "Shockwave" => self.shockwave.tap(h, x, y),
            "Lightning" => self.lightning.tap(h, x, y),
            "Ink" => self.ink.tap(h, x, y),
            "Sparks" => self.sparks.tap(h, x, y),
            "Heatmap" => self.heatmap.tap(h, x, y),
            "Sonar" => self.sonar.tap(h, x, y),
            _ => (),
        }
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
        match h.text("keyMode") {
            "Shockwave" => self.shockwave.render(c, h, dt),
            "Lightning" => self.lightning.render(c, h, dt),
            "Ink" => self.ink.render(c, h, dt),
            "Sparks" => self.sparks.render(c, h, dt),
            "Heatmap" => self.heatmap.render(c, h, dt),
            "Sonar" => self.sonar.render(c, h, dt),
            _ => self.shockwave.render(c, h, dt),
        }
    }
}
impl Snapshot for Kernel {}
