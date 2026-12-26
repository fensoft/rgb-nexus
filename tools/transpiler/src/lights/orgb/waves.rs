pub(super) fn lower(key: &str) -> Option<super::Parts> {
    Some(match key {
        // Color wheel
        "5f7cf3d6" => kernel!({
            self.phase = (self.phase + speed * dt) % 360.0;
            let sign = if h.text("direction") == "Clockwise" {
                1.0
            } else {
                -1.0
            };
            let cx = 320.0 * (n("x_position") / 100.0);
            let cy = 200.0 * (n("y_position") / 100.0);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let angle = (y - cy).atan2(x - cx) * 180.0 / PI + 180.0;
                let hue = self.phase + sign * angle;
                c.put(
                    x,
                    y,
                    angle_rgb((hue % 360.0 + 360.0) % 360.0 / 360.0, 1.0, 0.5).map(byte),
                );
            }
        }),
        // Radial rainbow
        "42080fe0" => kernel!({
            self.phase = (self.phase + speed * dt * 5.0) % 360.0;
            let round = h.text("shape") == "Circles";
            let cx = 320.0 * (n("x_position") / 100.0);
            let cy = 200.0 * (n("y_position") / 100.0);
            let frequency = n("frequency") * 0.5;
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let (dx, dy) = (cx - x, cy - y);
                let radius = if round {
                    (dx * dx + dy * dy).sqrt()
                } else {
                    dx.abs().max(dy.abs())
                };
                let hue = radius * frequency - self.phase;
                c.put(
                    x,
                    y,
                    angle_rgb((hue % 360.0 + 360.0) % 360.0 / 360.0, 1.0, 0.5).map(byte),
                );
            }
        }),
        // Rotating rainbow
        "5dff9976" => kernel!(|offset: f64| {
            self.phase += 0.1 * speed * dt;
            self.offset = (self.offset + n("color_speed") * dt) % 360.0;
            let (sin, cos) = self.phase.sin_cos();
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let hue =
                    self.offset + 360.0 * (((x - 160.0) * sin + (y - 100.0) * cos) / 200.0 * 2.0);
                c.put(
                    x,
                    y,
                    angle_rgb((hue % 360.0 + 360.0) % 360.0 / 360.0, 1.0, 0.5).map(byte),
                );
            }
        }),
        // Double rotating rainbow
        "7aac100e" => kernel!(|started: bool| {
            if !self.started {
                self.phase = 1000.0;
                self.started = true;
            }
            self.phase += 0.1 * speed * dt;
            let (sin, cos) = self.phase.sin_cos();
            let offset = self.phase * n("color_speed");
            let f = n("frequency");
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let hue = offset
                    + 360.0
                        * (f * (y - 100.0) * cos + (320.0 * 0.22 - (x - 160.0).abs()) * f * sin)
                        / 128.0;
                c.put(
                    x,
                    y,
                    angle_rgb((hue % 360.0 + 360.0) % 360.0 / 360.0, 1.0, 0.5).map(byte),
                );
            }
        }),
        // Mask
        "1f9810b0" => kernel!({
            let (left, top) = (n("x_pos"), n("y_pos"));
            let xr = left..left + n("width");
            let yr = top..top + n("height");
            let a = hex(h.text("color_inside")).map(byte);
            let b = hex(h.text("color_outside")).map(byte);
            let invert = h.flag("invert_colors");
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let inside = xr.contains(&(x / 320.0)) && yr.contains(&(y / 200.0));
                c.put(x, y, if inside != invert { a } else { b });
            }
        }),
        // Moving panes
        "2c054728" => kernel!({
            self.phase += speed / 10.0 * dt;
            let width = 320.0 / n("divisions").max(2.0);
            let [a, b] = ["color1", "color2"].map(|k| hex(h.text(k)));
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = if (x / width).floor() % 2.0 == 0.0 {
                    -self.phase
                } else {
                    self.phase
                };
                let factor = 0.5 * (1.0 + (y / 50.0 + t + PI / 4.0).sin());
                c.put(x, y, mix(a, b, factor).map(|v| byte(v.round())));
            }
        }),
        // ZigZag
        "4f7e9878" => kernel!({
            self.phase = (self.phase + 0.01 * speed * dt * 2.0) % 2.0;
            let head = self.phase.min(2.0 - self.phase);
            let [hue, s, v] = hue_space(h.text("user_color"), false);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let p = (x * 200.0 + if x % 2.0 == 0.0 { y } else { 199.0 - y }) / 63999.0;
                let l = (1.0 - (head - p)).powi(3) * 0.5;
                let col = if p >= head {
                    [0.0; 3]
                } else if random {
                    angle_rgb((p * 360.0 - self.phase * 100.0) % 360.0 / 360.0, 1.0, l)
                } else {
                    angle_rgb(hue, s, v * l)
                };
                c.put(x, y, col.map(byte));
            }
        }),
        // Comet
        "e8c8d16e" => kernel!({
            self.phase += 5.0 * speed * dt;
            let size = (n("comet_size") / 100.0 * 320.0).max(1.0);
            let head = self.phase * 1.5 % (320.0 + size);
            let [hue, s, v] = hue_space(h.text("user_color"), false);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let f = 1.0 - (head - x) / size;
                let col = if x < head - size || x > head {
                    [0.0; 3]
                } else if random {
                    angle_rgb(
                        (self.phase * 50.0 + f * 180.0) % 360.0 / 360.0,
                        f.powf(0.2),
                        f.powi(3) * 0.5,
                    )
                } else {
                    angle_rgb(hue, f.powf(0.2) * s, f.powi(3) * v * 0.5)
                };
                c.put(x, y, col.map(byte));
            }
        }),
        // Gradient wave
        "46f25b2b" => kernel!(|pair: Option<[[f64; 3]; 2]>| {
            let pair = self.pair.get_or_insert_with(|| {
                ["color1", "color2"].map(|k| {
                    if random {
                        random_rgb(h)
                    } else {
                        hex(h.text(k))
                    }
                })
            });
            self.phase += 32.0 * (speed / 10.0) * dt;
            if self.phase >= 640.0 {
                self.phase %= 640.0;
                if random {
                    *pair = [random_rgb(h), random_rgb(h)];
                }
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let p = (x + self.phase) % 640.0;
                let t = if p < 320.0 {
                    p / 320.0
                } else {
                    1.0 - (p - 320.0) / 320.0
                };
                c.put(x, y, mix(pair[0], pair[1], t).map(|v| byte(v.round())));
            }
        }),
        // Wavy
        "4c102e2b" => kernel!(|falling: bool, sine: f64, hue: Option<f64>| {
            let delta = 0.01 * n("oscillation_speed") * dt * 60.0;
            self.sine += if self.falling { -delta } else { delta };
            if self.sine.abs() >= 1.0 {
                self.sine = self.sine.signum();
                self.falling = !self.falling;
            }
            self.phase = (self.phase + 0.05 * n("wave_speed") * dt * 60.0) % 320.0;
            let [a, b] = if random {
                let hue = self.hue.get_or_insert_with(|| h.random());
                *hue = (*hue + 0.1 * (n("color_change_speed") / 10.0) * dt) % 1.0;
                [*hue, (*hue + 0.5) % 1.0].map(|t| hsv_rgb(t, 1.0, 1.0).map(f64::round))
            } else {
                ["color1", "color2"].map(|k| hex(h.text(k)))
            };
            let k = n("wave_frequency") * PI * 2.0 / 320.0;
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = 0.5 + self.sine / 2.0 + ((x + self.phase) * k).sin() / 2.0;
                c.put(x, y, mix(a, b, t).map(|v| byte(v.round())));
            }
        }),
        // Fractal motion
        "51b9d202" => kernel!(|blend: f64, pair: Option<[[f64; 3]; 2]>| {
            let delta = speed / 50.0 * dt;
            self.phase += 0.1 * delta;
            let bg = hex(h.text("background_color"));
            let fg = if random {
                let pair = self
                    .pair
                    .get_or_insert_with(|| [random_rgb(h), random_rgb(h)]);
                self.blend += 0.005 * delta;
                if self.blend >= 1.0 {
                    *pair = [pair[1], random_rgb(h)];
                    self.blend %= 1.0;
                }
                mix(pair[0], pair[1], self.blend)
            } else {
                hex(h.text("user_color"))
            };
            let m = [
                "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9", "m10", "m11", "m12",
            ]
            .map(|k| n(k) * 0.01);
            let t = -self.phase * (speed / 100.0);
            let amp = 0.1 * (n("amplitude") * 0.01) * m[11];
            let f = n("frequency") / 10000.0;
            let thickness = n("thickness").max(1.0);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let a = x * f;
                let mut wave = a.sin() + (a * m[0] + t).sin() * m[1];
                for i in [2, 5, 8] {
                    wave += (a * m[i] + t * m[i + 1]).sin() * m[i + 2];
                }
                let dist = ((1.0 + wave * amp) * 100.0 - y).abs();
                c.put(
                    x,
                    y,
                    mix(bg, fg, 1.0 - dist / thickness).map(|v| byte(v.round())),
                );
            }
        }),
        // Crossing beams
        "367d7fe9" => kernel!(|hues: Option<[[f64; 3]; 2]>| {
            self.phase += speed * dt;
            let pair = self.hues.get_or_insert_with(|| {
                if random {
                    [[0.0, 1.0, 1.0], [240.0, 1.0, 1.0]]
                } else {
                    ["color1", "color2"].map(|k| hue_space(h.text(k), false))
                }
            });
            if random {
                for i in 0..2 {
                    pair[i][0] = (pair[i][0] + speed / 5.0 * 50.0 * dt * [1.0, 1.3][i]) % 360.0;
                }
            }
            let decay = 0.999 - n("glow") / 100.0 * 0.04;
            let width = n("thickness") / 100.0;
            let cx = 160.0 * (1.0 + (0.01 * n("h_speed") * self.phase).sin());
            let cy = 100.0 * (1.0 + (0.01 * n("v_speed") * self.phase).sin());
            let beam = |dist: f64, size: f64, [hue, s, v]: [f64; 3]| {
                let core = (width * size).max(1.0);
                let glow = if dist <= core {
                    1.0 - dist / (core + 1.0)
                } else {
                    decay.powf(dist - core)
                };
                hsv_rgb(
                    if random { hue / 360.0 } else { hue },
                    s,
                    v * glow.clamp(0.0, 1.0),
                )
            };
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let a = beam((cx - x).abs(), 160.0, pair[0]);
                let b = beam((cy - y).abs(), 100.0, pair[1]);
                c.put(x, y, normalized_screen(a, b).map(|v| byte(v.round())));
            }
        }),
        _ => return None,
    })
}
