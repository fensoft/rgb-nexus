// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/AudioSync.html
// Source SHA-256: 9bab860ac730b72d53b01dd8eb60212bc24e873fb9d5713319d7224f8fd035d7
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
    key: "9bab860ac730b72d53b01dd8eb60212bc24e873fb9d5713319d7224f8fd035d7",
    title: "ORGB: Audio Sync",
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
    sat: f64,
    value: f64,
    silence: f64,
    history: std::collections::VecDeque<[u8; 3]>,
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
            let start = n("bypass_min").max(0.0) as usize;
            let end = n("bypass_max").min(200.0) as usize;
            let gain = n("sensitivity") / 100.0;
            let (mut strongest, mut amplitude) = (0, 0.0);
            for i in start..end {
                let v = signed_amp(h.audio().freq[i]) * gain;
                if v > amplitude {
                    strongest = i;
                    amplitude = v;
                }
            }
            if amplitude > 0.0 {
                let bin = (strongest as f64 + n("hue_shift")) % 200.0;
                let target = 360.0 - bin / 199.0 * 360.0;
                let fade = 1.0 - n("color_fade_speed") / 100.0;
                let fps = if dt > 0.0 { 1.0 / dt } else { 60.0 };
                self.phase += (target - self.phase) / (fade * 10.0 + 1.0) / (fps / 60.0);
                self.sat = match h.text("saturation") {
                    "Saturate High Amplitudes" => {
                        (255.0 - 255.0 * amplitude.powi(3)).clamp(0.0, 255.0)
                    }
                    "Black & White" => 0.0,
                    _ => 255.0,
                };
                self.value = (amplitude * 255.0).min(255.0);
            } else {
                self.value = (self.value - 5.0).max(0.0);
            }
            let color = if self.value < 1.0 && h.flag("silent_color_enable") {
                self.silence = (self.silence + 1.0).min(120.0);
                hex(h.text("silent_color_value")).map(|v| v * (self.silence / 120.0))
            } else {
                self.silence = 0.0;
                hsv_rgb(self.phase / 360.0, self.sat / 255.0, self.value / 255.0)
            };
            self.history.push_front(color.map(|v| byte(v.round())));
            self.history.truncate(1024);
            let mode = h.text("roll_mode");
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let idx = match mode {
                    "Linear Horizontal" => x,
                    "Linear Vertical" => y,
                    "Radial" | "Wave" => {
                        let dx = if mode == "Wave" { 352.0 } else { 160.0 } - x;
                        (dx * dx + (100.0 - y).powi(2)).sqrt().round()
                    }
                    _ => 0.0,
                };
                c.put(
                    x,
                    y,
                    self.history.get(idx as usize).copied().unwrap_or_default(),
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
