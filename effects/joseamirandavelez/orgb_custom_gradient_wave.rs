// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/CustomGradientWave.html
// Source SHA-256: 1ecf8bb206fb0b66562e9d930120b1037e1afc4c4d642f4e88273d6c1f20c420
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
    key: "1ecf8bb206fb0b66562e9d930120b1037e1afc4c4d642f4e88273d6c1f20c420",
    title: "ORGB: Custom Gradient Wave",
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
    ramp: Vec<[u8; 3]>,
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
            if self.ramp.is_empty() {
                let custom =
                    ["color1", "color2", "color3", "color4", "color5", "color6"].map(|k| h.text(k));
                let custom: Vec<_> = custom
                    .into_iter()
                    .filter(|v| !v.is_empty() && *v != "#000000")
                    .collect();
                let colors: &[&str] = match h.text("preset") {
                    "Unicorn Vomit" => &[
                        "#ff0000", "#ff00e6", "#0000ff", "#00b3ff", "#00ff51", "#eaff00",
                        "#ffb300", "#ff0000",
                    ],
                    "Borealis" => &[
                        "#14e81e", "#00ea8d", "#017ed5", "#b53dff", "#8d00c4", "#14e81e",
                    ],
                    "Ocean" => &["#00007f", "#0000ff", "#00ffff", "#00aaff", "#00007f"],
                    "Pink/Blue" => &["#fe00c5", "#00c5ff", "#00c5ff", "#fe00c5"],
                    "Pink/Gold" => &["#fee000", "#fe00fe", "#fe00fe", "#fee000"],
                    "Pulse" => &["#ff5500", "#000000", "#000000", "#000000", "#ff5500"],
                    "Purple/Orange" => &[
                        "#ff2100", "#aa00ff", "#aa00ff", "#ff2100", "#ff2100", "#ff2100",
                    ],
                    "LightBlue/Purple" => &["#03fffa", "#55007f", "#55007f", "#03fffa"],
                    "Police Beacon" => &["#ff0000", "#0000ff", "#0000ff", "#ff0000", "#ff0000"],
                    "Seabed" => &["#00ff00", "#0032ff", "#0032ff", "#00ff00", "#00ff00"],
                    "Sunset" => &[
                        "#ff2100", "#ab006d", "#c01c52", "#d53737", "#ea531b", "#ff6e00",
                        "#ff0000", "#ff2100",
                    ],
                    "Vaporwave" => &[
                        "#ff71ce", "#b967ff", "#01cdfe", "#05ffa1", "#fffb96", "#ff71ce",
                    ],
                    "Custom" if custom.len() >= 2 => &custom,
                    _ => &["#ff0000", "#0000ff"],
                };
                let step = 1.0 / (colors.len() - 1) as f64;
                let stops: Vec<_> = colors
                    .iter()
                    .enumerate()
                    .map(|(i, &s)| (i as f64 * step, s))
                    .collect();
                self.ramp = sample_ramp(&stops);
            }
            self.phase = ((self.phase + 0.01 * speed * dt) % 1.0 + 1.0) % 1.0;
            let cx = 320.0 * (n("center_x") / 100.0);
            let cy = 200.0 * (n("center_y") / 100.0);
            let scale = n("spread") / 100.0;
            let distance = (cx.max(320.0 - cx).powi(2) + cy.max(200.0 - cy).powi(2)).sqrt();
            let dir = h.text("direction");
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let u = match dir {
                    "Horizontal" => scale * x / 320.0 + self.phase,
                    "Vertical" => scale * y / 200.0 + self.phase,
                    _ => {
                        scale * ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / distance
                            + if dir == "Radial In" {
                                self.phase
                            } else {
                                -self.phase
                            }
                    }
                };
                c.put(x, y, self.ramp[(((u % 1.0 + 1.0) % 1.0) * 255.0) as usize]);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
