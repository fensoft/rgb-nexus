use std::f64::consts::{PI, TAU};
type Point = (f64, f64);
#[derive(Default)]
struct Kernel {
    shapes: Vec<Shape>,
    sparks: Vec<Spark>,
    frame: f64,
    bass: f64,
    momentum: f64,
}
struct Spark {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
}
struct Shape {
    cx: f64,
    cy: f64,
    offset: f64,
    angle: f64,
    spin: f64,
    life: f64,
    points: Vec<Point>,
    closed: bool,
    active: bool,
    finished: bool,
    segment: usize,
    progress: f64,
}
impl Shape {
    fn spawn(h: &Host, impact: f64, active: bool) -> Option<Self> {
        let r = || h.random();
        let kind = match h.text("motionMode") {
            "Mixed Shapes" => {
                ["Polygon", "Spiral", "Star", "Heart", "Card Suits"][(r() * 5.) as usize]
            }
            other => other,
        };
        let mut shape = Self {
            cx: r() * 320. * 0.8 + 32.,
            cy: r() * 200. * 0.8 + 20.,
            offset: r(),
            angle: r() * PI * 2.,
            spin: (if r() < 0.5 { 1. } else { -1. }) * (r() * 0.3 + 0.1),
            life: 1.,
            points: Vec::new(),
            closed: kind != "Spiral",
            active,
            finished: false,
            segment: 0,
            progress: 0.,
        };
        let scale = 0.8 + impact * 1.2;
        let radius = (r() * 0.2 + 0.15) * 200. * scale;
        let points = &mut shape.points;
        match kind {
            "Polygon" => {
                let sides = (r() * (h.num("maxPolygonSides").round() - 2.)).floor() + 3.;
                let offset = r() * 2. * PI;
                for i in 0..sides as usize {
                    let a = offset + i as f64 / sides * 2. * PI;
                    let length = radius + (r() - 0.5) * radius * 0.4;
                    points.push((a.cos() * length, a.sin() * length));
                }
                points.push(points[0]);
            }
            "Spiral" => {
                let b = 1. + r() * 0.4;
                let max = (r() * 0.5 + 0.4) * 200. * scale;
                let mut a = r() * 2. * PI;
                let n = (90. + r() * 200.).ceil() as usize;
                let step = 0.1 + r() * 0.15;
                for i in 0..=n {
                    let length = b * a;
                    if i != 0 && length > max {
                        break;
                    }
                    points.push((a.cos() * length, a.sin() * length));
                    a += step;
                }
            }
            "Star" | "Heart" | "Card Suits" => {
                let (path, scale) = match kind {
                    "Star" => (STAR, radius),
                    "Heart" => (HEART, radius),
                    _ => (
                        [CLUB, DIAMOND, SPADE, HEART][(r() * 4.) as usize],
                        radius * 0.8,
                    ),
                };
                points.extend(path.iter().map(|&(x, y)| (x * scale, y * scale)));
                if points.first() != points.last() {
                    points.push(points[0]);
                }
            }
            _ => return None,
        }
        Some(shape)
    }
    fn advance(&mut self, speed: f64) {
        let (x, y) = self.points[self.segment];
        let (u, v) = self.points[self.segment + 1];
        let length = ((u - x) * (u - x) + (v - y) * (v - y)).sqrt();
        self.progress += if length > 0.1 { speed / length } else { 1. };
        while self.progress >= 1. {
            self.progress -= 1.;
            self.segment += 1;
            if self.segment == self.points.len() - 1 {
                self.active = false;
                self.finished = true;
                break;
            }
        }
    }
    fn trace(&self, c: &mut Canvas, color: &str, flash: f64) -> Option<Point> {
        c.save();
        c.translate(self.cx, self.cy);
        c.rotate(self.angle);
        let end = if self.active {
            self.segment
        } else {
            self.points.len() - 1
        };
        let (x, y) = self.points[0];
        c.begin();
        c.move_to(x, y);
        for &(x, y) in &self.points[1..=end] {
            c.line_to(x, y);
        }
        let tip = if self.active {
            let (x, y) = self.points[end];
            let (u, v) = self.points[end + 1];
            let px = x + (u - x) * self.progress;
            let py = y + (v - y) * self.progress;
            if end == 0 {
                c.move_to(x, y)
            } else {
                c.line_to(x, y)
            }
            c.line_to(px, py);
            let (s, k) = self.angle.sin_cos();
            Some((k * px - s * py + self.cx, s * px + k * py + self.cy))
        } else {
            if self.closed {
                c.close();
            }
            None
        };
        c.stroke(color);
        if self.closed && !self.active && flash > 0.1 {
            c.fill(&rgba(255., 255., 255., flash * 0.7));
        }
        c.restore();
        tip
    }
}
impl Kernel {
    fn spawn(&mut self, h: &Host, impact: f64) {
        let active = !self.shapes.iter().any(|s| s.active);
        if let Some(s) = Shape::spawn(h, impact, active) {
            self.shapes.push(s);
        }
    }
    fn activate(&mut self) {
        if let Some(s) = self
            .shapes
            .iter_mut()
            .rev()
            .find(|s| !s.finished && !s.active)
        {
            s.active = true;
        }
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.spawn(h, 0.);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let num = |key| h.num(key).round();
        let bass = if h.flag("soundResponsive") {
            h.audio().freq[2..5]
                .iter()
                .map(|v| v.trunc().rem_euclid(256.))
                .sum::<f64>()
                / 3.
                / 255.
        } else {
            0.
        };
        let sens = num("bassSensitivity") / 100.;
        let threshold = (1. - sens) * 0.5 + 0.1;
        let hit = bass > threshold && self.bass <= threshold;
        self.bass = bass;
        if hit {
            self.momentum = 1.;
        }
        self.momentum *= 0.9;
        let impact = bass * sens;
        c.op = "source-over".into();
        c.fill_rect(
            0.,
            0.,
            320.,
            200.,
            &rgba(0., 0., 0., 1. - num("trailAmount") / 100.),
        );
        c.op = "lighter".into();
        let intensity = 0.5 + 0.5 * impact + self.momentum * 0.5;
        let width = num("baseLaserWidth") + 4. * impact;
        let origins: &[Point] = match h.text("originMode") {
            "Top" => &[(160., 0.)],
            "Bottom" => &[(160., 200.)],
            "Corners" => &[(0., 0.), (320., 0.), (320., 200.), (0., 200.)],
            _ => &[(160., 100.)],
        };
        let limit = num("laserCount") as usize;
        let sweep = num("sweepSpeed") / 100.;
        let scarcity = (1. - self.shapes.len() as f64 / limit as f64).max(0.1);
        let random = self.shapes.len() < limit && h.random() < (0.01 + sweep * 0.03) * scarcity;
        if hit || random {
            if self.shapes.len() >= limit && !self.shapes.is_empty() {
                self.shapes.remove(0);
            }
            if self.shapes.len() < limit {
                self.spawn(h, impact);
            }
        }
        let target = sweep * sweep * 2. + 1.;
        let rotation = num("rotationSpeed") / 1000.;
        let ramp = Ramp::new(h, "customColor1", "customColor2");
        let phase = self.frame * 0.01 * (num("colorSpeed") / 1000.);
        let flash = if h.flag("bassFillFlash") {
            self.momentum
        } else {
            0.
        };
        for i in (0..self.shapes.len()).rev() {
            let decay = 0.0015 + 0.003 * (self.shapes.len() as f64 / limit as f64);
            let shape = &mut self.shapes[i];
            let active = shape.active;
            if active {
                shape.advance(target + target * bass * sens * 2.);
            }
            shape.angle += shape.spin * rotation;
            shape.life -= decay;
            if shape.life <= 0. {
                let was_active = shape.active;
                self.shapes.remove(i);
                if was_active {
                    self.activate();
                }
                continue;
            }
            if active && shape.finished {
                self.activate();
            }
            let shape = &self.shapes[i];
            let q = (phase + shape.offset) % 1.;
            let [r, g, b] = ramp
                .at(if ramp.custom {
                    q.clamp(0., 1.)
                } else {
                    (q + 1.) % 1.
                })
                .map(f64::round);
            let alpha = intensity * shape.life;
            c.width = width;
            if let Some((x, y)) = shape.trace(c, &rgba(r, g, b, alpha), flash) {
                let color = rgba(r, g, b, alpha * 0.6);
                c.width = (width * 0.5).max(1.);
                for &(u, v) in origins {
                    c.begin();
                    c.move_to(u, v);
                    c.line_to(x, y);
                    c.stroke(&color);
                }
                if h.flag("drawSparkles") && h.random() < 1. {
                    let a = h.random() * PI * 2.;
                    let speed = h.random() + 0.5;
                    self.sparks.push(Spark {
                        x,
                        y,
                        vx: a.cos() * speed,
                        vy: a.sin() * speed,
                        life: 1.,
                    });
                }
            }
        }
        if !self.shapes.iter().any(|s| s.active) {
            self.activate();
        }
        c.width = 3.;
        for s in self.sparks.iter_mut().rev() {
            s.life -= 0.02;
            s.x += s.vx;
            s.y += s.vy;
            if s.life > 0. {
                c.begin();
                c.move_to(s.x, s.y);
                c.line_to(s.x - s.vx * 10., s.y - s.vy * 10.);
                c.stroke(&rgba(255., 255., 255., s.life));
            }
        }
        self.sparks.retain(|s| s.life > 0.);
        self.frame += 1.;
    }
}
