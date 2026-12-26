// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/StarryNight.html
// Source SHA-256: 54d2cbdb92c387ae2d82c267cac06f874f8e45f7892e73be1e3396ea63f9a614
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
    key: "54d2cbdb92c387ae2d82c267cac06f874f8e45f7892e73be1e3396ea63f9a614",
    title: "ORGB: Starry Night",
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
    stars: Vec<(u8, usize, [f64; 3], f64, f64)>,
    occupied: Vec<bool>,
    active: usize,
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
            let palette = colors(h, 3);
            let choose = || {
                if random {
                    random_rgb(h)
                } else {
                    palette[(h.random() * palette.len() as f64) as usize]
                }
            };
            let count = (64000.0 * (n("star_density") / 100.0)).floor() as usize;
            self.stars.resize_with(count, || (0, 0, choose(), 0.0, 0.0));
            self.occupied.resize(64000, false);
            let background = hex(h.text("background_color"))
                .map(|v| v * (n("background_brightness") / 100.0).clamp(0.0, 1.0));
            c.fill_rect(0.0, 0.0, 320.0, 200.0, &css(background));
            let durations = [
                0.0,
                4000.0 * (50.0 / n("fade_in_speed").max(1.0)),
                2000.0 * (50.0 / n("star_on_time").max(1.0)),
                4000.0 * (50.0 / n("fade_out_speed").max(1.0)),
            ];
            for (stage, index, col, start, duration) in &mut self.stars {
                if *stage == 0 {
                    let chance = (0.0005 + (1.0 - self.active as f64 / 64000.0) * 0.01)
                        * (dt * 1000.0 / 16.0);
                    if h.random() >= chance {
                        continue;
                    }
                    for attempt in 0..=50 {
                        let i = (h.random() * 320.0 * 200.0) as usize;
                        if attempt < 50 && !self.occupied[i] {
                            self.occupied[i] = true;
                            self.active += 1;
                            *index = i;
                            *stage = 1;
                            break;
                        }
                    }
                    if *stage == 0 {
                        continue;
                    }
                    *start = now;
                    *duration = durations[1] * (0.75 + h.random() * 0.5);
                } else if now - *start >= *duration {
                    if *stage == 3 {
                        *stage = 0;
                        self.occupied[*index] = false;
                        self.active -= 1;
                        *col = choose();
                        continue;
                    }
                    *stage += 1;
                    *start = now;
                    *duration = durations[*stage as usize] * (0.75 + h.random() * 0.5);
                }
                let t = match *stage {
                    1 => (now - *start) / *duration,
                    3 => 1.0 - (now - *start) / *duration,
                    _ => 1.0,
                };
                let out = mix(background, *col, t * t).map(|v| byte(v.round()));
                c.put((*index % 320) as f64, (*index / 320) as f64, out);
            }
        }
    }
}
impl Snapshot for Kernel {}
