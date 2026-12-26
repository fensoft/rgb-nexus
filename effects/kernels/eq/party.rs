use std::f64::consts::{PI, TAU};
const DENSE: bool = true;
type Color = [f64; 3];

#[derive(Default, Clone)]
struct Kernel {
    permutation: Vec<usize>,
    last: f64,
    motion: f64,
    phase: f64,
    angle: f64,
    progress: f64,
    effects: Vec<u8>,
    next: usize,
    effect: u8,
    age: f64,
}
fn seeded(x: f64) -> f64 {
    let r = x.sin() * 43758.5453;
    r - r.floor()
}
fn wave(name: &str, y: f64, phase: f64, a: Color, b: Color) -> Color {
    let t = 0.5 * (1. + (y * 2. + phase).sin());
    let three = |a, b, c| {
        if t < 0.5 {
            mix(a, b, t * 2.)
        } else {
            mix(b, c, (t - 0.5) * 2.)
        }
    };
    let four = |a, b, c, d| {
        if t < 0.33 {
            mix(a, b, t / 0.33)
        } else if t < 0.66 {
            mix(b, c, (t - 0.33) / 0.33)
        } else {
            mix(c, d, (t - 0.66) / 0.34)
        }
    };
    let red = [255., 0., 0.];
    let green = [0., 255., 0.];
    let blue = [0., 0., 255.];
    let cyan = [0., 255., 255.];
    let yellow = [255., 255., 0.];
    let pink = [255., 0., 255.];
    match name {
        "Classic Rainbow" => hsv_rgb(t, 1., 1.),
        "Party" => {
            [red, green, blue, yellow, cyan, pink][(((y * 6. + phase) % 6. + 6.) % 6.) as usize]
        }
        "Cloud" => three([0., 0., 30.], [0., 100., 255.], [255.; 3]),
        "Sunset" => four([40., 0., 70.], red, [255., 165., 0.], yellow),
        "BPM" => four(red, yellow, green, cyan),
        "Heat" => three([0.; 3], red, yellow),
        "Lava" => three([0.; 3], [200., 40., 0.], [255., 165., 0.]),
        "Ocean" => three(blue, [0., 100., 255.], [0., 255., 100.]),
        "Two-Color" => mix(a, b, t),
        "Synthwave" => three(pink, cyan, [255., 105., 180.]),
        "Forest" => three([139., 69., 19.], [0., 100., 0.], [144., 238., 144.]),
        "Monochrome" => mix([0.; 3], [255.; 3], t),
        _ => hsv_rgb((y + phase * 0.1) % 1., 1., 1.),
    }
    .map(f64::round)
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.age = 1.;
        self.permutation = (0..256).collect();
        for i in (1..=255).rev() {
            self.permutation
                .swap(i, (h.random() * (i + 1) as f64) as usize);
        }
        if h.flag("enable_horizontal_bars") {
            self.effects.extend([0, 1]);
        }
        if h.flag("enable_vertical_bars") {
            self.effects.extend([2, 3]);
        }
        for (key, effect) in [
            ("enable_shockwave", 6),
            ("enable_blink", 5),
            ("enable_glitch", 7),
        ] {
            if h.flag(key) {
                self.effects.push(effect)
            }
        }
        match h.text("noise_mode") {
            "Normal" => self.effects.push(4),
            "Psychedelic" => self.effects.push(8),
            _ => {}
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let mut dt = (h.time - self.last) / 1000.;
        self.last = h.time;
        if dt == 0. {
            dt = 1. / 60.;
        }
        let speed = h.num("speed");
        self.angle += h.num("rotation_speed") / 100. * 90. * dt;
        self.progress += 0.1 * speed * dt;
        let freq = h.audio().freq.map(|x| x as i32 as i8 as f64);
        let motion = (h.num("motion_zone_stop") as usize).min(200);
        let color = (h.num("color_zone_stop") as usize).min(200);
        let shift = |start: usize, end: usize, step: f64| {
            (start..end.min(199))
                .find(|&i| freq[i] > freq[i + 1])
                .map_or(0., |i| {
                    freq[i] / 128. * step * if i % 2 == 0 { 1. } else { -1. }
                })
        };
        self.motion += shift(0, motion, speed * dt);
        self.phase += shift(motion, color, h.num("color_change_speed") * dt);
        let threshold = h.num("effect_threshold_percent") / 100.;
        if self.age >= 1.
            && !self.effects.is_empty()
            && freq[color..].iter().any(|f| f.abs() / 128. > threshold)
        {
            self.effect = self.effects[self.next];
            self.next = (self.next + 1) % self.effects.len();
            self.age = 0.;
        }
        if self.age < 1. {
            self.age += dt
                * if matches!(self.effect, 4 | 8) {
                    1.5
                } else {
                    0.5
                };
        }
        let fx = if self.age < 1. { self.effect } else { 255 };
        let (sin, cos) = (self.angle * PI / 180.).sin_cos();
        let a = hex(h.text("color1"));
        let b = hex(h.text("color2"));
        let divisions = h.num("divisions");
        let intensity = h.num("glitch_intensity") * 0.01 * 320. * 0.2 * (1. - self.age);
        let scale = h.num("noise_scale");
        let colored = h.flag("noise_is_rgb");
        let size = h.num("pattern_size");
        let size = if size > 1. { size } else { 20. };
        let size = size + (self.motion * 0.2).sin() * (size / 2.);
        let smooth = h.flag("smooth_patterns");
        let pattern = h.text("base_pattern");
        let scheme = h.text("color_scheme");
        let ring = hex(h.text("shockwave_color"));
        let thickness = h.num("shockwave_thickness");
        // The compatibility host visits sparse coordinates in raster order; this
        // revision advances its ImageData cursor sequentially, not by (x,y).
        for (index, &[x, y]) in h.points.iter().enumerate() {
            let dx = x as f64 - 160.;
            let dy = y as f64 - 100.;
            let mut u = dx * cos - dy * sin + 160.;
            let v = dx * sin + dy * cos + 100.;
            if fx == 7 {
                u += (seeded(y as f64 * 1234.5) - 0.5) * 2. * intensity;
            }
            let radius = (dx * dx + dy * dy).sqrt();
            let weight = match pattern {
                "Radial" => {
                    0.5 * (1. + ((radius / 160. - self.motion * 0.1) * 2. * PI * divisions).sin())
                }
                "Conic" => {
                    0.5 * (1.
                        + (((dy.atan2(dx) + PI) / TAU + self.motion * 0.1) * 2. * PI * divisions)
                            .sin())
                }
                "Checkered" if smooth => 0.5 * (1. + (u / size * PI).sin() * (v / size * PI).sin()),
                "Checkered" => {
                    if ((u / size).floor() + (v / size).floor()) % 2. == 0. {
                        1.
                    } else {
                        0.
                    }
                }
                _ => 0.5 * (1. + (u * divisions * PI / 320. + self.motion).sin()),
            };
            let mut base = wave(scheme, v / 200., self.phase, a, b);
            if weight > 0.001 && colored && matches!(fx, 4 | 8) {
                let noise = if fx == 4 {
                    let block = 1. + (scale / 40.).floor();
                    let x = ((u + self.motion * 320.) / block).floor();
                    let y = ((v + self.phase * 200.) / block).floor();
                    let seed = ((x * 16807. + y * 37.) as i64 & 0x7fffffff) as f64;
                    [1., 1.3, 1.7].map(|n| (seeded(seed * n) * 255.).floor())
                } else {
                    let f = (50. + (100. - scale) / 100. * 4950.) / 10000.;
                    let noise = |f: f64| {
                        simplex(
                            &self.permutation,
                            [u / 320. * f, v / 200. * f, self.progress * f],
                        )
                    };
                    let value = noise(f) * 3.9 + noise(f * 0.75) * 1.95;
                    hsv_rgb(360. * ((1. + value.abs()) * 0.5) / 360., 1., 1.).map(f64::round)
                };
                base = normalized_screen(noise, base).map(f64::round);
            }
            base = base.map(|v| (v * weight).round());
            let effect = match fx {
                0 if (u - self.age * 320.).abs() <= 2. => [255.; 3],
                1 if (u - (320. - self.age * 320.)).abs() <= 2. => [255.; 3],
                2 if (v - self.age * 200.).abs() <= 2. => [255.; 3],
                3 if (v - (200. - self.age * 200.)).abs() <= 2. => [255.; 3],
                5 => [255. * (1. - self.age); 3],
                6 if (radius - self.age * 320. / 2.).abs() < thickness => ring,
                _ => [0.; 3],
            };
            let rgb = normalized_screen(base, effect).map(|v| v.round() as u8);
            c.put((index % 320) as f64, (index / 320) as f64, rgb);
        }
    }
}
