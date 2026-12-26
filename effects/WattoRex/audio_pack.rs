// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/AudioPack.html
// Source SHA-256: d2fd1f38e0e8f61eace22f96a90f93fc97b19c61cd846adb618a867e479c7f70
// Kernel SHA-256: 01623e4de8ce08c1b3449915eac59abee507e2cd147625d61525b16f8f6c69d0  audio/pack.rs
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
    key: "d2fd1f38e0e8f61eace22f96a90f93fc97b19c61cd846adb618a867e479c7f70",
    title: "Audio Pack",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const MODE: &str = "Pack";

light_kernel!("audio/pack.rs");

impl Light for Kernel {
    fn tap(&mut self, _c: &mut Canvas, h: &Host, x: f64, y: f64) {
        if (MODE == "Shockwave" || h.text("audioMode") == "Shockwave") && h.flag("keyWaves") {
            self.ring(x, y, 45.0, 0.7);
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        self.render(c, h);
    }
}
impl Snapshot for Kernel {}
