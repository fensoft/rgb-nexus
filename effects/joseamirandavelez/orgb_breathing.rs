// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Breathing.html
// Source SHA-256: cc15f6e2e1039083349d54d5e917c33469dadc382ed83c81bdb5c222cecb5216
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
    key: "cc15f6e2e1039083349d54d5e917c33469dadc382ed83c81bdb5c222cecb5216",
    title: "ORGB: Breathing",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("orgb/math.rs");

#[derive(Default)]
struct Kernel {
    last: f64,
    phase: f64,
    index: usize,
    hue: Option<[f64; 3]>,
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
            if self.hue.is_none() {
                self.phase = PI;
            }
            self.phase += speed / 100.0 * dt * 2.0;
            if self.phase >= PI {
                self.phase %= PI;
                self.hue = Some(if random {
                    [h.random(), 1.0, 0.5]
                } else {
                    let list = ["color1", "color2", "color3", "color4"].map(|k| h.text(k));
                    let list: Vec<_> = list.into_iter().filter(|v| !v.is_empty()).collect();
                    let active = list.get(self.index).copied().unwrap_or("#ff0000");
                    self.index = (self.index + 1) % list.len().max(1);
                    hue_space(active, true)
                });
            }
            let [hue, s, _] = self.hue.unwrap_or([0.0, 1.0, 0.5]);
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &hsl(hue * 360.0, s * 100.0, self.phase.sin().powi(3) * 50.0),
            );
        }
    }
}
impl Snapshot for Kernel {}
