use std::f64::consts::{PI, TAU};
type Color = [f64; 3];

#[derive(Default)]
struct Kernel {
    last: f64,
    time: f64,
    bass: f64,
    bands: Vec<Band>,
    rain: Vec<Particle>,
    stars: Vec<Particle>,
    streams: Vec<Particle>,
    embers: Vec<Particle>,
    balls: Vec<Particle>,
    waves: [Option<Wave>; 8],
    pixel: Option<Canvas>,
}
#[derive(Default, Clone, Copy)]
struct Band {
    level: f64,
    peak: f64,
    velocity: f64,
}
#[derive(Default)]
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    size: f64,
    bin: usize,
}
struct Wave {
    r: f64,
    alpha: f64,
    speed: f64,
}
fn rainbow(h: f64, l: f64) -> Color {
    let q = l + 1. - l;
    let p = 2. * l - q;
    [h + 1. / 3., h, h - 1. / 3.].map(|mut t| {
        if t < 0. {
            t += 1.;
        }
        if t > 1. {
            t -= 1.;
        }
        let v = if t < 1. / 6. {
            p + (q - p) * 6. * t
        } else if t < 0.5 {
            q
        } else if t < 2. / 3. {
            p + (q - p) * (2. / 3. - t) * 6.
        } else {
            p
        };
        (v * 255. + 0.5).floor()
    })
}
fn blend(a: Color, b: Color, t: f64) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
struct Colors<'a> {
    a: Color,
    b: Color,
    theme: &'a str,
    phase: f64,
    tint: f64,
    angle: f64,
}
impl Colors<'_> {
    fn primary(&self, alpha: f64) -> String {
        let [r, g, b] = self.a;
        rgba(r, g, b, alpha)
    }
    fn color(&self, x: f64, y: f64) -> String {
        let y = y.clamp(0., 1.);
        let x = x.clamp(0., 1.);
        let mut base = match self.theme {
            "Spectra Glow" if y < 0.65 => blend(self.a, self.b, y * 1.53846),
            "Spectra Glow" => blend(self.b, [255.; 3], (y - 0.65) * 2.85714 * 0.9),
            "Neon Flame" if y < 0.35 => blend([180., 0., 0.], [255., 60., 0.], y * 2.85714),
            "Neon Flame" if y < 0.75 => [255., 60. + (y - 0.35) * 2.5 * 180., 0.],
            "Neon Flame" => [255., 255., (y - 0.75) * 4. * 230.],
            "Matrix Emerald" => [y * 80., 90. + y * 165., y * 80.],
            "Electric Violet" => [80. + y * 175., y * 60., 255.],
            "Ice and Frost" => [y * 220., 100. + y * 155., 255.],
            "Sunset Vaporwave" if y < 0.5 => blend([160., 0., 220.], [255., 80., 120.], y * 2.),
            "Sunset Vaporwave" => {
                let t = (y - 0.5) * 2.;
                [255., 80. + t * 160., (1. - t) * 120.]
            }
            "Rainbow Flow" => rainbow((self.phase + x * 360.) % 360. / 360., 0.55),
            "Custom Dual Gradient" => blend(self.a, self.b, y),
            "Solid Color" => self.a,
            _ => [y * 255., (1. - y) * 235., 255.],
        }
        .map(|l| (l + 0.5).floor());
        if self.tint > 0.
            && !matches!(
                self.theme,
                "Custom Dual Gradient" | "Solid Color" | "Spectra Glow"
            )
        {
            let custom = blend(self.a, self.b, y);
            base = std::array::from_fn(|i| {
                (base[i] * (1. - self.tint) + custom[i] * self.tint + 0.5).floor()
            });
        }
        if self.angle != 0. {
            let (s, c) = self.angle.sin_cos();
            let [r, g, b] = base;
            base = [
                r * (0.213 + c * 0.787 - s * 0.213)
                    + g * (0.715 - c * 0.715 - s * 0.715)
                    + b * (0.072 - c * 0.072 + s * 0.928),
                r * (0.213 - c * 0.213 + s * 0.143)
                    + g * (0.715 + c * 0.285 + s * 0.140)
                    + b * (0.072 - c * 0.072 - s * 0.283),
                r * (0.213 - c * 0.213 - s * 0.787)
                    + g * (0.715 - c * 0.715 + s * 0.715)
                    + b * (0.072 + c * 0.928 + s * 0.072),
            ]
            .map(|x| (x + 0.5).floor().clamp(0., 255.));
        }
        rgb(base[0], base[1], base[2])
    }
    fn background(&self, c: &mut Canvas, h: &Host, t: f64, bass: f64, hit: f64) {
        c.fill_rect(-640., -400., 1600., 1000., h.text("bgColor"));
        if h.flag("bassPulse") && bass > 0.04 {
            let [r, g, b] = match h.text("bassFlashMode") {
                "Custom Color" => hex(h.text("bassFlashColor")),
                "Secondary Color" => self.b,
                "White Hot" => [255.; 3],
                "Rainbow Flow" => rainbow((t * 0.8) % 1., 0.6),
                _ => self.a,
            };
            let a = (bass * (h.num("bassFlashIntensity") / 100.) * 0.85).min(0.7);
            let on = rgba(r, g, b, a);
            let off = rgba(r, g, b, 0.);
            match h.text("bassFlashStyle") {
                "Vignette Edge Pulse" => c.fill_rect(
                    -320.,
                    -200.,
                    960.,
                    600.,
                    &radial(
                        160.,
                        100.,
                        35.,
                        160.,
                        100.,
                        320. * 0.72,
                        &[(0., &off), (1., &on)],
                    ),
                ),
                "Radial Wave Blast" => {
                    let radius = bass * 150.;
                    disk(
                        c,
                        160.,
                        100.,
                        radius,
                        &radial(
                            160.,
                            100.,
                            0.1,
                            160.,
                            100.,
                            radius,
                            &[(0., &on), (0.7, &rgba(r, g, b, a * 0.45)), (1., &off)],
                        ),
                    );
                }
                "Center Strobe Flare" => {
                    let d = 8. + bass * 24.;
                    c.fill_rect(
                        -320.,
                        100. - d,
                        960.,
                        d * 2.,
                        &linear(
                            0.,
                            100. - d,
                            0.,
                            100. + d,
                            &[(0., &off), (0.5, &on), (1., &off)],
                        ),
                    );
                    c.alpha = (a * 1.5).min(1.);
                    c.fill_rect(-320., 99., 960., 2., "#fff");
                    c.alpha = 1.;
                }
                "Dual Horizon Burst" => {
                    let d = 12. + bass * 22.;
                    for (y, end) in [(0.0_f64, d), (200., 200. - d)] {
                        c.fill_rect(
                            -320.,
                            y.min(end),
                            960.,
                            d,
                            &linear(0., y, 0., end, &[(0., &on), (1., &off)]),
                        );
                    }
                }
                _ => c.fill_rect(-320., -200., 960., 600., &rgba(r, g, b, a * 0.5)),
            }
        }
        if h.flag("strobeMode") && hit > 0.65 {
            let [r, g, b] = match h.text("strobeColorSource") {
                "Custom Color" => hex(h.text("strobeColor")),
                "Primary Color" => self.a,
                "Secondary Color" => self.b,
                "Rainbow Strobe" => rainbow((t * 1.5) % 1., 0.6),
                _ => [255.; 3],
            };
            c.fill_rect(
                -640.,
                -400.,
                1600.,
                1000.,
                &rgba(r, g, b, h.num("strobeIntensity") / 100. * 0.85),
            );
        }
    }
}
fn disk(c: &mut Canvas, x: f64, y: f64, r: f64, color: &str) {
    c.begin();
    c.arc(x, y, r, 0., TAU);
    c.fill(color)
}
fn stroke(c: &mut Canvas, width: f64, color: &str) {
    c.width = if MODERN { width.max(2.5) } else { width };
    c.stroke(color)
}
fn line(c: &mut Canvas, a: (f64, f64), b: (f64, f64), width: f64, color: &str) {
    c.begin();
    c.move_to(a.0, a.1);
    c.line_to(b.0, b.1);
    stroke(c, width, color)
}
impl Kernel {
    fn update(&mut self, h: &Host, count: usize, dt: f64, speed: f64) -> f64 {
        let audio = h.flag("audioOn");
        let boost = h.num("volumeBoost") / 5.;
        let gain = h.num("barSens") / 30. * boost;
        let freq = audio.then(|| h.audio().freq.map(|x| (x.trunc().rem_euclid(256.)) as u8));
        let t = self.time * speed;
        let hit = if let Some(row) = &freq {
            let sum = row[..10].iter().map(|&x| x as f64).sum::<f64>();
            (sum / 2550. * boost - 0.45).max(0.) * 2.2
        } else {
            (t * 2.5).sin().max(0.).powi(4) * 0.55
        };
        self.bass += (hit - self.bass) * if audio { 0.25 } else { 0.2 };
        let drop = (0.015 + h.num("decay") / 10. * 0.06) * (dt * 60.);
        let rise = 0.35 + speed * 0.5 * 0.25;
        let n = count as f64;
        for (i, b) in self.bands[..count].iter_mut().enumerate() {
            let i = i as f64;
            let target = if let Some(row) = &freq {
                let bin = |index: f64| ((index / n).powf(1.55) * 200.) as usize;
                let start = bin(i);
                let max = *row[start..bin(i + 1.).max(start + 1)].iter().max().unwrap();
                (max as f64 / 255. * gain).min(1.)
            } else {
                ((t * 2.2 + i / n * PI * 2.).sin() * 0.35
                    + 0.45
                    + (t * 3.1 - i / n * PI * 3.).cos() * 0.25
                    + (t * 1.1 + i * 0.2).sin() * 0.15)
                    .clamp(0.08, 1.)
            } as f32 as f64;
            // All four source arrays round each assignment to float32.
            b.level = if target >= b.level {
                b.level + (target - b.level) * rise
            } else {
                (b.level - drop).max(0.)
            } as f32 as f64;
            if b.level >= b.peak {
                b.peak = b.level;
                b.velocity = 0.;
            } else {
                b.velocity = (b.velocity + 0.0025 * (dt * 60.)) as f32 as f64;
                b.peak = (b.peak - b.velocity).max(0.) as f32 as f64;
            }
        }
        hit
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.last = h.now;
        self.bands.resize(64, Band::default());
        let r = || h.random();
        let bin = || (r() * 64.) as usize;
        for _ in 0..96 {
            self.rain.push(Particle {
                x: r() * 320.,
                y: r() * 200.,
                vy: 1.2 + r() * 2.8,
                size: 8. + r() * 16.,
                bin: bin(),
                ..Default::default()
            })
        }
        for _ in 0..150 {
            self.stars.push(Particle {
                x: (r() - 0.5) * 400.,
                y: (r() - 0.5) * 300.,
                size: 1. + r() * 300.,
                bin: bin(),
                ..Default::default()
            })
        }
        for i in 0..48 {
            self.streams.push(Particle {
                y: r() * 200.,
                vy: 1. + r() * 2.5,
                bin: i,
                ..Default::default()
            })
        }
        for _ in 0..60 {
            self.embers.push(Particle {
                x: r() * 320.,
                y: 200. + r() * 40.,
                vx: (r() - 0.5) * 1.5,
                vy: 1.5 + r() * 3.5,
                size: 1.5 + r() * 3.,
                bin: bin(),
            })
        }
        for i in 0..18 {
            self.balls.push(Particle {
                x: 40. + r() * 240.,
                y: 40. + r() * 120.,
                vx: (r() - 0.5) * 45. + 15.,
                vy: (r() - 0.5) * 45. + 15.,
                bin: i * 3,
                ..Default::default()
            })
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = ((h.now - self.last) / 1000.).min(0.1);
        self.last = h.now;
        self.time += dt;
        let t = self.time;
        let density = h.num("modeDensity") / 100.;
        let count = |base: f64, mul: f64| (base + density * mul).round() as usize;
        let speed = h.num("modeSpeed") / 100.;
        let thick = h.num("modeThickness") / 100.;
        let n = count(12., 52.);
        let hit = self.update(h, n, dt, speed * 2.);
        let bass = self.bass;
        let colors = Colors {
            a: hex(h.text("color1")),
            b: hex(h.text("color2")),
            theme: h.text("colorMode"),
            phase: t * 40. % 360.,
            tint: h.num("colorTint") * 0.01,
            angle: if h.flag("colorCycle") {
                (t * (h.num("colorCycleSpeed") * 0.02857) * PI * 2.) % TAU
            } else {
                0.
            },
        };
        c.save();
        if !MODERN && h.flag("bassShake") && hit > 0.22 {
            let mag = hit * 4.5 * (h.num("shakeIntensity") / 50.);
            c.translate((h.random() - 0.5) * mag, (h.random() - 0.5) * mag);
        }
        colors.background(c, h, t, bass, hit);
        c.save();
        c.translate(160. + h.num("screenPosX"), 100. + h.num("screenPosY"));
        c.rotate(h.num("screenRotation") * PI / 180.);
        let scale = |key, flip| {
            h.num("screenZoom") / 100. * (h.num(key) / 100.) * if h.flag(flip) { -1. } else { 1. }
        };
        c.scale(
            scale("screenStretchX", "screenMirrorH"),
            scale("screenStretchY", "screenMirrorV"),
        );
        c.translate(-160., -100.);
        let style_b = h.text("modeStyle").contains("Style B");
        let style_c = h.text("modeStyle").contains("Style C");
        let secondary = h.flag("modeSecondary");
        let top = h.text("color1");
        let mode = h.text("visMode");
        let peak = |c: &mut Canvas, x: f64, y: f64, w: f64| {
            if secondary {
                if style_c {
                    disk(c, x + w * 0.5, y, (w * 0.5).clamp(1.5, 2.5), top)
                } else if style_b {
                    c.fill_rect(x + w * 0.5 - 2., y - 1., 4., 2., top);
                    c.fill_rect(x + w * 0.5 - 1., y - 2., 2., 4., top)
                } else {
                    c.fill_rect(x, y - 1., w, 2., top)
                }
            }
        };
        let bands = &self.bands[..n];
        let nf = n as f64;
        let sample = |q: f64| bands[((q * nf) as usize).min(n - 1)];
        let color = |q, v| colors.color(q, v);
        let random_bin = || (h.random() * nf) as usize;
        match mode {
            "Spectrum Bars" | "Dual Mirror" => {
                let dual = mode == "Dual Mirror";
                let gap = ((1. - thick) * 6.).round();
                let w = ((320. - (nf - 1.) * gap) / nf).max(1.);
                let max = if dual { 92. } else { 180. };
                for i in 0..n {
                    let i = i as f64;
                    let half = nf / 2.;
                    let j = ((if i < half {
                        1. - i / half
                    } else {
                        (i - half) / half
                    }) * (nf - 1.)) as usize;
                    let b = bands[j];
                    let height = b.level * max;
                    let p = b.peak * max;
                    let x = i * (w + gap);
                    let col = color(j as f64 / nf, b.level);
                    if dual {
                        c.fill_rect(x, 0., w, height, &col);
                        c.fill_rect(x, 200. - height, w, height, &col);
                        if p > 2. {
                            peak(c, x, p + 2., w);
                            peak(c, x, 196. - p, w);
                        }
                    } else {
                        let y = 200. - height - 4.;
                        if style_b {
                            for k in 1..=(height / 5.5) as usize {
                                c.fill_rect(x, y + height - k as f64 * 5.5, w, 4., &col);
                            }
                        } else if style_c {
                            c.begin();
                            c.move_to(x, y);
                            c.line_to(x + w, y);
                            c.line_to(x + w, y + height);
                            c.line_to(x, y + height);
                            c.close();
                            c.fill(&col)
                        } else {
                            c.fill_rect(x, y, w, height, &col)
                        }
                        if secondary && height > 4. {
                            c.fill_rect(x, 198., w, (height * 0.25).min(10.), &colors.primary(0.2));
                        }
                        if p > 2. {
                            peak(c, x, 194. - p, w);
                        }
                    }
                }
                if dual {
                    c.fill_rect(0., 99., 320., 2., "rgba(255,255,255,0.4)")
                } else {
                    c.fill_rect(0., 197., 320., 2., &colors.primary(0.35))
                }
            }
            "Center Wave" => {
                let m = count(16., 48.);
                let step = 320. / (m - 1) as f64;
                c.begin();
                c.move_to(0., 100.);
                for k in 0..m * 2 {
                    let i = if k < m { k } else { 2 * m - 1 - k };
                    let b = bands[(i * 2).abs_diff(m).min(n - 1)];
                    let mut amp = b.level * (200. * (0.15 + thick * 0.65));
                    if style_b {
                        amp += (t * (h.num("modeSpeed") * 0.05) + i as f64 * 0.3).sin() * 6.;
                    }
                    c.line_to(i as f64 * step, 100. + if k < m { -amp } else { amp });
                }
                c.close();
                c.fill(&linear(
                    0.,
                    0.,
                    320.,
                    0.,
                    &[
                        (0., &color(0., 0.8)),
                        (0.5, &color(0.5, 0.8)),
                        (1., &color(1., 0.8)),
                    ],
                ));
                if secondary {
                    line(c, (0., 100.), (320., 100.), 1.5, "#fff");
                }
            }
            "Frequency Dots" => {
                for i in 0..n {
                    let j = (i * 2).abs_diff(n).min(n - 1);
                    let b = bands[j];
                    let x = i as f64 * (320. / (nf - 1.));
                    let y = 185. - b.level * 170.;
                    let r = 2.5 * (thick * 2.) + b.level * 5.;
                    c.begin();
                    if style_b {
                        c.move_to(x, y - r);
                        c.line_to(x + r, y);
                        c.line_to(x, y + r);
                        c.line_to(x - r, y);
                        c.close()
                    } else {
                        c.arc(x, y, r, 0., TAU)
                    }
                    c.fill(&color(j as f64 / nf, b.level));
                    line(c, (x, 200.), (x, y), 1., &colors.primary(0.25));
                    peak(c, x - 2., 185. - b.peak * 170. - 3., 4.);
                }
            }
            "Radial Pulse" | "Bass Shockwave" => {
                let shock = mode == "Bass Shockwave";
                let (m, r) = if shock {
                    if hit > 0.4 && !self.waves.iter().flatten().any(|w| w.r < 30.) {
                        if let Some(slot) = self.waves.iter_mut().find(|w| w.is_none()) {
                            *slot = Some(Wave {
                                r: 5.,
                                alpha: 1.,
                                speed: (60. + speed * 180.).round() + hit * 80.,
                            });
                        }
                    }
                    for slot in &mut self.waves {
                        let Some(w) = slot else { continue };
                        w.r += w.speed * dt;
                        w.alpha -= dt * 1.5;
                        if w.alpha <= 0. || w.r >= 180. {
                            *slot = None;
                            continue;
                        }
                        c.begin();
                        c.arc(160., 100., w.r, 0., TAU);
                        stroke(
                            c,
                            ((1. + thick * 7.).round() * w.alpha).max(1.),
                            &color(w.r / 180., 0.8),
                        );
                    }
                    let r = (10. + thick * 30.).round() + bass * 24.;
                    disk(c, 160., 100., r, &color(0.5, 0.8));
                    (if secondary { count(12., 36.) } else { 0 }, r + 4.)
                } else {
                    let r = (10. + thick * 25.).round() + bass * 16.;
                    disk(c, 160., 100., r, &color(0.2, 0.7));
                    (count(16., 32.), r)
                };
                for k in 0..m {
                    let k = k as f64;
                    let q = k / m as f64;
                    let b = sample(q);
                    let mut a = k * (TAU / m as f64);
                    if !shock {
                        a -= PI / 2.;
                        if style_c {
                            a += (t * (h.num("modeSpeed") * 0.04) + k * 0.1).sin() * 0.2;
                        }
                    }
                    let at = |d: f64| (160. + a.cos() * d, 100. + a.sin() * d);
                    let span = if shock { 42. } else { 90. - r };
                    line(
                        c,
                        at(r),
                        at(r + b.level * span),
                        if shock {
                            2.5
                        } else {
                            (1. + thick * 7.).round()
                        },
                        &color(q, b.level),
                    );
                    if !shock && secondary && b.peak * span > 3. {
                        let (x, y) = at(r + b.peak * span + 3.);
                        disk(c, x, y, 2., top);
                    }
                }
            }
            "Cyber Rain" => {
                let rate = (10. + speed * 50.).round() / 20.;
                let slant = if style_b { 0.35 } else { 0. };
                let len = (8. + thick * 22.).round();
                for p in &mut self.rain[..count(16., 80.)] {
                    let e = bands[p.bin % n].level;
                    p.y += p.vy * (1. + e * 3.8 + bass * 2.) * rate;
                    p.x += slant * p.vy * rate * 4.;
                    if p.y > 200. + len || p.x > 340. {
                        p.y = -len;
                        p.x = h.random() * 320. - if style_b { 40. } else { 0. };
                        p.bin = random_bin();
                    }
                    line(
                        c,
                        (p.x, p.y),
                        (p.x + slant * len, p.y + len * (1. + e * 1.4)),
                        1.6 + e * 2.,
                        &color(p.x / 320., e),
                    );
                    if secondary && p.y >= 192. && e > 0.35 {
                        c.begin();
                        c.ellipse(p.x, 198., 6. * e, 2. * e, 0., 0., TAU);
                        c.stroke(top);
                    }
                }
            }
            "Audio Starfield" => {
                let warp = 30. + (15. + speed * 85.).round() * 2. + bass * 300.;
                let fov = (80. + thick * 160.).round();
                for p in &mut self.stars[..count(30., 120.)] {
                    let e = bands[p.bin % n].level;
                    let mut prev = p.size;
                    p.size -= warp * dt * (1. + e * 2.);
                    if p.size <= 2. {
                        p.size = 300.;
                        prev = 300.;
                        p.x = (h.random() - 0.5) * 400.;
                        p.y = (h.random() - 0.5) * 300.;
                        p.bin = random_bin();
                    }
                    let project = |z: f64| (160. + p.x / z * fov, 100. + p.y / z * (fov * 0.625));
                    let (x, y) = project(p.size);
                    if (0.0..320.).contains(&x) && (0.0..200.).contains(&y) {
                        let q = (p.x * p.x + p.y * p.y).sqrt() / 250.;
                        line(
                            c,
                            project(prev),
                            (x, y),
                            1. + (1. - p.size / 300.) * (2. + e * 3.),
                            &color(q, e),
                        );
                        if secondary && e > 0.4 && p.size < 100. {
                            disk(c, x, y, 2. + e * 2., "#fff")
                        }
                    }
                }
            }
            "Matrix Stream" => {
                let m = count(16., 32.);
                let w = 320. / m as f64;
                let block = (4. * (thick * 2.)).round().max(2.);
                for (i, p) in self.streams[..m].iter_mut().enumerate() {
                    let e = bands[p.bin % n].level;
                    p.y += p.vy * (1. + e * 4. + bass * 2.) * (speed * 2.);
                    if p.y > 240. {
                        p.y = -20.;
                        p.bin = random_bin();
                    }
                    let x = i as f64 * w + w / 2. - block * 0.5;
                    let col = color(i as f64 / m as f64, e);
                    if secondary {
                        c.fill_rect(x, p.y, block, block * 1.5, top);
                    }
                    let len = 8 + (e * 24. * (thick * 2.)) as usize;
                    for j in 1..=len {
                        let y = p.y - (j * 6) as f64;
                        if (0.0..200.).contains(&y) {
                            c.alpha = (1. - j as f64 / len as f64).max(0.1);
                            c.fill_rect(x, y, block, block, &col);
                        }
                    }
                    c.alpha = 1.;
                }
            }
            "Vortex 3D" => {
                let m = count(8., 24.);
                let sides = if style_b {
                    6
                } else if style_c {
                    16
                } else {
                    8
                };
                for j in (1..=m).rev() {
                    let r = j as f64;
                    let z = r + (t * 4.) % 1.;
                    let e = sample((r - 1.) / m as f64).level;
                    let radius = (120. + (20. + thick * 80.).round() * 2.) / (z + 2.)
                        * (12. + e * 32. + bass * 24.);
                    let rot = t * ((10. + speed * 90.).round() * 0.05) + r * 0.22;
                    let point = |i: usize| {
                        let a = rot + i as f64 * PI * 2. / sides as f64;
                        (160. + a.cos() * radius, 100. + a.sin() * (radius * 0.75))
                    };
                    c.begin();
                    for i in 0..=sides {
                        let (x, y) = point(i);
                        if i == 0 {
                            c.move_to(x, y)
                        } else {
                            c.line_to(x, y)
                        }
                    }
                    stroke(
                        c,
                        (3.2 - z / m as f64 * 2. + e * 2.2).max(1.),
                        &color(r / m as f64, e),
                    );
                    if secondary && j % 2 == 0 {
                        for i in (0..sides).step_by(2) {
                            line(c, (160., 100.), point(i), 1., &colors.primary(0.2))
                        }
                    }
                }
                disk(
                    c,
                    160.,
                    100.,
                    (4. + thick * 16.).round() + bass * 18.,
                    "#fff",
                );
            }
            "Electric Lightning" => {
                let m = count(3., 9.);
                for i in 0..m {
                    let i = i as f64;
                    let q = i / m as f64;
                    let e = sample(q).level;
                    if e <= 0.08 && bass <= 0.1 {
                        continue;
                    }
                    let x = (i + 1.) * (320. / (m + 1) as f64);
                    let end = x + (t * 3. + i).sin() * 45.;
                    let y = 15. + (t * 2. + i).cos() * 15.;
                    c.begin();
                    c.move_to(x, 192.);
                    for j in 1..=7 {
                        let f = j as f64 / 7.;
                        let jitter =
                            (h.random() - 0.5) * ((10. + speed * 40.).round() * (0.5 + e * 1.5));
                        c.line_to(
                            x + (end - x) * f + if j == 7 { 0. } else { jitter },
                            192. + (y - 192.) * f,
                        );
                    }
                    stroke(c, 2.5 + e * 3., &color(q, e));
                    stroke(c, 1., "#fff");
                    if secondary {
                        disk(c, end, y, 2. + e * 4., "#fff")
                    }
                }
                if secondary {
                    line(c, (0., 194.), (320., 194.), 2., &colors.primary(0.5));
                }
            }
            "Plasma Firestorm" => {
                let turb = (10. + speed * 50.).round() / 30.;
                for layer in 0..count(1., 3.) {
                    c.begin();
                    c.move_to(0., 200.);
                    for j in 0..=32 {
                        let e = sample(j as f64 / 32.).level;
                        let x = j as f64 * 10.;
                        let y = 188. - e * (200. * (0.3 + thick * 0.7))
                            + (x * 0.04 * turb + t * 4. + layer as f64).sin() * (12. + bass * 16.)
                            + (x * 0.08 * turb - t * 3.).cos() * 8.;
                        c.line_to(x, y);
                    }
                    c.line_to(320., 200.);
                    c.close();
                    c.alpha = [0.35, 0.5, 0.75, 0.75][layer];
                    c.fill(&linear(
                        0.,
                        200.,
                        0.,
                        0.,
                        &[
                            (0., &color(layer as f64 * 0.3, 0.4)),
                            (1., &color(0.8, 0.95)),
                        ],
                    ));
                }
                c.alpha = 1.;
                if secondary {
                    for p in &mut self.embers[..count(10., 40.)] {
                        let e = bands[p.bin % n].level;
                        p.y -= p.vy
                            * (1. + e * 2.5 + bass * 2.5)
                            * ((10. + speed * 40.).round() / 20.);
                        p.x += p.vx + (t * 4. + p.y * 0.05).sin() * 1.5;
                        if p.y < 0. {
                            p.y = 200. + h.random() * 20.;
                            p.x = h.random() * 320.;
                            p.bin = random_bin();
                        }
                        disk(c, p.x, p.y, p.size * (0.8 + e * 1.2), &color(p.x / 320., e));
                    }
                }
            }
            "Laser Rave Show" => {
                let m = count(2., 8.);
                for i in 0..m {
                    let i = i as f64;
                    let q = i / m as f64;
                    let e = sample(q).level;
                    let x = (i + 0.5) * (320. / m as f64);
                    let a = (t * ((10. + speed * 90.).round() / 30.) * (1. + i * 0.25) + i * 1.3)
                        .sin()
                        * ((30. + thick * 60.).round() / 100. * 1.15);
                    let end = x + a.clamp(-1.3, 1.3).tan() * 200.;
                    c.alpha = 0.5 + e * 0.5;
                    line(
                        c,
                        (x, 0.),
                        (end, 200.),
                        (1. + thick * 8.).round() + e * 5. + bass * 4.,
                        &color(q, e),
                    );
                    c.alpha = 1.;
                    stroke(c, 1.2, "#fff");
                    if secondary && (0.0..=320.).contains(&end) {
                        c.begin();
                        c.ellipse(end, 198., 8. + e * 14., 2.5 + e * 4., 0., 0., TAU);
                        c.fill("#fff");
                    }
                }
            }
            "Lava Metaballs" => {
                let rate = (10. + speed * 70.).round() / 40.;
                let step = |p: &mut f64, v: &mut f64, limit: f64| {
                    *p += *v * dt * rate;
                    if *p < 30. || *p > limit {
                        let magnitude = if *v == 0. { 20. } else { v.abs() };
                        *v = if *p < 30. { magnitude } else { -magnitude };
                        *p = p.clamp(30., limit);
                    }
                };
                for p in &mut self.balls[..count(4., 14.)] {
                    let e = bands[p.bin % n].level;
                    step(&mut p.x, &mut p.vx, 290.);
                    step(&mut p.y, &mut p.vy, 170.);
                    let r = (8. + thick * 22.).round() * (0.8 + e * 1.8 + bass * 0.8);
                    disk(
                        c,
                        p.x,
                        p.y,
                        r,
                        &radial(
                            p.x,
                            p.y,
                            r * 0.15,
                            p.x,
                            p.y,
                            r,
                            &[
                                (0., "#fff"),
                                (0.35, &color(p.x / 320., e)),
                                (1., &colors.primary(0.)),
                            ],
                        ),
                    );
                }
                if secondary {
                    let r = 24. + bass * 30.;
                    disk(
                        c,
                        160.,
                        100.,
                        r,
                        &radial(
                            160.,
                            100.,
                            2.,
                            160.,
                            100.,
                            r,
                            &[(0., "#fff"), (0.4, &color(0.5, 0.9)), (1., "rgba(0,0,0,0)")],
                        ),
                    );
                }
            }
            "Hexagon Hive" => {
                let cols = count(4., 8.);
                let size = (10. + thick * 20.).round();
                let dx = size * 1.732;
                for row in 0..count(3., 5.) {
                    for j in 0..cols {
                        let e = bands[(row * cols + j) % n].level;
                        let x = 20. + j as f64 * dx + (row % 2) as f64 * (dx / 2.);
                        let y = 24. + row as f64 * (size * 1.5);
                        let r = size * 0.7 * (0.6 + e * 0.9 + bass * 0.4);
                        let col = color(j as f64 / cols as f64, e);
                        c.begin();
                        for k in 0..6 {
                            let a = k as f64 * PI / 3. - PI / 6.;
                            let (x, y) = (x + a.cos() * r, y + a.sin() * r);
                            if k == 0 {
                                c.move_to(x, y)
                            } else {
                                c.line_to(x, y)
                            }
                        }
                        c.close();
                        stroke(c, (thick * 4.).round().max(1.) + e * 2., &col);
                        if secondary && e > 0.22 {
                            c.alpha = e * 0.45;
                            c.fill(&col);
                            c.alpha = 1.;
                        }
                    }
                }
            }
            _ => {}
        }
        c.restore();
        c.restore();
        let resolution = h.num("pixelRes");
        if MODERN && resolution < 100. {
            let pixel = self.pixel.get_or_insert_with(|| Canvas::new(22, 6));
            pixel.draw_image(c, 0., 0., 22., 6.);
            c.save();
            c.alpha = ((100. - resolution) / 90.).min(1.);
            c.draw_image(pixel, 0., 0., 320., 200.);
            c.restore();
        }
    }
}
