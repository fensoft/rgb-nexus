// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/StaticPack.html
// Source SHA-256: 9e667332d02b491f40d3c735627a79a4990d78734e443bb8476cb0504d12287b
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 61de5e7d1cfaaa230e4cc287282767a35c57a918304b4b97fbd3f4e0e7bd287c  interaction/pixels.rs
// Kernel SHA-256: 9d1e1e7664fff3b9abe231f100604344eb6ad5853ee6bf4b1cad7c799b11d065  interaction/gradient.rs
// Kernel SHA-256: 131aa0a58d7811117c1b5d10e65e8e84914e3e9bc3cb2f8bc6c46030420fc50d  interaction/breathing.rs
// Kernel SHA-256: f8ef8b62e023f2968d7fcd8f9d62e77064d0e3fe48a1ba0758b1a2d6ea1d3410  interaction/wave.rs
// Kernel SHA-256: ae9304d890efa5180de05af7d48b3c0ab86fdf4669b77e643a46c741556ee854  interaction/scanner.rs
// Kernel SHA-256: 63d785e2d9b6a378767da2f690ea2cba60ea11668dcda515accf512dbe7ee35d  interaction/twinkle.rs
// Kernel SHA-256: d2adde5875c28bb5c8c8bf8b4ec663f80569307d0ebe617406efa067a986e616  interaction/rain.rs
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
    key: "9e667332d02b491f40d3c735627a79a4990d78734e443bb8476cb0504d12287b",
    title: "Static Pack",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = true;

light_kernel!("interaction/pixels.rs");

light_kernel!("interaction/gradient.rs");

light_kernel!("interaction/breathing.rs");

light_kernel!("interaction/wave.rs");

light_kernel!("interaction/scanner.rs");

light_kernel!("interaction/twinkle.rs");

light_kernel!("interaction/rain.rs");
#[derive(Default, Clone)]
struct Kernel {
    prev: f64,
    gradient: Gradient,
    breathing: Breathing,
    wave: Wave,
    scanner: Scanner,
    twinkle: Twinkle,
    rain: Rain,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        let dt = dt.min(0.05);
        match h.text("staticMode") {
            "Gradient" => self.gradient.render(c, h, dt),
            "Breathing" => self.breathing.render(c, h, dt),
            "Wave" => self.wave.render(c, h, dt),
            "Scanner" => self.scanner.render(c, h, dt),
            "Twinkle" => self.twinkle.render(c, h, dt),
            "Rain" => self.rain.render(c, h, dt),
            _ => self.gradient.render(c, h, dt),
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
