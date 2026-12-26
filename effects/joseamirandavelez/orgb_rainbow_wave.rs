// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/RainbowWave.html
// Source SHA-256: 9483a3f2a4f22ee391c2684c092b02c06d10c0febed7ce0984c0fc68446d03a6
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
    key: "9483a3f2a4f22ee391c2684c092b02c06d10c0febed7ce0984c0fc68446d03a6",
    title: "ORGB: Rainbow Wave",
    audio: false,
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
            self.phase = (self.phase + speed * dt * 10.0) % 360.0;
            let f = n("frequency") * 0.1;
            let mut columns = [None; 320];
            for &[x, y] in h.points {
                let color = columns[x as usize].get_or_insert_with(|| {
                    hex(&hsl((self.phase + x as f64 * f) % 360.0, 100.0, 50.0)).map(byte)
                });
                c.put(x.into(), y.into(), *color);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
