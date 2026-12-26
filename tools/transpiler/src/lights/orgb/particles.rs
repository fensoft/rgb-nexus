pub(super) fn lower(key: &str) -> Option<super::Parts> {
    Some(match key {
        // Bouncing ball: the script spawns once at load and again at the first
        // settings comparison, preserving the original horizontal direction.
        "ab182a10" => kernel!(|started: bool, x: f64, y: f64, vx: f64, vy: f64| {
            let g = n("gravity");
            let gravity = if g <= 10.0 {
                g
            } else {
                10.0 + 1.07_f64.powf(g)
            } * 20.0;
            let drop = n("drop_height_percent") / 100.0 * 199.0;
            if !self.started {
                self.started = true;
                for _ in 0..2 {
                    if self.vx == 0.0 {
                        self.vx =
                            n("horizontal_velocity") * if h.random() > 0.5 { 1.0 } else { -1.0 };
                    }
                    self.x = h.random() * 319.0;
                }
                self.y = 199.0 - drop;
            }
            let step = dt * 20.0;
            self.x += self.vx * step;
            if !(0.0..319.0).contains(&self.x) {
                self.x = self.x.clamp(0.0, 319.0);
                self.vx *= -1.0;
            }
            self.vy += gravity * step;
            self.y += self.vy * step;
            if self.y >= 199.0 {
                self.y = 199.0;
                self.vy = -(2.0 * gravity * drop).sqrt();
            }
            self.phase = (self.phase + n("spectrum_velocity") * dt * 20.0) % 360.0;
            let r = n("ball_radius");
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
            for y in (self.y - r).floor().max(0.0) as i32..(self.y + r).ceil().min(200.0) as i32 {
                for x in (self.x - r).floor().max(0.0) as i32..(self.x + r).ceil().min(320.0) as i32
                {
                    let [x, y] = [x, y].map(f64::from);
                    let d = ((x - self.x).powi(2) + (y - self.y).powi(2)).sqrt();
                    if d <= r {
                        c.put(
                            x,
                            y,
                            angle_rgb(self.phase / 360.0, 1.0, (1.0 - d / r) * 0.5).map(byte),
                        );
                    }
                }
            }
        }),
        // Motion points
        "2eb1348d" => kernel!(|dots: Vec<([f64; 2], usize, f64, [f64; 3])>| {
            let palette = colors(h, 2);
            let spawn = || {
                let rate = h.random() * 0.5 + 0.75;
                let color = if random {
                    random_rgb(h)
                } else {
                    palette[(h.random() * palette.len() as f64) as usize]
                };
                let dir = (h.random() * 4.0) as usize;
                let mut pos = [h.random(); 2];
                pos[dir / 2] = if dir % 2 == 0 { 1.05 } else { -0.05 };
                (pos, dir, rate, color)
            };
            self.dots
                .resize_with(n("number_of_points").ceil() as usize, spawn);
            let step = 0.005 * (speed / 10.0) * dt * 60.0;
            let r = n("point_size").max(1.0);
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
            for dot in &mut self.dots {
                dot.0[dot.1 / 2] += step * dot.2 * if dot.1 % 2 == 0 { -1.0 } else { 1.0 };
                if dot.0.iter().any(|v| !(-0.1..=1.1).contains(v)) {
                    *dot = spawn();
                }
                let (cx, cy) = (dot.0[0] * 320.0, dot.0[1] * 200.0);
                for y in (cy - r).floor().max(0.0) as i32..(cy + r).ceil().min(200.0) as i32 {
                    for x in (cx - r).floor().max(0.0) as i32..(cx + r).ceil().min(320.0) as i32 {
                        let [x, y] = [x, y].map(f64::from);
                        let d = ((cx - (x + 0.5)).powi(2) + (cy - (y + 0.5)).powi(2)).sqrt();
                        if d <= r {
                            let t = (1.0 - d / r).powi(2);
                            let old = c.get(x, y);
                            c.put(
                                x,
                                y,
                                std::array::from_fn(|i| {
                                    old[i].saturating_add(byte((dot.3[i] * t).round()))
                                }),
                            );
                        }
                    }
                }
            }
        }),
        // Rain
        "7762133f" => kernel!(|drops: Vec<(f64, f64, f64, [f64; 3])>| {
            let count = n("number_of_drops");
            let length = n("drop_length").max(1.0);
            let width = n("drop_width").max(1.0);
            for (p, _, rate, _) in &mut self.drops {
                *p += 0.5 * *rate * (speed / 10.0) * dt * 60.0;
            }
            self.drops.retain(|d| d.0 - length <= 200.0);
            let existing = self.drops.len() as f64;
            if existing < count && h.random() < 0.1 + 0.4 * (1.0 - existing / count) {
                let palette = colors(h, 5);
                let col = if random {
                    random_rgb(h)
                } else {
                    palette[(h.random() * palette.len() as f64) as usize]
                };
                self.drops.push((
                    0.0,
                    (h.random() * (321.0 - width)).floor(),
                    h.random() * 3.0 + 1.0,
                    col,
                ));
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let mut out = [0; 3];
                for &(p, left, rate, col) in self.drops.iter().rev() {
                    let d = p - y;
                    let trail = (rate - 1.0) / 3.0 * length * 2.0;
                    if x >= left && x < left + width && d >= 0.0 && d <= length + trail {
                        let t = if d < 1.0 {
                            d
                        } else if d <= length {
                            1.0
                        } else {
                            (1.0 - (d - length) / trail).powi(2)
                        };
                        out = col.map(|v| byte((v * t).round()));
                        break;
                    }
                }
                c.put(x, y, out);
            }
        }),
        // Fill
        "4dfa8682" => kernel!(|color: Option<[f64; 3]>| {
            let select = || {
                if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                }
            };
            let active = self.color.get_or_insert_with(select);
            let old = self.phase;
            self.phase = (self.phase + speed / 10.0 * dt * 2.0) % 2.0;
            if self.phase < old {
                *active = select();
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = if self.phase < 1.0 {
                    (self.phase * 320.0 - x).clamp(0.0, 1.0)
                } else {
                    1.0 - self.phase.fract()
                };
                c.put(x, y, active.map(|v| byte((v * t).round())));
            }
        }),
        // Random marquee
        "feb0f6e9" => kernel!(|params: Option<(f64, f64, f64, [u8; 3])>| {
            let choose = || {
                let speed = h.random() + 0.5;
                let rate = h.random() + 0.5;
                let signed = if h.random() < 0.5 { -speed } else { speed };
                let period = 2.0 * (1.0 + (h.random() * 3.0).floor());
                let color = if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                };
                (signed, rate, period, color.map(|v| byte(v.round())))
            };
            let params = self.params.get_or_insert_with(choose);
            let old = self.phase.floor();
            self.phase += 0.05 * (speed / 10.0) * params.1 * dt * 60.0;
            if old != self.phase.floor() {
                *params = choose();
            }
            let offset = (20.0 * self.phase * params.0).floor();
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                c.put(
                    x,
                    y,
                    if (x + offset) % params.2 == 0.0 {
                        params.3
                    } else {
                        [0; 3]
                    },
                );
            }
        }),
        // Stack
        "86d723b8" => kernel!(|wall: f64, color: Option<[f64; 3]>| {
            let horizontal = h.text("direction") == "Horizontal";
            let size = if horizontal { 320.0 } else { 200.0 };
            let choose = || {
                if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                }
            };
            if self.color.is_none() {
                self.wall = size;
            }
            let col = self.color.get_or_insert_with(choose);
            self.phase += speed / 50.0 * dt;
            if self.phase >= 1.0 {
                self.wall -= self.phase.floor();
                self.phase %= 1.0;
                if self.wall <= 0.0 {
                    self.wall = size;
                    self.phase = 0.0;
                }
                if random {
                    *col = choose();
                }
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let i = if horizontal { x } else { y };
                let d = self.wall - self.phase - i;
                let f = if i >= self.wall {
                    1.0
                } else if d.abs() >= 1.0 {
                    0.0
                } else if d > 0.0 {
                    d
                } else {
                    1.0 + d
                };
                c.put(x, y, col.map(|v| byte((v * f).round())));
            }
        }),
        // Rotating beam. Its HSV converter takes turns but receives degrees.
        "48be670e" => kernel!(|pair: Option<[[f64; 3]; 2]>| {
            let pair = self.pair.get_or_insert_with(|| {
                ["color1", "color2"].map(|k| {
                    if random {
                        [h.random(), 1.0, 1.0]
                    } else {
                        hue_space(h.text(k), false)
                    }
                })
            });
            self.phase += speed / 50.0 * dt * PI;
            if random {
                pair[0][0] = (pair[0][0] + 0.001 * speed * dt) % 1.0;
                pair[1][0] = (pair[1][0] + 0.001 * speed * dt * 1.3) % 1.0;
            }
            let mode = h.text("mode");
            let t = self.phase;
            let s = 0.5 * (1.0 + t.sin());
            let swing = PI / 2.0 * t.sin();
            let [x1, y1, x2, y2] = match mode {
                "Pendulum" => [0.5, 0.0, 0.5 + swing.sin() * 0.5, swing.cos()],
                "Wipers" => [0.5, 1.0, 0.5 - swing.sin() * 0.5, 1.0 - swing.cos()],
                "Swing H" => [0.0, s, 1.0, 1.0 - s],
                "Swing V" => [s, 0.0, 1.0 - s, 1.0],
                _ => {
                    let angle = if mode == "Clockwise" { t } else { -t };
                    let a = 0.5 + 0.5 * angle.cos();
                    let b = 0.5 + 0.5 * angle.sin();
                    [a, b, 1.0 - a, 1.0 - b]
                }
            };
            let (x1, y1) = (x1 * 319.0, y1 * 199.0);
            let (dx, dy) = (x2 * 319.0 - x1, y2 * 199.0 - y1);
            let len = dx * dx + dy * dy;
            let width = n("thickness") / 100.0 * 100.0;
            let falloff = 0.95_f64.powf(n("glow") / 5.0);
            let [[ha, sa, va], [hb, sb, vb]] = *pair;
            let bg = hsv_rgb(hb * 360.0, sb, vb);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = if len == 0.0 {
                    0.0
                } else {
                    (((x - x1) * dx + (y - y1) * dy) / len).clamp(0.0, 1.0)
                };
                let dist = ((x - (x1 + t * dx)).powi(2) + (y - (y1 + t * dy)).powi(2)).sqrt();
                let k = if dist <= width {
                    1.0 - dist / (width + 1.0)
                } else {
                    falloff.powf(dist - width)
                };
                c.put(
                    x,
                    y,
                    mix(bg, hsv_rgb(ha * 360.0, sa, va * k), k).map(|v| byte(v.round())),
                );
            }
        }),
        _ => return None,
    })
}
