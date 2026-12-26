#[derive(Default)]
struct Sparks {
    particles: Vec<Particle>,
}
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    decay: f64,
    blue: bool,
}

impl Sparks {
    fn tap(&mut self, h: &Host, x: f64, y: f64) {
        let (count, power) = if PACK {
            (
                (30. * factor(h, "fxAmount")).round(),
                12. * factor(h, "fxSize") * factor(h, "fxSpeed"),
            )
        } else {
            (h.num("sparkCount").ceil(), h.num("power"))
        };
        for _ in 0..count as usize {
            let angle = h.random() * TURN;
            let speed = (0.3 + h.random()) * power * 10.;
            let decay = if PACK {
                h.random() * 0.5 + 0.5
            } else {
                1. / (h.num("emberTime") * (0.5 + h.random()))
            };
            self.particles.push(Particle {
                x,
                y,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - power * 4.,
                life: 1.,
                decay,
                blue: h.random() < 0.2,
            });
        }
        let excess = self.particles.len().saturating_sub(800);
        self.particles.drain(..excess);
    }

    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let gravity = if PACK { 120. } else { h.num("gravity") * 10. };
        let thickness = if PACK { factor(h, "fxThickness") } else { 1. };
        let ember = 3. * factor(h, "fxDuration");
        let (blue, orange) = (hex(h.text("color1")), hex(h.text("color2")));
        for p in self.particles.iter_mut().rev() {
            p.life -= if PACK {
                dt / (ember * p.decay)
            } else {
                p.decay * dt
            };
            let t = p.life;
            if t <= 0. {
                continue;
            }
            let (x, y) = (p.x, p.y);
            p.vy += gravity * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if p.y > 197. {
                p.y = 197.;
                p.vy *= -0.5;
                p.vx *= 0.8;
            }
            if !(0. ..=320.).contains(&p.x) {
                p.vx *= -0.6;
                p.x = p.x.clamp(0., 320.);
            }
            let color = if PACK {
                let base = if p.blue { blue } else { orange };
                if t > 0.7 {
                    mix(base, WHITE, (t - 0.7) / 0.3 * 0.85)
                } else if t > 0.3 {
                    base
                } else {
                    mix(base.map(|v| v * 0.15), base, t / 0.3)
                }
            } else if p.blue {
                [40. * t, 140. * t + 40., 255.]
            } else if t > 0.7 {
                [255., 220., 150. * (t - 0.7) / 0.3]
            } else if t > 0.3 {
                [255., 120. + 100. * (t - 0.3) / 0.4, 0.]
            } else {
                [255. * (t / 0.3) + 40., 40. * (t / 0.3), 0.]
            };
            c.width = (1. + t * 2.2) * thickness;
            c.begin();
            c.move_to(x, y);
            c.line_to(p.x, p.y);
            c.stroke(&css(color, t * 1.4));
        }
        self.particles.retain(|p| p.life > 0.);
    }
}
