// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/AudioVisualizer.html
// Source SHA-256: 7eda0b7f177594e7f0885dc09b24a24d124c62dff7fc484976db80d38261287c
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
    key: "7eda0b7f177594e7f0885dc09b24a24d124c62dff7fc484976db80d38261287c",
    title: "ORGB: Audio Visualizer",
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
    background: Canvas,
    foreground: Canvas,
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
            self.phase = (self.phase + n("animation_speed") * dt) % 360.0;
            let phase = self.phase;
            let paint = |surface: &mut Canvas, mode: &str, l: f64| {
                let sinusoid = |deg: f64| {
                    let radians = deg * PI / 180.0;
                    [0.0, 2.0 * PI / 3.0, 4.0 * PI / 3.0]
                        .map(|shift| l * (127.0 * (radians + shift).sin() + 128.0))
                };
                match mode {
                    "Original" => {
                        for &[x, y] in h.points {
                            surface.put(
                                x.into(),
                                y.into(),
                                sinusoid(x as f64 / 320.0 * 360.0 - phase).map(byte),
                            );
                        }
                    }
                    "Color Wheel" | "Color Wheel 2" => {
                        let cy = if mode == "Color Wheel" { 100.0 } else { 200.0 };
                        for &[x, y] in h.points {
                            let [x, y] = [x, y].map(f64::from);
                            let hue =
                                ((y - cy).atan2(x - 160.0) * 180.0 / PI + 180.0 + phase) % 360.0;
                            surface.put(x, y, hsl_digits(hue, 100.0, l * 50.0));
                        }
                    }
                    "Spectrum Cycle" => {
                        surface.fill_rect(0.0, 0.0, 320.0, 200.0, &hsl(phase, 100.0, l * 50.0))
                    }
                    "Sinusoidal Cycle" => {
                        let [r, g, b] = sinusoid(phase);
                        surface.fill_rect(0.0, 0.0, 320.0, 200.0, &rgb(r, g, b));
                    }
                    "Rainbow" => {
                        let colors: Vec<_> = (0..7)
                            .map(|i| hsl((phase + i as f64 * 60.0) % 360.0, 100.0, 50.0))
                            .collect();
                        let stops: Vec<_> = colors
                            .iter()
                            .enumerate()
                            .map(|(i, s)| (i as f64 / 6.0, s.as_str()))
                            .collect();
                        surface.alpha = l;
                        surface.fill_rect(
                            0.0,
                            0.0,
                            320.0,
                            200.0,
                            &linear(0.0, 0.0, 320.0, 0.0, &stops),
                        );
                        surface.alpha = 1.0;
                    }
                    _ => {
                        let named = |name: &str| match name {
                            "White" => "#ffffff",
                            "Red" => "#ff0000",
                            "Orange" => "#ffa500",
                            "Yellow" => "#ffff00",
                            "Green" => "#00ff00",
                            "Cyan" => "#00ffff",
                            "Blue" => "#0000ff",
                            "Purple" => "#800080",
                            "Electric Aquamarine" => "#7fffd4",
                            "Magenta" => "#ff00ff",
                            _ => "#000000",
                        };
                        let mut palette = if mode.starts_with("Rainbow Bars") {
                            vec!["Red", "Yellow", "Green", "Cyan", "Blue", "Magenta"]
                        } else {
                            mode.split('/').collect::<Vec<_>>()
                        };
                        if mode == "Rainbow Bars Inverse" {
                            palette.reverse();
                        }
                        if palette.len() == 1 {
                            let [r, g, b] = hex(named(palette[0])).map(|v| v * l);
                            surface.fill_rect(0.0, 0.0, 320.0, 200.0, &rgb(r, g, b));
                        } else {
                            let step = 1.0 / (palette.len() - 1) as f64;
                            let stops: Vec<_> = palette
                                .iter()
                                .enumerate()
                                .map(|(i, name)| (i as f64 * step, named(name)))
                                .collect();
                            surface.alpha = l;
                            surface.fill_rect(
                                0.0,
                                0.0,
                                320.0,
                                200.0,
                                &linear(0.0, 0.0, 0.0, 200.0, &stops),
                            );
                            surface.alpha = 1.0;
                        }
                    }
                }
            };
            paint(
                &mut self.background,
                h.text("background_mode"),
                n("background_brightness") / 100.0,
            );
            paint(&mut self.foreground, h.text("foreground_mode"), 1.0);
            let level = |x: f64| signed_amp(h.audio().freq[(x / 320.0 * 200.0) as usize]);
            let factor = if h.flag("reactive_background") {
                (level(2.0) + level(3.0) + level(4.0)) / 3.0
            } else {
                1.0
            };
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let out = if level(x) > 1.0 - y / 200.0 {
                    self.foreground.get(x, y)
                } else {
                    self.background.get(x, y).map(|v| byte(v as f64 * factor))
                };
                c.put(x, y, out);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
