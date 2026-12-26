use std::f64::consts::TAU;

const UNIT: f64 = 200.0 / 32.0;
const LEFT: f64 = (320.0 - 16.0 * UNIT) / 2.0;
const CENTER: f64 = LEFT + 7.5 * UNIT;
const STARS: [(f64, f64); 9] = [
    (2.0, 5.0),
    (13.0, 2.0),
    (8.0, 8.0),
    (5.0, 12.0),
    (11.0, 15.0),
    (1.0, 20.0),
    (14.0, 22.0),
    (6.0, 1.0),
    (9.0, 18.0),
];

#[derive(Default)]
enum Scene {
    #[default]
    Prelaunch,
    Ignition,
    Ascent,
}

#[derive(Default)]
struct Kernel {
    scene: Scene,
    elapsed: f64,
    last: f64,
    loud: f64,
    pulse: f64,
    stars: [f64; 9],
    smoke: Vec<Smoke>,
}

struct Smoke {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    radius: f64,
    alpha: f64,
}

fn rocket(c: &mut Canvas, h: &Host, offset: f64, scale: f64) {
    c.save();
    c.translate(CENTER, 0.0);
    c.scale(scale, 1.0);
    c.translate(-CENTER, 0.0);
    // Keep individual cell edges: the six-and-a-quarter pixel grid is antialiased.
    for row in 18..=31 {
        let half = match row {
            18..=20 => row - 18,
            21..=29 => 3,
            _ => 4,
        };
        for x in 7 - half..=7 + half {
            c.fill_rect(
                LEFT + x as f64 * UNIT,
                (row as f64 + offset) * UNIT,
                UNIT,
                UNIT,
                h.text("rocketColor"),
            );
        }
    }
    c.restore();
}

fn flame(c: &mut Canvas, h: &Host, y: f64, height: f64, x: f64, width: f64) {
    let brush = linear(
        0.0,
        y * UNIT,
        0.0,
        (y + height) * UNIT,
        &[
            (0.0, h.text("flameStartColor")),
            (1.0, h.text("flameEndColor")),
        ],
    );
    c.fill_rect(x, y * UNIT, width, height * UNIT, &brush);
}

impl Kernel {
    fn stars(&mut self, c: &mut Canvas, h: &Host, offset: f64) {
        let [r, g, b] = hex(h.text("starColor"));
        for (alpha, (x, y)) in self.stars.iter_mut().zip(STARS) {
            *alpha = (*alpha + (h.random() - 0.5) * 0.05).clamp(0.2, 1.0);
            c.begin();
            c.arc(
                LEFT + x * UNIT + UNIT / 2.0,
                (y + offset) * UNIT + UNIT / 2.0,
                UNIT * 0.2,
                0.0,
                TAU,
            );
            c.fill(&rgba(r, g, b, *alpha));
        }
    }

    fn ignition(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let t = (self.elapsed / 2.0).min(1.0);
        let y = -8.0 * (t * t);
        self.stars(c, h, 0.0);
        rocket(c, h, y, 1.0);
        flame(c, h, 31.0 + y, 10.0 * t, LEFT, 16.0 * UNIT);
        for _ in 0..5 {
            self.smoke.push(Smoke {
                x: h.random() * 16.0,
                y: 31.0 + y + h.random() * 4.0,
                dx: (h.random() - 0.5) * 5.0,
                dy: (h.random() - 0.5) * 4.0 - 2.0,
                radius: h.random() * 4.0 + 2.0,
                alpha: 1.0,
            });
        }
        let [r, g, b] = hex(h.text("smokeColor"));
        for p in &mut self.smoke {
            p.x += p.dx * dt;
            p.y += p.dy * dt;
            p.radius += dt;
            p.alpha -= 0.3 * dt;
            c.begin();
            c.arc(LEFT + p.x * UNIT, p.y * UNIT, p.radius * UNIT, 0.0, TAU);
            c.fill(&rgba(r, g, b, (p.alpha * 0.8).max(0.0)));
        }
        self.smoke.retain(|p| p.alpha > 0.0);
        if self.elapsed >= 2.0 {
            self.scene = Scene::Ascent;
            self.elapsed = 0.0;
            self.smoke.clear();
        }
    }

    fn ascent(&mut self, c: &mut Canvas, h: &Host, power: f64) {
        let y = if self.elapsed < 2.0 {
            let t = self.elapsed / 2.0;
            -8.0 - 8.0 * (t * (2.0 - t))
        } else if self.elapsed < 30.0 {
            -16.0
        } else if self.elapsed < 32.0 {
            let t = (self.elapsed - 30.0) / 2.0;
            -16.0 - 34.0 * (t * t)
        } else {
            self.scene = Scene::Prelaunch;
            self.elapsed = 0.0;
            0.0
        };
        self.stars(c, h, self.elapsed * 2.0 % 32.0);
        rocket(c, h, y, 1.0 + power * 0.5);
        let base = 6.0 * UNIT;
        let width = (base + (160.0 - base) * power) * (1.0 + (h.random() - 0.5) * 0.2);
        flame(
            c,
            h,
            32.0 + y,
            8.0 + 12.0 * power,
            CENTER - width / 2.0,
            width,
        );
    }
}

impl Light for Kernel {
    fn init(&mut self, _c: &mut Canvas, h: &Host) {
        self.stars = std::array::from_fn(|_| h.random());
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = if self.last == 0.0 {
            0.0
        } else {
            (h.time - self.last) / 1000.0
        };
        self.last = h.time;
        self.elapsed += dt;
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "#050214");
        let level = if h.audio().level == 0.0 {
            -100.0
        } else {
            h.audio().level
        };
        let power = ((level + 60.0) / 60.0).max(0.0).powf(3.0);
        match self.scene {
            Scene::Prelaunch => {
                self.stars(c, h, 0.0);
                c.fill_rect(LEFT, 31.0 * UNIT, 16.0 * UNIT, UNIT, "#808080");
                rocket(c, h, 0.0, 1.0);
                let target = power * (h.num("pulseIntensity") / 100.0);
                self.pulse += (target - self.pulse) * (1.0 - h.num("smoothing") / 10.0);
                if self.pulse > 0.05 {
                    let [r, g, b] = hex(h.text("flameStartColor"));
                    let radius =
                        (UNIT * 2.0 + UNIT * 14.0 * (self.elapsed / 30.0).min(1.0)) * self.pulse;
                    let y = 31.5 * UNIT;
                    let brush = radial(
                        CENTER,
                        y,
                        0.0,
                        CENTER,
                        y,
                        radius,
                        &[(0.0, &rgba(r, g, b, 0.9)), (1.0, &rgba(r, g, b, 0.0))],
                    );
                    c.fill_rect(0.0, 0.0, 320.0, 200.0, &brush);
                }
                if level > -100.0 && (level + 100.0) / 100.0 * 100.0 >= h.num("liftoffThreshold") {
                    self.loud += dt;
                } else {
                    self.loud = 0.0;
                }
                if self.loud >= h.num("liftoffHoldTime") / 1000.0 && self.elapsed >= 30.0 {
                    self.scene = Scene::Ignition;
                    self.elapsed = 0.0;
                }
            }
            Scene::Ignition => self.ignition(c, h, dt),
            Scene::Ascent => self.ascent(c, h, power),
        }
    }
}
