const LIQUID: bool = false;
const NATIVE: Style = Style::Circuit;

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
        if mode == "Chladni Resonator" {
            let n = 2.0 + (s * 2.0).round();
            let m = 3.0 + (d * 3.0).round();
            let phase = t * 2.0 + self.mid * 0.7;
            for x in 0..22 {
                for y in 0..6 {
                    let col = x as f64 + 0.5;
                    let row = y as f64 + 0.5;
                    let (ux, uy) = (col / 22.0, row / 6.0);
                    let field = (n * PI * ux + phase).cos() * (m * PI * uy).cos()
                        - (m * PI * ux).cos() * (n * PI * uy - phase).cos();
                    let node = (-field.abs() * (1.5 + u * 4.0)).exp();
                    self.orb(
                        c,
                        col * 320.0 / 22.0,
                        row * 200.0 / 6.0,
                        2.5 + node * (2.0 + self.count as f64 / 16.0),
                        if field > 0.0 { a } else { b },
                        node * (0.6 + self.treble * 0.3),
                    );
                }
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
                "Circuit Couriers" => {
                    let color = if i % 2 == 1 { a } else { b };
                    let y0 = ((i % 6) as f64 + 0.5) * 200.0 / 6.0;
                    let y1 = (((i % 6 + 2 + i % 3) % 6) as f64 + 0.5) * 200.0 / 6.0;
                    let turn = ((i * 47 % 300) as f64 + (t + i as f64).sin() * u * 15.0)
                        .clamp(10.0, 310.0);
                    let x1 = if i % 2 == 1 { 5.0 } else { 315.0 };
                    self.vertex(c, 0.0, y0, true);
                    self.vertex(c, turn, y0, false);
                    self.vertex(c, turn, y1, false);
                    self.vertex(c, x1, y1, false);
                    stroke(c, color, 0.12 + d * 0.1, 2.5 * s);
                    let vertical = (y1 - y0).abs();
                    let distance = (t * (48.0 + self.mid * 20.0) + i as f64 * 31.0)
                        % (turn + vertical + (x1 - turn).abs());
                    let (x, y) = if distance < turn {
                        (distance, y0)
                    } else if distance < turn + vertical {
                        (turn, y0 + (y1 - y0).signum() * (distance - turn))
                    } else {
                        (
                            turn + (x1 - turn).signum() * (distance - turn - vertical),
                            y1,
                        )
                    };
                    self.orb(c, x, y, 3.0 + s, color, 0.9);
                }
                "Resonance Rings" => {
                    let r = (t * 35.0 + f * 190.0) % 190.0;
                    c.ellipse(
                        160.0,
                        100.0,
                        (r * s).max(0.1),
                        (r * 0.7).max(0.1),
                        0.0,
                        0.0,
                        TAU,
                    );
                    stroke(c, color, alpha * (1.0 - r / 200.0), 4.0 + s * 2.0);
                }
                "Prism Loom" => {
                    let x = f * 600.0 - 140.0;
                    let weave = (t + seed).sin() * 20.0 * s;
                    c.move_to(x, -10.0);
                    c.line_to(
                        x + (if i % 2 == 1 { -120.0 } else { 120.0 }) * s + weave,
                        210.0,
                    );
                    stroke(c, color, alpha * 0.7, 4.0 * s);
                }
                "Magnetic Waves" => {
                    let mut x = 95.0 + (seed + t * 0.3).cos() * 10.0;
                    let mut y = 100.0 + (seed + t * 0.3).sin() * (12.0 + s * 12.0);
                    for j in 0..100 {
                        self.vertex(c, x, y, j == 0);
                        let (ax, bx, dy) = (x - 95.0, x - 225.0, y - 100.0);
                        let ar = (ax * ax + dy * dy + 120.0).powf(1.5);
                        let br = (bx * bx + dy * dy + 120.0).powf(1.5);
                        let vx = ax / ar - bx / br + (t + j as f64 * 0.1).sin() * u * 0.00002;
                        let vy = dy / ar - dy / br;
                        let norm = (vx * vx + vy * vy).sqrt() + 0.000001;
                        x += vx / norm * 3.0;
                        y += vy / norm * 3.0;
                        if !(-10.0..=330.0).contains(&x) || !(-20.0..=220.0).contains(&y) {
                            break;
                        }
                    }
                    stroke(c, color, alpha * 0.65, 2.5 + self.mid * 2.0);
                    self.orb(c, 95.0, 100.0, 4.0 + d * 3.0, a, 0.7);
                    self.orb(c, 225.0, 100.0, 4.0 + d * 3.0, b, 0.7);
                }
                _ => {
                    let x = (t * 85.0 + seed * 30.0) % 390.0 - 35.0;
                    let y = ((i % 6) as f64 + 0.5) * 200.0 / 6.0;
                    c.move_to(x - 24.0 * s, y);
                    c.line_to(x, y);
                    stroke(c, color, alpha, 5.0 * s);
                    self.orb(c, x, y, 3.5, color, alpha);
                }
            }
        }
    }
}
