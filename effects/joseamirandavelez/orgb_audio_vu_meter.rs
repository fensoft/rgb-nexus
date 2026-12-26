// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/AudioVUMeter.html
// Source SHA-256: 5e0b7582a1e3988ce389f69741f64f74a1ebfbfb161923feaf22f1fc900d5fc1
// Kernel SHA-256: e3164c96e8166a7f812cea4e114a5ea7e7513133deeebe90b32cd935def82e13  orgb/math.rs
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
    key: "5e0b7582a1e3988ce389f69741f64f74a1ebfbfb161923feaf22f1fc900d5fc1",
    title: "ORGB: Audio VU Meter",
    audio: true,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

const DENSE: bool = true;

light_kernel!("orgb/math.rs");

#[derive(Default, Clone)]
struct Kernel {
    last: f64,
    phase: f64,
    peak: f64,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let now = h.time;
        let dt = (now - self.last) / 1000.0;
        self.last = now;
        let n = |key: &str| h.num(key);
        let random = h.flag("random_colors");
        let speed = n("speed");
        {
            let amp = (h.audio().freq.iter().copied().map(signed_amp).sum::<f64>() / 200.0 * 4.0)
                .min(1.0);
            self.peak = if self.peak > amp {
                (self.peak - 0.1 * speed * dt).max(0.0)
            } else {
                amp
            };
            let sat = n("saturation") / 255.0;
            let offset = n("hue_offset");
            let spread = n("hue_spread") / 100.0;
            let invert = h.flag("invert_hue");
            for &[x, y] in h.points {
                let y = y as f64;
                let height = 200.0 - y;
                let mut hue = (offset + height / 200.0 * 360.0 * spread) % 360.0;
                if invert {
                    hue = 360.0 - hue;
                }
                let v = if height <= amp * 200.0 {
                    1.0
                } else {
                    (1.0 - (self.peak * 200.0 - height).abs()).max(0.0)
                };
                c.put(
                    x.into(),
                    y,
                    hsv_rgb(hue / 360.0, sat, v).map(|v| byte(v.round())),
                );
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
