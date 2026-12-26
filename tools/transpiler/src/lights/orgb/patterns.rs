pub(super) fn lower(key: &str) -> Option<super::Parts> {
    Some(match key {
        // Audio visualizer. Keep the two persistent surfaces: the bars and
        // rainbow use globalAlpha and therefore accumulate across frames.
        "7eda0b7f" => kernel!(|background: Canvas, foreground: Canvas| {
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
        }),
        // Bubbles
        "48f9c013" => kernel!(|rings: Vec<(f64, f64, [f64; 3], f64, f64)>| {
            for (r, rate, _, _, _) in &mut self.rings {
                *r += 0.2 * (speed / 10.0) * *rate * dt * 60.0;
            }
            if h.random() < 1.0 / n("rarity") && (self.rings.len() as f64) < n("max_bubbles") {
                let mut palette = colors(h, 5);
                palette.retain(|v| *v != [0.0; 3]);
                let color = if random {
                    random_rgb(h)
                } else if palette.is_empty() {
                    [255.0; 3]
                } else {
                    palette[(h.random() * palette.len() as f64) as usize]
                };
                self.rings.push((
                    0.0,
                    1.0 + h.random() * 10.0,
                    color,
                    h.random() * 320.0,
                    h.random() * 200.0,
                ));
            }
            let limit = n("max_expansion");
            self.rings.retain(|ring| ring.0 < limit);
            let width = 0.1 * n("bubbles_thickness");
            let bg = hex(h.text("background_color"));
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let mut best = 0.0;
                let mut out = bg;
                for &(r, _, col, cx, cy) in &self.rings {
                    let dist = ((cx - x).powi(2) + (cy - y).powi(2)).sqrt();
                    let t = (255.0 * (1.0 / ((dist - r).abs() / width).powi(2))).min(255.0);
                    if t > best {
                        best = t;
                        out = normalized_screen(bg, col.map(|v| v * (t / 255.0)));
                    }
                }
                c.put(x, y, out.map(|v| byte(v.round())));
            }
        }),
        // Bubble collision
        "8cf3e1ca" => kernel!(|bubbles: Vec<([f64; 2], [f64; 2], f64, [f64; 3])>| {
            self.phase += dt;
            if (self.bubbles.len() as f64) < n("max_bubbles")
                && self.phase > 1.0 / (n("spawn_rate") / 100.0)
            {
                let palette: &[&str] = match h.text("palette") {
                    "Vaporwave" => &["#ff71ce", "#b967ff", "#01cdfe", "#05ffa1", "#fffb96"],
                    "Ocean" => &["#00007f", "#0000ff", "#00ffff", "#00aaff"],
                    "Sunset" => &[
                        "#ff2100", "#ab006d", "#c01c52", "#d53737", "#ea531b", "#ff6e00",
                    ],
                    "Forest" => &["#113c16", "#2d7f39", "#56a661", "#80d08a", "#aad8b1"],
                    "Fire" => &["#ff0000", "#ff6a00", "#ffd700", "#ffff00", "#ff8c00"],
                    _ => &[
                        "#ff0000", "#ff7f00", "#ffff00", "#00ff00", "#0000ff", "#4b0082", "#9400d3",
                    ],
                };
                let color = if random {
                    random_rgb(h)
                } else {
                    hex(palette[(h.random() * palette.len() as f64) as usize])
                };
                let size = n("bubble_size");
                let r = size * (0.5 + h.random() * 0.75);
                let angle = h.random() * PI * 2.0;
                let rate = (speed / 5.0) / (r / size).max(0.1);
                let _id = h.random();
                self.bubbles.push((
                    [h.random() * 320.0, h.random() * 200.0],
                    [angle.cos() * rate, angle.sin() * rate],
                    r,
                    color,
                ));
                self.phase = 0.0;
            }
            for (p, v, r, _) in &mut self.bubbles {
                for (i, bound) in [320.0, 200.0].into_iter().enumerate() {
                    p[i] += v[i] * dt;
                    if p[i] - *r < 0.0 {
                        p[i] = *r;
                        v[i] = v[i].abs();
                    } else if p[i] + *r > bound {
                        p[i] = bound - *r;
                        v[i] = -v[i].abs();
                    }
                }
            }
            for i in 0..self.bubbles.len() {
                let (left, right) = self.bubbles.split_at_mut(i + 1);
                let (p, v, r, _) = &mut left[i];
                for (q, u, s, _) in right {
                    let d = [p[0] - q[0], p[1] - q[1]];
                    let d2 = d[0] * d[0] + d[1] * d[1];
                    let radii = *r + *s;
                    if d2 >= radii * radii || d2 == 0.0 {
                        continue;
                    }
                    let distance = d2.sqrt();
                    let normal = d.map(|v| v / distance);
                    let impulse = (v[0] - u[0]) * normal[0] + (v[1] - u[1]) * normal[1];
                    for j in 0..2 {
                        let move_by = normal[j] * (radii - distance) * 0.5;
                        p[j] += move_by;
                        q[j] -= move_by;
                        v[j] -= impulse * normal[j];
                        u[j] += impulse * normal[j];
                    }
                }
            }
            c.fill_rect(0.0, 0.0, 320.0, 200.0, h.text("background_color"));
            for &([x, y], _, r, color) in &self.bubbles {
                c.begin();
                c.arc(x, y, r, 0.0, TAU);
                c.fill(&css(color));
            }
        }),
        // Custom blink
        "783ec13f" => kernel!(|step: Option<usize>, palette: [[f64; 3]; 4]| {
            self.phase += 0.1 * speed * dt;
            let t = self.phase;
            let seq: Vec<_> = (1..=8)
                .map(|i| h.text(&format!("pattern_step_{i}")))
                .filter(|s| !s.is_empty() && *s != "Off")
                .collect();
            if seq.is_empty() {
                c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
                return;
            }
            let step = ((t.floor() / n("interval")).floor() as usize) % seq.len();
            if self.step != Some(step) {
                self.step = Some(step);
                self.palette = ["color1", "color2", "color3", "color4"].map(|k| {
                    if random {
                        random_rgb(h)
                    } else {
                        hex(h.text(k))
                    }
                });
            }
            let (pattern, variant) = seq[step].rsplit_once(' ').unwrap_or(("Off", "0"));
            let v = variant.parse::<usize>().unwrap_or(0);
            let even = t.floor() % 2.0 == 0.0;
            let offset = match (pattern, v) {
                ("Breath", 2) => t,
                ("Breath", 4) => -t,
                ("Marquee" | "Moving Band", 1) => t,
                ("Marquee" | "Moving Band", 2) => -t,
                ("Marquee" | "Moving Band", 3) => 2.0 * t,
                ("Marquee" | "Moving Band", 4) => -2.0 * t,
                _ => 0.0,
            };
            let second = if pattern == "Breath" {
                v > 2
            } else {
                v % 2 == 0
            };
            let pair = if second { 2 } else { 0 };
            let pulse = |scale: f64| 0.5 + 0.5 * (t * scale).sin();
            let palette = self.palette;
            for &[x, y] in h.points {
                let x = x as f64;
                let p = x + offset;
                let odd = p.floor() % 2.0 != 0.0;
                let first = (p + 1.0).floor() % 4.0 == 0.0;
                let col = match pattern {
                    "Moving Band" => palette[(p.floor() % 4.0).abs() as usize],
                    "Alternate" => palette[pair + ((x >= 160.0) != even) as usize],
                    "Flash" if pulse(2.0_f64.powi(v as i32)) > 0.5 => palette[x as usize % 4],
                    "Blink" | "Marquee" if odd => palette[pair + (first != even) as usize],
                    "Breath" if v == 5 => palette[x as usize % 4]
                        .map(|c| c * if odd { 1.0 - pulse(1.0) } else { pulse(1.0) }),
                    "Breath" if odd => palette[pair + (!first) as usize]
                        .map(|c| c * pulse(if first { 1.0 } else { 2.0 })),
                    _ => [0.0; 3],
                };
                c.put(x, y.into(), col.map(|v| byte(v.round())));
            }
        }),
        // Smooth blink
        "1eaf0de0" => kernel!(|timer: f64, pair: Option<[[f64; 3]; 4]>| {
            let interval = n("interval").max(0.1);
            let pulses = n("pulses").max(1.0);
            let duration = pulses * (n("pulse_duration").max(1.0) / 1000.0);
            let [a, b] = if random {
                let pair = self
                    .pair
                    .get_or_insert_with(|| std::array::from_fn(|_| random_rgb(h)));
                let t = self.timer / (interval * 0.5);
                [mix(pair[0], pair[1], t), mix(pair[2], pair[3], t)]
            } else {
                ["color1", "color2"].map(|k| hex(h.text(k)))
            };
            let p = self.phase % (interval + duration);
            let pulse = if p < interval {
                1.0
            } else {
                0.5 + 0.5 * (TAU * (pulses / duration) * (p - interval) - PI * 0.5).sin()
            };
            self.phase += dt;
            self.timer += dt;
            if self.timer >= interval {
                let next = [random_rgb(h), random_rgb(h)];
                if let Some(pair) = &mut self.pair {
                    *pair = [pair[1], next[0], pair[3], next[1]];
                }
                self.timer %= interval;
            }
            if h.text("rendering_mode") == "Solid" {
                c.fill_rect(0.0, 0.0, 320.0, 200.0, &css(mix(a, b, pulse)));
            } else {
                let cx = 320.0 * (n("center_x") / 100.0);
                let cy = 200.0 * (n("center_y") / 100.0);
                let strength = (100.0 - n("strength")) / 100.0;
                for &[x, y] in h.points {
                    let [x, y] = [x, y].map(f64::from);
                    let d = ((cx - x).powi(2) + (cy - y).powi(2)).sqrt() / 35600.0_f64.sqrt();
                    c.put(
                        x,
                        y,
                        mix(a, b, pulse + d * strength).map(|v| byte(v.round())),
                    );
                }
            }
        }),
        _ => return None,
    })
}
