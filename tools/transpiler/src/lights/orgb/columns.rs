pub(super) fn lower(key: &str) -> Option<super::Parts> {
    Some(match key {
        // Rainbow wave
        "9483a3f2" => kernel!({
            self.phase = (self.phase + speed * dt * 10.0) % 360.0;
            let f = n("frequency") * 0.1;
            let mut columns = [None; 320];
            for &[x, y] in h.points {
                let color = columns[x as usize].get_or_insert_with(|| {
                    hex(&hsl((self.phase + x as f64 * f) % 360.0, 100.0, 50.0)).map(byte)
                });
                c.put(x.into(), y.into(), *color);
            }
        }),
        // Marquee
        "4aa8581a" => kernel!(|hue: f64| {
            self.phase += speed * dt;
            let spacing = n("spacing").max(1.0);
            let on = if random {
                self.hue = (self.hue + speed * dt * 2.0) % 360.0;
                hex(&hsl(self.hue, 100.0, 50.0)).map(byte)
            } else {
                hex(h.text("user_color")).map(byte)
            };
            for &[x, y] in h.points {
                let x = x as f64;
                let lit = (x + self.phase.floor()).rem_euclid(spacing) == 0.0;
                c.put(x, y.into(), if lit { on } else { [0; 3] });
            }
        }),
        // Custom marquee
        "c99b258f" => kernel!({
            self.phase += speed * dt;
            let list = colors(h, 8);
            for &[x, y] in h.points {
                let idx = (x as usize + self.phase.floor() as usize) % list.len();
                c.put(x.into(), y.into(), list[idx].map(byte));
            }
        }),
        // Spectrum cycling: the two published scripts differ by a factor of ten.
        "8e963b38" => kernel!({
            self.phase = (self.phase + speed * dt) % 360.0;
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &hsl(self.phase, n("saturation"), 50.0),
            );
        }),
        "24aeac9a" => kernel!({
            self.phase = (self.phase + speed * dt * 10.0) % 360.0;
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &hsl(self.phase, n("saturation"), 50.0),
            );
        }),
        // Sequence
        "4359c65f" => kernel!({
            let mut list = colors(h, 8);
            list.retain(|a| *a != [0.0; 3]);
            if list.is_empty() {
                list.push([0.0; 3]);
            }
            self.phase = (self.phase + speed / 10.0 * dt) % list.len() as f64;
            let i = self.phase as usize;
            let fade = n("fade_time").clamp(1.0, 100.0) / 100.0;
            let t = if fade < 1.0 {
                (self.phase.fract() - (1.0 - fade)) / fade
            } else {
                0.0
            };
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &css(mix(list[i], list[(i + 1) % list.len()], t)),
            );
        }),
        // Breathing
        "cc15f6e2" => kernel!(|index: usize, hue: Option<[f64; 3]>| {
            if self.hue.is_none() {
                self.phase = PI;
            }
            self.phase += speed / 100.0 * dt * 2.0;
            if self.phase >= PI {
                self.phase %= PI;
                self.hue = Some(if random {
                    [h.random(), 1.0, 0.5]
                } else {
                    let list = ["color1", "color2", "color3", "color4"].map(|k| h.text(k));
                    let list: Vec<_> = list.into_iter().filter(|v| !v.is_empty()).collect();
                    let active = list.get(self.index).copied().unwrap_or("#ff0000");
                    self.index = (self.index + 1) % list.len().max(1);
                    hue_space(active, true)
                });
            }
            let [hue, s, _] = self.hue.unwrap_or([0.0, 1.0, 0.5]);
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &hsl(hue * 360.0, s * 100.0, self.phase.sin().powi(3) * 50.0),
            );
        }),
        // Breathing circle
        "2aa7cd8f" => kernel!(|falling: bool, previous: f64, color: Option<[f64; 3]>| {
            self.phase += speed / 100.0 * dt * 5.0;
            let p = 0.35 * (1.0 + self.phase.sin());
            let growing = p > self.previous;
            if self.color.is_none() || growing && self.falling {
                self.color = Some(if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                });
            }
            self.falling = !growing;
            self.previous = p;
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
            c.width = (n("thickness") / 10.0 * 10.0).max(1.0);
            c.begin();
            c.arc(
                160.0,
                100.0,
                (p * 100.0 * 1.4 - c.width / 2.0).max(0.0),
                0.0,
                TAU,
            );
            c.stroke(&css(self.color.unwrap()));
        }),
        // Clock
        "b5c27219" => kernel!({
            let (hour, period) = if h.text("clock_mode") == "12-hour" {
                (
                    if h.hour % 12.0 == 0.0 {
                        12.0
                    } else {
                        h.hour % 12.0
                    },
                    12.0,
                )
            } else {
                (h.hour, 24.0)
            };
            let s = h.second + h.ms / 1000.0;
            let m = h.minute + s / 60.0;
            let pos = [
                319.0 * (hour + m / 60.0) / period,
                319.0 * m / 60.0,
                319.0 * s / 60.0,
            ];
            let colors = ["hours_color", "minutes_color", "seconds_color"].map(|k| hex(h.text(k)));
            for &[x, y] in h.points {
                let x = x as f64;
                let mut color = [0.0_f64; 3];
                for (p, hand) in pos.into_iter().zip(colors) {
                    let t = 1.0 - (x - p).abs();
                    for i in 0..3 {
                        color[i] = color[i].max(hand[i] * t);
                    }
                }
                c.put(x, y.into(), color.map(|v| byte(v.round())));
            }
        }),
        // Policing
        "0866ea40" => kernel!(|color: Option<[f64; 3]>| {
            let forward = self.phase < 0.5;
            self.phase = (self.phase + speed / 50.0 * dt) % 1.0;
            let flash = forward != (self.phase < 0.5);
            let choose = || {
                if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                }
            };
            let color = self.color.get_or_insert_with(choose);
            if flash {
                *color = choose();
                c.fill_rect(0.0, 0.0, 320.0, 200.0, &css(*color));
            } else {
                let center = self.phase.min(1.0 - self.phase) * 2.0 * 319.0;
                let half = (n("width") / 100.0 * 320.0).max(1.0) / 2.0;
                for &[x, y] in h.points {
                    let x = x as f64;
                    let k = (1.0 - (x - center).abs() / half).max(0.0);
                    c.put(x, y.into(), color.map(|v| byte((v * (k * k)).round())));
                }
            }
        }),
        // Visor
        "b94cb26c" => kernel!(|pair: Option<[[f64; 3]; 2]>| {
            let pair = self.pair.get_or_insert_with(|| {
                ["color1", "color2"].map(|k| {
                    if random {
                        random_rgb(h)
                    } else {
                        hex(h.text(k))
                    }
                })
            });
            let prev = self.phase.floor();
            self.phase += 0.1 * speed * dt;
            let forward = self.phase.floor() % 2.0 == 0.0;
            if prev != self.phase.floor() && random {
                pair[forward as usize] = random_rgb(h);
            }
            let pos = if forward {
                self.phase.fract()
            } else {
                1.0 - self.phase.fract()
            };
            let [a, b] = pair.map(|col| col.map(|v| byte(v.round())));
            for &[x, y] in h.points {
                let x = x as f64;
                c.put(x, y.into(), if x / 320.0 <= pos { a } else { b });
            }
        }),
        // Swap
        "9713d3e7" => kernel!(|pair: Option<[[f64; 3]; 4]>, forward: bool| {
            self.phase += speed / 10.0 * dt;
            let forward = self.phase.floor() % 2.0 == 0.0;
            let p = self.phase.fract();
            let mut pair = if random {
                let colors = self
                    .pair
                    .get_or_insert_with(|| std::array::from_fn(|_| random_rgb(h)));
                if self.forward != forward {
                    *colors = [colors[1], random_rgb(h), colors[3], random_rgb(h)];
                }
                [mix(colors[0], colors[1], p), mix(colors[2], colors[3], p)]
            } else {
                ["color1", "color2"].map(|k| hex(h.text(k)))
            };
            self.forward = forward;
            if !forward {
                pair.swap(0, 1);
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                c.put(
                    x,
                    y,
                    mix(pair[0], pair[1], (x / 319.0 - p + 0.02) / 0.04).map(|v| byte(v.round())),
                );
            }
        }),
        _ => return None,
    })
}
