//! When the compatibility host optimizes an initialization loop into an
//! iteration over LED indices, push() still builds a packed array. An effect
//! indexing that array by ordinal then writes the first N image pixels, not
//! the original N sites. Preserve these semantics (including per-frame resets).
pub(super) fn lower(key: &str) -> Option<super::Parts> {
    Some(match key {
        "ed3aeab2" => kernel!(|flowers: Vec<(f64, f64)>, started: bool| {
            let count = h.points.len();
            let spawn = || (h.random() * 360.0, h.random() + 1.0);
            if !self.started {
                self.flowers.resize_with(count, spawn);
                self.started = true;
            }
            if self.flowers.len() != 64000 {
                self.flowers.clear();
                self.flowers.resize_with(count, spawn);
            }
            let change = speed / 10.0 * dt;
            let sat = n("saturation") / 2.55;
            for (hue, rate) in &mut self.flowers {
                *hue = (*hue + change * *rate) % 360.0;
            }
            for &[x, y] in h.points {
                let i = y as usize * 320 + x as usize;
                let rgb = self
                    .flowers
                    .get(i)
                    .map_or([0; 3], |&(angle, _)| hsl_digits(angle, sat, 50.0));
                c.put(x.into(), y.into(), rgb);
            }
        }),
        // Lightning
        "63fcb947" => kernel!(|strikes: Vec<[f64; 3]>| {
            let whole = h.text("lightning_mode") == "Whole Zone";
            let count = h.points.len();
            if self.strikes.len() != 64000 {
                self.strikes.clear();
                self.strikes.resize(count, [0.0; 3]);
            }
            let [hue, sat, _] = hue_space(h.text("user_color"), true);
            let chance = speed / 100.0 * dt * 10.0 * if whole { 1.0 } else { 0.1 };
            let fade = 0.5_f64.powf(dt * (n("decay") / 2.0));
            for state in self.strikes.iter_mut().take(if whole { 1 } else { count }) {
                if state[2] <= 1.0 && h.random() < chance {
                    *state = if random {
                        [h.random(), 1.0, 100.0]
                    } else {
                        [hue, sat, 100.0]
                    };
                } else {
                    state[2] *= fade;
                }
            }
            for &[x, y] in h.points {
                let i = if whole {
                    0
                } else {
                    y as usize * 320 + x as usize
                };
                let [hue, s, l] = self.strikes.get(i).copied().unwrap_or_default();
                c.put(x.into(), y.into(), angle_rgb(hue, s, l / 100.0).map(byte));
            }
        }),
        // Sparkle fade: random schedules are generated for the complete image,
        // not only for the sites currently sampled by the host.
        "3f7c1e96" => kernel!(
            |stage: u8, color: Option<[f64; 3]>, fades: Vec<(f64, f64)>| {
                let choose = || {
                    if random {
                        random_rgb(h)
                    } else {
                        hex(h.text("user_color"))
                    }
                };
                let color = self.color.get_or_insert_with(choose);
                let fade_in = n("fade_in_time").max(1.0);
                let fade_out = n("fade_out_time").max(1.0);
                self.phase += dt * 1000.0;
                match self.stage {
                    0 if self.phase >= n("off_time") => {
                        self.phase = 0.0;
                        self.stage = 1;
                        *color = choose();
                    }
                    1 if self.phase >= fade_in => {
                        self.phase = 0.0;
                        self.stage = 2;
                    }
                    2 if self.phase >= 500.0 => {
                        self.phase = 0.0;
                        self.stage = 3;
                        self.fades.clear();
                        self.fades.resize_with(64000, || {
                            (
                                now + h.random() * fade_out * 0.5,
                                h.random() * fade_out * 0.5 + fade_out * 0.5,
                            )
                        });
                    }
                    3 => {
                        let max = color[0].max(color[1]).max(color[2]);
                        if self.fades.iter().all(|&(start, dur)| {
                            max * (1.0 - ((now - start) / dur).clamp(0.0, 1.0)) <= 1.0
                        }) {
                            self.stage = 0;
                            self.phase = 0.0;
                        }
                    }
                    _ => {}
                }
                if self.stage == 3 {
                    for (i, &(start, dur)) in self.fades.iter().enumerate() {
                        let t = 1.0 - ((now - start) / dur).clamp(0.0, 1.0);
                        let mut rgb = color.map(|v| v * t);
                        if rgb.iter().all(|&v| v <= 1.0) {
                            rgb = [0.0; 3];
                        }
                        c.put(
                            (i % 320) as f64,
                            (i / 320) as f64,
                            rgb.map(|v| byte(v.round())),
                        );
                    }
                } else {
                    let t = match self.stage {
                        0 => 0.0,
                        1 => self.phase / fade_in,
                        _ => 1.0,
                    };
                    c.fill_rect(0.0, 0.0, 320.0, 200.0, &css(color.map(|v| v * t)));
                }
            }
        ),
        // Starry night
        "54d2cbdb" => {
            kernel!(|stars: Vec<(u8, usize, [f64; 3], f64, f64)>,
                     occupied: Vec<bool>,
                     active: usize| {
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
            })
        }
        _ => return None,
    })
}
