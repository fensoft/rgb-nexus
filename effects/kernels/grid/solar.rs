use std::f64::consts::TAU;

#[derive(Default)]
struct Kernel {
    planets: Vec<Planet>,
    sun_hue: f64,
    rotation: f64,
    phase: f64,
    offsets: [f64; 12],
}
struct Planet {
    size: f64,
    hue: f64,
    angle: f64,
    orbit: f64,
    step: f64,
    trail: std::collections::VecDeque<Sample>,
}
struct Sample {
    x: f64,
    y: f64,
    color: String,
}
fn spectrum(hue: f64) -> String {
    let [r, g, b] = [0., 8., 4.].map(|n| {
        let k = (n + hue / 30.) % 12.;
        (255. * (0.5 - 0.5 * (k - 3.).min(9. - k).clamp(-1., 1.))).round() as u8
    });
    format!("#{r:02x}{g:02x}{b:02x}")
}
fn validated<'a>(s: &'a str, fallback: &'a str) -> &'a str {
    if s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|n| n.is_ascii_hexdigit()) {
        s
    } else {
        fallback
    }
}
impl Planet {
    fn new(h: &Host) -> Self {
        let size = (h.random() * 1.5 + 0.5) * h.num("planetSizeMultiplier");
        let hue = h.random() * 360.;
        let speed = h.random() + 0.5;
        let angle = h.random() * TAU;
        let min = h.num("sunRadius") + 20.;
        let orbit = h.random() * (90. - min) + min;
        let step = speed * (h.num("speed") / 200.) * (90. / orbit).powf(0.3).min(1.5);
        Self {
            size,
            hue,
            angle,
            orbit,
            step,
            trail: Default::default(),
        }
    }
    fn position(&self) -> (f64, f64) {
        (
            160. + self.angle.cos() * self.orbit,
            100. + self.angle.sin() * self.orbit,
        )
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        if h.flag("enableColorCycle") {
            self.hue = (self.hue + h.num("colorCycleSpeed") / 10.) % 360.;
        }
        let color = spectrum(self.hue);
        c.save();
        if h.flag("enablePath") {
            let (x, y) = self.position();
            let stroke = if h.flag("usePlanetColors") {
                color.clone()
            } else {
                validated(h.text("pathColor"), "#FFFFFF").into()
            };
            self.trail.push_back(Sample {
                x,
                y,
                color: stroke,
            });
            if self.trail.len() > h.num("trailLength") as usize {
                self.trail.pop_front();
            }
            c.width = h.num("pathLineWidth");
            for (i, (a, b)) in self.trail.iter().zip(self.trail.iter().skip(1)).enumerate() {
                c.begin();
                c.alpha = 0.5 * (i + 1) as f64 / self.trail.len() as f64;
                c.move_to(a.x, a.y);
                c.line_to(b.x, b.y);
                c.stroke(&a.color);
            }
        }
        self.angle += self.step;
        let (x, y) = self.position();
        c.begin();
        c.alpha = 0.5;
        c.arc(x, y, self.size, 0., TAU);
        c.fill(&color);
        c.restore();
    }
}
impl Kernel {
    fn sun(&mut self, c: &mut Canvas, h: &Host) {
        let color = if h.flag("enableSunColorCycle") {
            self.sun_hue = (self.sun_hue + h.num("sunColorCycleSpeed") / 10.) % 360.;
            spectrum(self.sun_hue)
        } else {
            validated(h.text("sunColor"), "#FFFF00").into()
        };
        let radius = h.num("sunRadius");
        let glow = h.num("flareGlow") / 10. * 0.1;
        c.save();
        for (r, alpha) in [(radius, 1.), (radius + 10., glow)] {
            c.begin();
            c.alpha = alpha;
            c.arc(160., 100., r, 0., TAU);
            c.fill(&color);
        }
        if h.flag("enableFlares") {
            let animated = h.flag("enableSunAnimation");
            let speed = h.num("flareSpeed") / 20.;
            if animated {
                self.phase += speed * 0.1;
                self.rotation += speed * 0.02;
            }
            let count = h.num("flareCount");
            let base = hex(&color);
            let shades: [String; 4] = std::array::from_fn(|j| {
                let t = j as f64 / 3. * 0.7;
                let [r, g, b] = base.map(|v| (v * (1. - t) + 255. * t).round());
                rgb(r, g, b)
            });
            for (i, offset) in self.offsets.iter().take(count.ceil() as usize).enumerate() {
                let phase = self.phase + offset;
                let (scale, alpha) = if animated {
                    (
                        0.3 + 0.9 * (0.5 + 0.5 * phase.sin()),
                        glow + 0.6 * (0.5 + 0.5 * phase.cos()),
                    )
                } else {
                    (0.3, glow + 0.6 * 0.1)
                };
                let jitter = if animated && speed > 0. {
                    (h.random() - 0.5) * 0.05
                } else {
                    0.
                };
                let angle = TAU * i as f64 / count + self.rotation + jitter;
                let end = radius + h.num("flareLength") * scale;
                let point = |t: f64| {
                    let axis = |center: f64, d: f64| {
                        let a = center + d * radius;
                        a + (center + d * end - a) * t
                    };
                    (axis(160., angle.cos()), axis(100., angle.sin()))
                };
                for (j, shade) in shades.iter().enumerate() {
                    let t = j as f64 / 3.;
                    let (x, y) = point((t - 0.1).max(0.));
                    let (u, v) = point(t);
                    c.begin();
                    c.width = 4. * (1. - t) + 0.5 * t;
                    c.alpha = alpha * (1. - t * 0.5);
                    c.move_to(x, y);
                    c.line_to(u, v);
                    c.stroke(shade);
                }
            }
        }
        c.restore();
    }
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.sun_hue = 60.;
        self.offsets = std::array::from_fn(|_| h.random() * TAU);
        self.planets = (0..h.num("planetCount").ceil() as usize)
            .map(|_| Planet::new(h))
            .collect();
        // window.onload advances the simulation before the first RAF.
        self.draw(c, h);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        c.fill_rect(0., 0., 320., 200., "black");
        if h.flag("enableSun") {
            self.sun(c, h);
        }
        if h.flag("enablePlanets") {
            for planet in &mut self.planets {
                planet.draw(c, h);
            }
        }
    }
}
