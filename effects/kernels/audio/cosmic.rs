const LIQUID: bool = false;
const NATIVE: Style = Style::Gravity;

impl Scene<'_> {
    fn render(&self, c: &mut Canvas, mode: &str) {
        let (t, s, d, u, a, b) = (
            self.time,
            self.scale,
            self.depth,
            self.turbulence,
            self.a,
            self.b,
        );
        if mode == "Pulsar Lighthouse" {
            let sweep = t * 1.5;
            let reach = 175.0 * s;
            let spread = 0.14 + d * 0.2 + self.mid * 0.08;
            for direction in [sweep, sweep + PI] {
                c.begin();
                self.vertex(c, 160.0, 100.0, true);
                for theta in [direction - spread, direction + spread] {
                    self.vertex(
                        c,
                        160.0 + theta.cos() * reach,
                        100.0 + theta.sin() * reach,
                        false,
                    );
                }
                c.close();
                c.fill(&halo(160.0, 100.0, reach.max(1.0), a, b, 0.5));
            }
            for i in 0..self.count.div_ceil(3) {
                let j = i as f64;
                c.begin();
                c.ellipse(
                    160.0,
                    100.0,
                    22.0 + j * 14.0 * s,
                    15.0 + j * 11.0 * s,
                    sweep + u * (t + j).sin(),
                    0.0,
                    TAU,
                );
                stroke(c, if i % 2 == 1 { a } else { b }, 0.2, 2.5);
            }
            self.orb(c, 160.0, 100.0, (7.0 + self.bass * 7.0) * s, a, 0.95);
            return;
        }
        for i in 0..self.count {
            let f = i as f64 / (self.count - 1) as f64;
            let seed = i as f64 * 2.399963;
            let color = if i % 2 == 1 { b } else { a };
            let alpha = self.alpha;
            c.begin();
            match mode {
                "Accretion Lens" => {
                    let r = 30.0 + i as f64 * 5.0 * s;
                    for j in 0..=80 {
                        let angle = j as f64 / 80.0 * TAU;
                        let x = 160.0 + angle.cos() * r;
                        let mut y = 100.0 + angle.sin() * r * (0.22 + d * 0.15);
                        y -= (-((x - 160.0) / 36.0).powi(2)).exp()
                            * if angle.sin() < 0.0 { 38.0 } else { -16.0 };
                        y += (angle * 4.0 + t * 3.0 + i as f64).sin() * u * 2.0;
                        self.vertex(c, x, y, j == 0);
                    }
                    stroke(
                        c,
                        if i % 2 == 1 { a } else { b },
                        0.25 + self.bass * 0.15,
                        3.0 + s,
                    );
                    let phase = t * (1.3 + (i % 3) as f64 * 0.3) + i as f64 * 2.4;
                    self.orb(
                        c,
                        160.0 + phase.cos() * r,
                        100.0 + phase.sin() * r * 0.32,
                        2.5,
                        a,
                        0.8,
                    );
                }
                "Orbital Resonance" => {
                    let (rx, ry) = (35.0 + f * 110.0, 20.0 + f * 72.0);
                    self.orb(
                        c,
                        160.0 + (t * 2.0 + seed).cos() * rx,
                        100.0 + (t * 2.0 + seed).sin() * ry,
                        2.5 + s * 2.0,
                        color,
                        alpha,
                    );
                    c.begin();
                    c.ellipse(160.0, 100.0, rx, ry, 0.0, 0.0, TAU);
                    stroke(c, color, 0.12, 2.5);
                }
                "Solar Prominences" => {
                    c.ellipse(
                        160.0,
                        100.0,
                        (20.0 + f * 136.0) * s,
                        12.0 + f * 86.0,
                        (t + seed).sin() * 0.4,
                        t + seed,
                        t + seed + 1.8,
                    );
                    stroke(c, color, alpha, 4.0 + s * 3.0 + self.bass * 3.0);
                }
                "Meteor Tides" => {
                    let x = (f * 420.0 + t * (60 + i % 5 * 8) as f64) % 420.0 - 50.0;
                    let y = (i as f64 * 43.0 + t * 24.0) % 240.0 - 20.0;
                    c.move_to(x - 18.0 * s, y - 12.0 * s);
                    c.line_to(x, y);
                    stroke(c, color, alpha * 0.5, 3.5 * s);
                    self.orb(c, x, y, 2.5 + s, color, alpha);
                }
                _ => {
                    let x = 160.0 + (seed + t * (0.3 + f * d)).sin() * 115.0;
                    let y = f * 220.0 - 10.0 + (t + seed).cos() * 14.0;
                    let r = (22 + i % 3 * 8) as f64 * s;
                    for j in 0..=48 {
                        let angle = j as f64 / 48.0 * TAU;
                        let edge = r * (1.0 + (angle * 3.0 + seed + t).sin() * u * 0.35);
                        self.vertex(
                            c,
                            x + angle.cos() * edge * (1.4 + d),
                            y + angle.sin() * edge * 0.5,
                            j == 0,
                        );
                    }
                    c.close();
                    c.fill(&halo(x, y, (r * 2.0).max(1.0), color, color, alpha * 0.4));
                    stroke(c, color, alpha * 0.12, 3.0);
                }
            }
        }
        if mode == "Accretion Lens" {
            c.save();
            c.op = "source-over".into();
            c.begin();
            c.arc(160.0, 100.0, 19.0 * s, 0.0, TAU);
            c.fill("#000");
            c.restore();
            c.begin();
            c.arc(160.0, 100.0, 21.0 * s, 0.0, TAU);
            stroke(c, b, 0.75, 3.0);
        }
    }
}
