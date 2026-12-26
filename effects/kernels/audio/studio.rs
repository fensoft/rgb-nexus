use std::f64::consts::{PI, TAU};
type Color = [f64; 3];

#[derive(Default)]
struct Kernel {
    time: f64,
    last: Option<f64>,
    bass: f64,
    mid: f64,
    treble: f64,
    taps: Vec<Tap>,
    matrix: Option<Canvas>,
}

struct Tap {
    x: f64,
    y: f64,
    age: f64,
    style: Style,
}
#[derive(Clone, Copy)]
enum Style {
    Gravity,
    Fluid,
    Circuit,
}

fn tint([r, g, b]: Color, alpha: f64) -> String {
    rgba(r, g, b, alpha.clamp(0.0, 1.0))
}

fn stroke(c: &mut Canvas, color: Color, alpha: f64, width: f64) {
    c.width = width.max(2.5);
    c.stroke(&tint(color, alpha));
}

fn halo(x: f64, y: f64, r: f64, a: Color, b: Color, alpha: f64) -> String {
    radial(
        x,
        y,
        0.0,
        x,
        y,
        r,
        &[(0.0, &tint(a, alpha)), (1.0, &tint(b, 0.0))],
    )
}

struct Scene<'a> {
    time: f64,
    bass: f64,
    mid: f64,
    treble: f64,
    scale: f64,
    depth: f64,
    turbulence: f64,
    alpha: f64,
    count: usize,
    a: Color,
    b: Color,
    taps: &'a [Tap],
    life: f64,
    bloom: Option<f64>,
}

impl Scene<'_> {
    fn warp(&self, mut x: f64, mut y: f64) -> (f64, f64) {
        for tap in &self.taps[self.taps.len().saturating_sub(8)..] {
            let dx = x - tap.x;
            let dy = y - tap.y;
            let d = (dx * dx + dy * dy).sqrt() + 1.0;
            let fade = (1.0 - tap.age / self.life).max(0.0);
            match tap.style {
                Style::Gravity => {
                    let pull = (fade * 100.0 / (d + 40.0)).min(0.65);
                    x -= dx * pull;
                    y -= dy * pull;
                }
                Style::Fluid => {
                    let wave = (d / 12.0 - tap.age * 12.0).sin() * fade * 14.0 * (-d / 110.0).exp();
                    x += dx / d * wave;
                    y += dy / d * wave;
                }
                Style::Circuit => {}
            }
        }
        (x, y)
    }

    fn vertex(&self, c: &mut Canvas, x: f64, y: f64, first: bool) {
        let (x, y) = self.warp(x, y);
        if first {
            c.move_to(x, y);
        } else {
            c.line_to(x, y);
        }
    }

    fn orb(&self, c: &mut Canvas, x: f64, y: f64, r: f64, color: Color, alpha: f64) {
        let (x, y) = self.warp(x, y);
        let r = r.max(2.5);
        if let Some(glow) = self.bloom {
            let outer = r + glow;
            c.fill_rect(
                x - outer,
                y - outer,
                outer * 2.0,
                outer * 2.0,
                &halo(x, y, outer, color, color, alpha * 0.65),
            );
        }
        c.begin();
        c.arc(x, y, r, 0.0, TAU);
        c.fill(&tint(color, alpha));
    }

    fn environment(&self, c: &mut Canvas) {
        let n = (self.count as f64 * (0.5 + self.depth)).round() as usize;
        for i in 0..n {
            let z = 0.25 + (i % 5) as f64 / 5.0 * self.depth;
            let x = (i as f64 * 71.3 + self.time * 14.0 * z) % 340.0 - 10.0;
            let y = if LIQUID {
                210.0 - (i as f64 * 43.7 + self.time * 19.0 * z) % 230.0
            } else {
                (i as f64 * 43.7 + (self.time + i as f64).sin() * self.turbulence * 13.0 + 210.0)
                    % 210.0
            };
            self.orb(
                c,
                x,
                y,
                2.5 + z,
                if i % 3 != 0 { self.a } else { self.b },
                (0.12 + self.treble * 0.3) * z,
            );
        }
    }

    fn draw_taps(&self, c: &mut Canvas, dt: f64) {
        for tap in self.taps.iter().rev() {
            let age = tap.age + dt;
            let fade = 1.0 - age / self.life;
            if age >= self.life {
                continue;
            }
            let (x, y) = (tap.x, tap.y);
            let color = |i| if i % 2 == 1 { self.a } else { self.b };
            match tap.style {
                Style::Gravity => {
                    for i in 0..3 {
                        c.begin();
                        for j in 0..28 {
                            let angle = i as f64 * TAU / 3.0 + j as f64 * 0.16 - age * 3.0;
                            let r = (5 + j * 2) as f64 * fade;
                            let (u, v) = (x + angle.cos() * r, y + angle.sin() * r);
                            if j == 0 {
                                c.move_to(u, v);
                            } else {
                                c.line_to(u, v);
                            }
                        }
                        stroke(c, color(i), fade, 3.0);
                    }
                }
                Style::Fluid => {
                    for i in 0..3 {
                        c.begin();
                        c.ellipse(
                            x,
                            y,
                            3.0 + age * 55.0 + i as f64 * 9.0,
                            2.0 + age * 35.0 + i as f64 * 6.0,
                            age.sin() * 0.3,
                            0.0,
                            TAU,
                        );
                        stroke(c, color(i), fade * (1.0 - i as f64 * 0.2), 3.0);
                    }
                }
                Style::Circuit => {
                    for i in 0..4 {
                        let reach = 10.0 + age * 65.0;
                        let dx = if i % 2 == 1 { -reach } else { reach };
                        let dy = if i < 2 { -reach } else { reach };
                        c.begin();
                        c.move_to(x, y);
                        c.line_to(x + dx * 0.5, y);
                        c.line_to(x + dx * 0.5, y + dy * 0.5);
                        c.line_to(x + dx, y + dy * 0.5);
                        stroke(c, color(i), fade, 3.5);
                    }
                }
            }
        }
    }
}

impl Light for Kernel {
    fn tap(&mut self, _c: &mut Canvas, h: &Host, x: f64, y: f64) {
        if !h.flag("tapEnable") {
            return;
        }
        if self.taps.len() == 24 {
            self.taps.remove(0);
        }
        let style = match h.text("tapStyle") {
            "Scene Native" => NATIVE,
            "Gravity Well" => Style::Gravity,
            "Fluid Refraction" => Style::Fluid,
            _ => Style::Circuit,
        };
        self.taps.push(Tap {
            x,
            y,
            age: 0.0,
            style,
        });
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = self
            .last
            .replace(h.time)
            .map_or(1.0 / 60.0, |t| ((h.time - t) / 1000.0).clamp(0.0, 0.05));
        let band = |lo: usize, hi: usize| {
            if !h.flag("audioOn") {
                return 0.0;
            }
            let sum = h.audio().freq[lo..hi]
                .iter()
                .map(|v| v.clamp(0.0, 255.0))
                .sum::<f64>();
            (sum / (hi - lo) as f64 / 255.0 * h.num("audioSens") / 50.0).min(1.0)
        };
        let target = band(0, 12);
        let decay = if target > self.bass {
            0.08
        } else {
            h.num("audioDecay") / 100.0
        };
        self.bass += (target - self.bass) * (1.0 - (-dt / decay).exp());
        self.mid += (band(12, 52) - self.mid) * (1.0 - (-dt / 0.16).exp());
        self.treble += (band(52, 128) - self.treble) * (1.0 - (-dt / 0.1).exp());
        self.time += dt * (h.num("engineSpeed") / 50.0) * 0.18 * (1.0 + self.bass.min(1.0) * 0.18);
        let fit = h.text("keyboardFit");
        let intense = fit.contains("Intense");
        let depth = h.num("sceneDepth") / 100.0;
        let life = 0.35 + h.num("tapDuration") / 35.0;
        let scene = Scene {
            time: self.time,
            bass: self.bass,
            mid: self.mid,
            treble: self.treble,
            scale: h.num("engineScale") / 50.0,
            depth,
            turbulence: h.num("turbulence") / 100.0 * (1.0 + self.mid * 0.35),
            count: ((6.0 + h.num("engineDensity") / 50.0 * 8.0) * if intense { 1.25 } else { 1.0 })
                .round() as usize,
            alpha: ((if intense { 0.85 } else { 0.58 })
                + self.bass * 0.12
                + self.mid * 0.06
                + self.treble * 0.03)
                * (0.65 + depth * 0.35),
            a: hex(h.text("color1")),
            b: hex(h.text("color2")),
            taps: &self.taps,
            life,
            bloom: h.flag("glowBloom").then(|| h.num("bloomRadius")),
        };
        c.alpha = 1.0;
        c.op = "source-over".into();
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "#000");
        c.save();
        c.op = "screen".into();
        if h.flag("secondaryFX") {
            scene.environment(c);
        }
        scene.render(c, h.text("scene"));
        scene.draw_taps(c, dt);
        self.taps.retain_mut(|tap| {
            tap.age += dt;
            tap.age < life
        });
        c.restore();
        if fit.contains("Center") {
            let edges = "rgba(0,0,0,0.95)";
            let clear = "rgba(0,0,0,0)";
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &linear(
                    0.0,
                    0.0,
                    0.0,
                    200.0,
                    &[(0.0, edges), (0.35, clear), (0.65, clear), (1.0, edges)],
                ),
            );
        }
        let gain = h.num("masterBrightness") / 100.0;
        if gain < 1.0 {
            c.fill_rect(0.0, 0.0, 320.0, 200.0, &rgba(0.0, 0.0, 0.0, 1.0 - gain));
        }
        let resolution = h.num("pixelRes").clamp(10.0, 100.0);
        if resolution < 100.0 {
            let matrix = self.matrix.get_or_insert_with(|| Canvas::new(22, 6));
            matrix.draw_image(c, 0.0, 0.0, 22.0, 6.0);
            c.save();
            c.alpha = (100.0 - resolution) / 90.0;
            c.draw_image(matrix, 0.0, 0.0, 320.0, 200.0);
            c.restore();
        }
    }
}
