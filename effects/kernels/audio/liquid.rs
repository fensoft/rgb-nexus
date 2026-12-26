const LIQUID: bool = true;
const NATIVE: Style = Style::Fluid;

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
        if mode == "Jellyfish Bloom" {
            let count = (self.count as f64 / 3.0).round().max(3.0) as usize;
            for j in 0..count {
                let x = ((j * 83 + 35) as f64 + (t + j as f64 * 3.0).sin() * u * 20.0) % 320.0;
                let y = 215.0 - ((j * 51) as f64 + t * (13 + j * 2) as f64) % 250.0;
                let bell = (10 + j % 3 * 4) as f64 * s * (0.85 + (t * 3.0 + j as f64).sin() * 0.12);
                let color = if j % 2 == 1 { a } else { b };
                c.begin();
                c.ellipse(x, y, bell, bell * 0.7, 0.0, PI, TAU);
                c.close();
                c.fill(&tint(color, 0.3 + self.mid * 0.15));
                stroke(c, color, 0.7, 3.0);
                for k in 0..5 {
                    c.begin();
                    for length in (0..=48).step_by(4) {
                        let l = length as f64;
                        let tx = x
                            + (k as f64 - 2.0) * bell / 3.0
                            + (l / 14.0 - t * 4.0 + k as f64).sin() * l / 8.0 * (0.4 + u);
                        self.vertex(c, tx, y + l * (0.6 + d), length == 0);
                    }
                    stroke(c, color, 0.45 + self.treble * 0.2, 2.5);
                }
                self.orb(c, x, y - bell * 0.2, 3.0, color, 0.9);
            }
            return;
        }
        for i in 0..self.count {
            let f = i as f64 / (self.count - 1) as f64;
            let seed = i as f64 * 2.399963;
            let color = if i % 2 == 1 { b } else { a };
            let alpha = self.alpha;
            c.begin();
            match mode {
                "Marbling Vortex" => {
                    for j in 0..=90 {
                        let angle = j as f64 / 90.0 * TAU;
                        let r = 12.0
                            + i as f64 * 8.0 * s
                            + (angle * 3.0 + t * 2.0 + i as f64 * 0.4).sin() * u * 9.0;
                        self.vertex(
                            c,
                            160.0 + (angle + t * 0.6).cos() * r * (1.0 + d * 0.3),
                            100.0 + (angle + t * 0.6).sin() * r * 0.7,
                            j == 0,
                        );
                    }
                    stroke(
                        c,
                        if i % 2 == 1 { a } else { b },
                        0.28 + self.mid * 0.15,
                        3.0 + s * 3.0,
                    );
                }
                "Tidal Silk" => {
                    for j in (-8..=328).step_by(8) {
                        let x = j as f64;
                        let y = f * 210.0
                            + (x / (60.0 * s) + t * 2.0 + seed).sin() * (8.0 + u * 18.0)
                            + (x / 27.0 - t).cos() * self.mid * 8.0;
                        self.vertex(c, x, y, j == -8);
                    }
                    stroke(c, color, alpha * 0.55, 3.5);
                    c.line_to(328.0, 210.0);
                    c.line_to(-8.0, 210.0);
                    c.close();
                    c.fill(&linear(
                        0.0,
                        f * 200.0,
                        0.0,
                        220.0,
                        &[
                            (0.0, &tint(color, 0.06 + d * 0.025)),
                            (1.0, &tint(color, 0.0)),
                        ],
                    ));
                }
                "Lava Lanterns" => {
                    let x = f * 310.0 + 5.0 + (t * 1.5 + seed).sin() * 16.0 * s;
                    let y = 230.0 - (t * (16 + i % 5 * 3) as f64 + (i * 39) as f64) % 270.0;
                    let r = (7 + i % 4 * 3) as f64 * s;
                    self.orb(c, x, y, r, color, alpha * 0.6);
                    c.begin();
                    c.ellipse(x, y, r * 0.7, r * 1.5, (t + seed).sin() * 0.2, 0.0, TAU);
                    c.fill(&tint(color, alpha * 0.4));
                }
                "Prismatic Caustics" => {
                    let x = (i % 5 * 72) as f64 - 15.0;
                    let y = (i / 5 * 66) as f64 - 10.0;
                    for j in 0..=4 {
                        let angle = (j % 4) as f64 * PI / 2.0 + PI / 4.0;
                        let r =
                            (28.0 + (t * 2.0 + i as f64 + j as f64).sin() * (4.0 + u * 12.0)) * s;
                        self.vertex(
                            c,
                            x + angle.cos() * r + (t + seed).sin() * d * 15.0,
                            y + angle.sin() * r,
                            j == 0,
                        );
                    }
                    stroke(c, color, alpha * (0.45 + self.treble * 0.3), 3.0);
                }
                _ => {
                    let x = 160.0 + (t * 1.4 + seed).sin() * 138.0;
                    let y = 100.0 + (t + seed * 1.7).cos() * 86.0;
                    let r = (10 + i % 4 * 5) as f64 * s;
                    for j in 0..=40 {
                        let angle = j as f64 / 40.0 * TAU;
                        let edge = r
                            * (1.0
                                + (angle * 3.0 + t * 2.0 + seed).sin() * (0.05 + u * 0.4)
                                + (angle * 2.0 - t).cos() * 0.15);
                        let (u, v) = (x + angle.cos() * edge, y + angle.sin() * edge);
                        if j == 0 {
                            c.move_to(u, v);
                        } else {
                            c.line_to(u, v);
                        }
                    }
                    c.close();
                    c.fill(&halo(x, y, r * 1.6, color, color, alpha * 0.75));
                    stroke(c, color, alpha * 0.3, 2.5);
                }
            }
        }
    }
}
