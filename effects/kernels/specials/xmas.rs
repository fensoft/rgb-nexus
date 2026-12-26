#[derive(Default)]
struct Kernel {
    phase: f64,
    flakes: Vec<[f64; 5]>,
}

fn dot(c: &mut Canvas, x: f64, y: f64, r: f64, color: &str) {
    c.begin();
    c.arc(x, y, r, 0., 6.283);
    c.fill(color);
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.flakes = (0..120)
            .map(|_| {
                [
                    h.random() * 320.,
                    h.random() * 200.,
                    h.random() * 6.28,
                    1. + h.random() * 2.,
                    0.5 + h.random(),
                ]
            })
            .collect();
        self.draw(c, h);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let mode = h.text("mode");
        let speed = h.num("speed");
        let stripes = h.num("stripes");
        let extra = h.flag("accentBulbs");
        let amount = h.num("sparkleAmount");
        let (red, green, accent) = (
            h.text("redColor"),
            h.text("greenColor"),
            h.text("accentColor"),
        );
        self.phase += 0.02 * speed * if h.flag("reverse") { -1. } else { 1. };
        let t = self.phase;
        c.alpha = 1.;
        c.fill_rect(0., 0., 320., 200., "black");
        match mode {
            "Alternating Bulbs" => {
                let cols = (stripes * 2.).max(4.);
                let size = 320. / cols;
                for i in 0..cols.ceil() as usize {
                    let phase = ((t.abs() * 1.2).floor() + i as f64) % 2.;
                    c.alpha = 0.3 + 0.7 * (0.55 + 0.45 * (t * 6. + i as f64).sin());
                    let col = if extra && i % 5 == 4 {
                        accent
                    } else if phase != 0. {
                        green
                    } else {
                        red
                    };
                    c.fill_rect(i as f64 * size, 0., size, 200., col);
                }
            }
            "Twinkle Tree" => {
                c.fill_rect(0., 0., 320., 200., green);
                for i in 0..55 {
                    let j = i as f64;
                    let col = if (t * 3. + j * 1.7).sin() <= 0. {
                        "#003300"
                    } else if extra && i % 5 == 0 {
                        accent
                    } else {
                        red
                    };
                    dot(c, j * 97.3 % 320., j * 53.7 % 200., 10., col);
                }
            }
            "Chase Lights" => {
                let cols = (stripes * 2.).max(6.);
                let step = 320. / cols;
                c.fill_rect(0., 0., 320., 200., "#050505");
                for row in 0..5 {
                    for i in 0..=cols.ceil() as usize {
                        let m = (i as i64 - (t * 2.).floor() as i64 + row).rem_euclid(4);
                        let col = if extra && m == 3 {
                            accent
                        } else if m % 2 == 0 {
                            red
                        } else {
                            green
                        };
                        dot(
                            c,
                            i as f64 * step + (row % 2) as f64 * step / 2.,
                            (row as f64 + 0.5) * 40.,
                            step * 0.45,
                            col,
                        );
                    }
                }
            }
            _ => {
                let angle = h.num("angle") * std::f64::consts::PI / 180.;
                let hard = h.flag("hardEdges");
                let pick = |v: f64| (v.sin() * if hard { 4. } else { 1.1 } + 0.5).clamp(0., 1.);
                let (a, b) = (hex(red), hex(green));
                let s = stripes * 3.14159 / 320. * 2.;
                for row in 0..50 {
                    for col in 0..80 {
                        let (x, y) = (col as f64 * 4., row as f64 * 4.);
                        let p = match mode {
                            "Candy Cane" => {
                                pick((x * angle.cos() + y * angle.sin()) * 1.28 * s - t * 3.)
                            }
                            "Wreath Spin" => {
                                pick((y - 100.).atan2(x - 160.) * (stripes / 2.).max(1.) - t * 2.)
                            }
                            "Plaid" => f64::from(
                                (pick(x * s - t * 2.) > 0.5) == (pick(y * s * 1.6 + t * 2.) > 0.5),
                            ),
                            "Ribbon Wave" => pick(
                                (y + (x / 320. * 6.283 * 1.5 + t * 2.).sin() * 25.)
                                    * (stripes * 3.14159 / 200.)
                                    * 2.
                                    - t * 2.,
                            ),
                            "Snowfall" => {
                                pick((x + y * 0.6) * (2. * 3.14159 / 320.) * 1.2 - t * 0.6)
                            }
                            _ => continue,
                        };
                        if hard || mode == "Plaid" {
                            c.fill_rect(x, y, 4., 4., if p > 0.5 { green } else { red });
                        } else {
                            let [r, g, b] = [0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * p).round());
                            c.fill_rect(x, y, 4., 4., &rgb(r, g, b));
                        }
                    }
                }
                if mode == "Plaid" && extra {
                    c.alpha = 0.5;
                    for i in 0..stripes.ceil() as usize {
                        c.fill_rect(
                            ((i as f64 * 320. / stripes + t * 40.) % 320. + 320.) % 320.,
                            0.,
                            2.,
                            200.,
                            accent,
                        );
                    }
                }
            }
        }
        let snow = mode == "Snowfall";
        if snow || h.flag("sparkle") {
            let n = if snow {
                120. * (amount / 60.).max(0.2)
            } else {
                120. * amount / 100.
            };
            for [x, y, phase, r, v] in self.flakes.iter_mut().take(n.round() as usize) {
                if snow {
                    *y += *v * (0.5 + speed * 0.4);
                    *x += (t + *phase).sin() * 0.4;
                    if *y > 205. {
                        *y = -5.;
                        *x = h.random() * 320.;
                    }
                    c.alpha = 0.95;
                } else {
                    *y += 0.12 * speed.abs();
                    if *y > 200. {
                        *y = 0.;
                        *x = h.random() * 320.;
                    }
                    c.alpha = (t.abs() * 4. + *phase).sin().max(0.) * 0.9;
                }
                dot(c, *x, *y, *r * if snow { 2.5 } else { 2. }, accent);
            }
        }
        let brightness = h.num("brightness") / 100.;
        if brightness < 1. {
            c.alpha = 1. - brightness;
            c.fill_rect(0., 0., 320., 200., "black");
        }
        c.alpha = 1.;
    }
}
