pub(super) fn lower(key: &str) -> Option<super::Parts> {
    Some(match key {
        // Custom gradient wave
        "1ecf8bb2" => kernel!(|ramp: Vec<[u8; 3]>| {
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
        }),
        // Hypnotoad. The script does not prime the gradient for a static custom
        // palette: only an in-place property change would initialize it.
        "a16bd610" => kernel!({
            let rate = n("animation_speed");
            self.phase += 0.1 * (rate / 10.0) * dt * 60.0;
            let cx = 320.0 * (n("center_x") / 100.0);
            let cy = 200.0 * (n("center_y") / 100.0);
            let wave = 0.1
                * rate
                * if h.text("animation_direction") == "To the Inside" {
                    1.0
                } else {
                    -1.0
                };
            let dir = if h.text("color_rotation_direction") == "Clockwise" {
                -1.0
            } else {
                1.0
            };
            let rot = 0.1 * n("color_rotation_speed") * dir;
            let fade = (11.0 - n("thickness")).max(1.0);
            let spacing = n("spacing").max(1.0);
            let rainbow = h.text("color_mode") == "Rainbow";
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let (dx, dy) = (x - cx, y - cy);
                let r = (dx * dx + dy * dy).sqrt();
                let brightness = (((wave * r / spacing + self.phase).cos() + 1.0) * 0.5).powf(fade);
                let col = if rainbow && brightness > 0.001 {
                    let hue =
                        (dy.atan2(dx) * 180.0 / PI * dir + r * 0.5 + self.phase * rot) % 360.0;
                    angle_rgb(
                        (hue + 360.0) % 360.0 / 360.0,
                        1.0,
                        brightness * 50.0 / 100.0,
                    )
                    .map(byte)
                } else {
                    [0; 3]
                };
                c.put(x, y, col);
            }
        }),
        // Noise map
        "30b98046" => kernel!(|permutation: Vec<usize>, ramp: Vec<[u8; 3]>| {
            let mode = h.text("colors_mode");
            if self.permutation.is_empty() {
                self.permutation = (0..256).collect();
                for i in (1..256).rev() {
                    self.permutation
                        .swap(i, (h.random() * (i + 1) as f64) as usize);
                }
                if mode == "Custom Gradient" {
                    let [a, b, c, d] = ["color1", "color2", "color3", "color4"].map(|k| h.text(k));
                    self.ramp = sample_ramp(&[(0.0, a), (1.0 / 3.0, b), (2.0 / 3.0, c), (1.0, d)]);
                }
            }
            self.phase += speed / 50.0 * dt;
            let motion = n("motion_speed") / 10.0 * self.phase;
            let (dx, dy) = match h.text("motion") {
                "Up" => (0.0, motion),
                "Down" => (0.0, -motion),
                "Left" => (motion, 0.0),
                "Right" => (-motion, 0.0),
                _ => (0.0, 0.0),
            };
            let [freq, amp, lac, persistence] =
                ["frequency", "amplitude", "lacunarity", "persistence"].map(|k| n(k) / 10000.0);
            let octaves = n("octaves").max(1.0).ceil() as usize;
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let coord = [x / 50.0 + dx, y / 50.0 + dy, self.phase];
                let (mut value, mut f, mut a) = (0.0, freq, amp);
                for _ in 0..octaves {
                    value += simplex(&self.permutation, coord.map(|v| v * f)) * a;
                    f *= lac;
                    a *= persistence;
                }
                let t = ((1.0 + value) * 0.5).clamp(0.0, 1.0);
                let col = match mode {
                    "Custom Gradient" => self.ramp[((t * 256.0) as usize).min(255)],
                    "Rainbow" => angle_rgb(360.0 * t / 360.0, 1.0, 0.5).map(byte),
                    "Inverse Rainbow" => angle_rgb((360.0 - 360.0 * t) / 360.0, 1.0, 0.5).map(byte),
                    _ => [0; 3],
                };
                c.put(x, y, col);
            }
        }),
        // Random spin
        "a5587836" => kernel!(|ramp: Vec<[u8; 3]>,
                               spinning: bool,
                               next: f64,
                               offset: f64,
                               rate: f64| {
            if self.ramp.is_empty() {
                let (a, b) = (h.text("color1"), h.text("color2"));
                self.ramp = sample_ramp(&[
                    (0.0, a),
                    (0.15, a),
                    (0.25, b),
                    (0.35, a),
                    (0.5, a),
                    (0.65, a),
                    (0.75, b),
                    (0.85, a),
                    (1.0, a),
                ]);
            }
            self.phase += 0.01 * speed * dt;
            if self.next < self.phase {
                self.spinning = !self.spinning;
                self.next = self.phase + (1.0 + h.random() * if self.spinning { 2.5 } else { 0.5 });
                self.rate = (h.random() * 4.0 + 1.0) * if h.random() < 0.5 { -1.0 } else { 1.0 };
            }
            if self.spinning {
                self.offset += self.rate * 0.01 * speed * dt;
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = ((x / 320.0 + self.offset) % 1.0 + 1.0) % 1.0;
                c.put(x, y, self.ramp[(t * 256.0) as usize]);
            }
        }),
        // Sunrise
        "10366cdc" => kernel!({
            let once = h.flag("run_once");
            self.phase += speed / 10.0 * dt;
            let p = if once {
                self.phase.min(1.0)
            } else {
                0.5 * (1.0 + self.phase.sin())
            };
            let a = (n("intensity") / 100.0 * p.powf(0.1 * n("intensity_speed"))).min(1.0);
            let b = (a + (1.0 - a) * 0.5).min(1.0);
            let ramp = sample_ramp(&[
                (0.0, h.text("color1")),
                (a, h.text("color2")),
                (b, h.text("color3")),
                (1.0, h.text("color4")),
            ]);
            let r = (n("radius") / 100.0 * 320.0 * p.powf(n("grow_speed") / 10.0)).max(1.0);
            let offset = if h.flag("motion") && !once {
                100.0 * self.phase.sin()
            } else {
                0.0
            };
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = ((x - 160.0).powi(2) + (y - 100.0 - offset).powi(2)).sqrt() / r;
                c.put(x, y, ramp[((t * 256.0) as usize).min(255)]);
            }
        }),
        _ => return None,
    })
}
