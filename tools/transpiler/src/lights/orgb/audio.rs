pub(super) fn lower(key: &str) -> Option<super::Parts> {
    Some(match key {
        // Audio VU meter
        "5e0b7582" => kernel!(|peak: f64| {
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
        }),
        // Audio sync
        "9bab860a" => {
            kernel!(|sat: f64,
                     value: f64,
                     silence: f64,
                     history: std::collections::VecDeque<[u8; 3]>| {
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
            })
        }
        // Swirl circles audio
        "5a2df030" => kernel!(|pair: Option<[[f64; 3]; 2]>| {
            let pair = self.pair.get_or_insert_with(|| {
                ["color1", "color2"].map(|k| {
                    if random {
                        [h.random(), 1.0, 1.0]
                    } else {
                        hue_space(h.text(k), false)
                    }
                })
            });
            let level = (h.audio().freq.iter().copied().map(signed_amp).sum::<f64>() / 200.0
                * 20.0)
                .clamp(0.1, 5.0);
            self.phase = (self.phase + speed / 50.0 * dt * PI) % TAU;
            if random {
                pair[0][0] = (pair[0][0] + 0.001 * speed * dt) % 1.0;
                pair[1][0] = (pair[1][0] + 0.001 * speed * dt * 1.3) % 1.0;
            }
            let r = 100.0 * (n("radius") / 100.0);
            let (dx, dy) = (r * self.phase.cos(), r * self.phase.sin());
            let power = 1.0 / (n("glow") / 10.0 + 1.0) * level;
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let circle = |sign: f64, [hue, s, v]: [f64; 3]| {
                    let dist = ((160.0 + sign * dx - x).powi(2) + (100.0 + sign * dy - y).powi(2))
                        .sqrt()
                        / 35600.0_f64.sqrt();
                    hsv_rgb(hue, s, (v * (1.0 - dist.powf(power))).max(0.0)).map(f64::round)
                };
                c.put(
                    x,
                    y,
                    screen(circle(1.0, pair[0]), circle(-1.0, pair[1])).map(|v| byte(v.round())),
                );
            }
        }),
        _ => return None,
    })
}
