// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/SparkleFade.html
// Source SHA-256: 3f7c1e96b9ce573c2d5ae03602b39349cd6b3e27f13554378fc4f3ee192bb36d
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
    key: "3f7c1e96b9ce573c2d5ae03602b39349cd6b3e27f13554378fc4f3ee192bb36d",
    title: "ORGB: Sparkle Fade",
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
    stage: u8,
    color: Option<[f64; 3]>,
    fades: Vec<(f64, f64)>,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let now = h.time;
        let dt = if self.last == 0.0 {
            0.016
        } else {
            (now - self.last) / 1000.0
        };
        self.last = now;
        if dt <= 0.0 {
            return;
        }
        let n = |key: &str| h.num(key);
        let random = h.flag("random_colors");
        let speed = n("speed");
        {
            let choose = || {
                if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                }
            };
            let color = self.color.get_or_insert_with(choose);
            let fade_in = n("fade_in_time").max(1.0);
            let fade_out = n("fade_out_time").max(1.0);
            self.phase += dt * 1000.0;
            match self.stage {
                0 if self.phase >= n("off_time") => {
                    self.phase = 0.0;
                    self.stage = 1;
                    *color = choose();
                }
                1 if self.phase >= fade_in => {
                    self.phase = 0.0;
                    self.stage = 2;
                }
                2 if self.phase >= 500.0 => {
                    self.phase = 0.0;
                    self.stage = 3;
                    self.fades.clear();
                    self.fades.resize_with(64000, || {
                        (
                            now + h.random() * fade_out * 0.5,
                            h.random() * fade_out * 0.5 + fade_out * 0.5,
                        )
                    });
                }
                3 => {
                    let max = color[0].max(color[1]).max(color[2]);
                    if self.fades.iter().all(|&(start, dur)| {
                        max * (1.0 - ((now - start) / dur).clamp(0.0, 1.0)) <= 1.0
                    }) {
                        self.stage = 0;
                        self.phase = 0.0;
                    }
                }
                _ => {}
            }
            if self.stage == 3 {
                for (i, &(start, dur)) in self.fades.iter().enumerate() {
                    let t = 1.0 - ((now - start) / dur).clamp(0.0, 1.0);
                    let mut rgb = color.map(|v| v * t);
                    if rgb.iter().all(|&v| v <= 1.0) {
                        rgb = [0.0; 3];
                    }
                    c.put(
                        (i % 320) as f64,
                        (i / 320) as f64,
                        rgb.map(|v| byte(v.round())),
                    );
                }
            } else {
                let t = match self.stage {
                    0 => 0.0,
                    1 => self.phase / fade_in,
                    _ => 1.0,
                };
                c.fill_rect(0.0, 0.0, 320.0, 200.0, &css(color.map(|v| v * t)));
            }
        }
    }
}
impl Snapshot for Kernel {}
