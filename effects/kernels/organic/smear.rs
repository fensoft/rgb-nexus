const WIDTH: usize = 40;
const HEIGHT: usize = 25;
#[derive(Default)]
struct Kernel {
    current: Painting,
    previous: Option<Painting>,
    fraction: f64,
    part: usize,
    snapshot: Vec<Color>,
}
#[derive(Default)]
struct Painting {
    paint: Vec<Color>,
    brushes: Vec<Brush>,
    rng: Mulberry,
    stroke: usize,
    age: usize,
}
struct Brush {
    x0: f64,
    y0: f64,
    dx: f64,
    dy: f64,
    half_width: f64,
    speed: f64,
    travel: f64,
    base: Color,
    bristles: [Color; 24],
}
fn pigment(s: &str) -> Color {
    hex(s).map(f64::sqrt)
}
// The script stores simulated pigment and the presentation grid in Float32Arrays.
fn store(x: f64) -> f64 {
    f64::from(x as f32)
}
impl Painting {
    fn new(h: &Host) -> Self {
        let mut sim = Self {
            paint: vec![pigment(h.text("ground")).map(store); WIDTH * HEIGHT],
            rng: Mulberry((h.num("seed") * 31. + 5.) as u32),
            ..Default::default()
        };
        sim.spawn(h, 150.);
        sim.spawn(h, 40.);
        sim
    }
    fn spawn(&mut self, h: &Host, travel: f64) {
        let n = self.stroke;
        self.stroke += 1;
        let base = pigment(h.text(["paint1", "paint2", "paint3"][(n + n / 3) % 3]));
        let sign = if n % 2 == 0 { 1. } else { -1. };
        let angle = (self.rng.next() - 0.5) * 0.8;
        let (dx, dy) = (sign * angle.cos(), sign * angle.sin());
        let half_width = 44. + self.rng.next() * 26.;
        let y = 25. + self.rng.next() * 150.;
        // The script draws a bristle-noise offset, but never seeds its 1D
        // noise table, so all samples in this revision are zero.
        self.rng.next();
        self.brushes.push(Brush {
            x0: 160. - dx * 210.,
            y0: y - dy * 210.,
            dx,
            dy,
            half_width,
            speed: 0.85 + self.rng.next() * 0.3,
            travel,
            base,
            bristles: [base; 24],
        });
    }
    fn advance(&mut self, h: &Host) {
        let g = pigment(h.text("ground"));
        for b in self.brushes.iter_mut().rev() {
            b.travel += 94. / 60. * b.speed;
            if b.travel <= 420. {
                b.stroke(&mut self.paint, g, h.num("smear") * 0.0016);
            }
        }
        self.brushes.retain(|b| b.travel <= 420.);
        if self.brushes.last().is_none_or(|b| b.travel > 150.) {
            self.spawn(h, 0.);
        }
        if self.age % 2 == 0 {
            // The diffusion stencil is intentionally in place and row-major.
            let p = &mut self.paint;
            for y in 1..HEIGHT - 1 {
                for x in 1..WIDTH - 1 {
                    let i = y * WIDTH + x;
                    for (j, &ground) in g.iter().enumerate() {
                        let n =
                            (p[i - 1][j] + p[i + 1][j] + p[i - WIDTH][j] + p[i + WIDTH][j]) * 0.25;
                        let v = p[i][j];
                        p[i][j] = store(v + ((n - v) * 0.0225 + (ground - v) * 0.0007));
                    }
                }
            }
            p.copy_within(WIDTH..2 * WIDTH, 0);
            p.copy_within(
                (HEIGHT - 2) * WIDTH..(HEIGHT - 1) * WIDTH,
                (HEIGHT - 1) * WIDTH,
            );
            for row in p.chunks_exact_mut(WIDTH) {
                row[0] = row[1];
                row[WIDTH - 1] = row[WIDTH - 2];
            }
        }
        self.age += 1;
    }
}
impl Brush {
    fn stroke(&mut self, paint: &mut [Color], ground: Color, pick: f64) {
        let (x, y) = (
            self.x0 + self.dx * self.travel,
            self.y0 + self.dy * self.travel,
        );
        let hw = self.half_width;
        for (i, s) in self.bristles.iter_mut().enumerate() {
            let w = ((i as f64 + 0.5) / 24. * 2. - 1.) * hw;
            let col = ((x - self.dy * w) / 8.) as i32;
            let row = ((y + self.dx * w) / 8.) as i32;
            if !(0..40).contains(&col) || !(0..25).contains(&row) {
                continue;
            }
            let p = paint[row as usize * WIDTH + col as usize];
            let diff = p
                .iter()
                .zip(ground)
                .map(|(a, b)| (a - b).abs())
                .sum::<f64>();
            let weight = pick * (diff / 14.).clamp(0., 1.);
            for j in 0..3 {
                s[j] += (p[j] - s[j]) * weight;
                s[j] += (self.base[j] - s[j]) * 0.006;
            }
        }
        let load = 1. - 0.6 * (self.travel / 420.).powf(1.2);
        let r = hw + 10.;
        for row in ((y - r) / 8.) as usize..=(((y + r) / 8.) as usize).min(HEIGHT - 1) {
            for col in ((x - r) / 8.) as usize..=(((x + r) / 8.) as usize).min(WIDTH - 1) {
                let (rx, ry) = ((col as f64 + 0.5) * 8. - x, (row as f64 + 0.5) * 8. - y);
                let u = (rx * self.dx + ry * self.dy) / (hw * 0.5);
                let w = ry * self.dx - rx * self.dy;
                let aw = w.abs() / hw - 0.15;
                if u.abs() > 1. || aw > 1. {
                    continue;
                }
                let edge = ((aw * aw) * (aw * aw) + (u * u) * (u * u)).sqrt().sqrt();
                let a = (load * 1.5 * 4.).clamp(0., 1.) * smooth(1., 0.45, edge) * 0.45;
                let k = (((w / hw * 0.5 + 0.5) * 24.) as usize).min(23);
                let tone = 1. - 0.5 * 0.06 - 0.5 * 0.12;
                for (v, s) in paint[row * WIDTH + col].iter_mut().zip(self.bristles[k]) {
                    *v = store(*v + (s * tone - *v) * a);
                }
            }
        }
    }
}
fn spline(i: usize, size: usize) -> [(usize, f64); 3] {
    let f = ((i as f64 + 0.5) * 0.5 - 0.5).max(0.);
    let j = f as usize;
    let t = f.fract();
    [
        (j.saturating_sub(1), 0.5 * (1. - t) * (1. - t)),
        (j, 0.5 + t - t * t),
        ((j + 1).min(size - 1), 0.5 * t * t),
    ]
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.current = Painting::new(h);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let speed = h.num("speed");
        if speed > 0. {
            self.fraction += (150. + speed * 8.) / 470.;
        }
        while self.fraction >= 0.999999 {
            self.fraction -= 1.;
            self.current.advance(h);
            if let Some(old) = &mut self.previous {
                old.advance(h);
                if old.age >= 1140 {
                    self.previous = None;
                }
            }
            if self.current.age >= 960 {
                self.previous = Some(std::mem::replace(&mut self.current, Painting::new(h)));
            }
        }
        if self.part == 0 {
            let w = smooth(0., 180., self.current.age as f64);
            self.snapshot.clear();
            for (i, &p) in self.current.paint.iter().enumerate() {
                self.snapshot.push(std::array::from_fn(|j| {
                    let v = self.previous.as_ref().map_or(p[j], |old| {
                        let v = old.paint[i][j];
                        v + (p[j] - v) * w
                    });
                    store(v * v)
                }));
            }
        }
        // Only this quarter of the rows changes on the persistent surface.
        for y in (self.part..50).step_by(4) {
            let rows = spline(y, HEIGHT);
            for x in 0..80 {
                let cols = spline(x, WIDTH);
                let mut color = [0.; 3];
                for (row, wy) in rows {
                    let mut line = [0.; 3];
                    for (col, wx) in cols {
                        for (v, s) in line.iter_mut().zip(self.snapshot[row * WIDTH + col]) {
                            *v += s * wx;
                        }
                    }
                    for j in 0..3 {
                        color[j] += line[j] * wy;
                    }
                }
                c.put(x as f64, y as f64, color.map(byte));
            }
        }
        self.part = (self.part + 1) % 4;
    }
}
