use std::f64::consts::TAU;

#[derive(Default)]
struct Kernel {
    permutation: Vec<usize>,
    previous: f64,
    frame: f64,
    bars: Vec<f64>,
    particles: Vec<Particle>,
    sparks: Vec<Spark>,
    offscreen: Canvas,
    smear: Canvas,
}
#[derive(Default)]
struct Particle {
    bar: usize,
    color: [f64; 3],
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    loose: bool,
    timer: f64,
    bounces: usize,
}
struct Spark {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    size: f64,
    weight: f64,
    bounces: usize,
}
struct Field<'a> {
    permutation: &'a [usize],
    time: f64,
    dt: f64,
    width: f64,
    height: f64,
    gravity: f64,
    turbulence: f64,
    size: f64,
    sparks: usize,
}
impl Field<'_> {
    fn noise(&self, x: f64, y: f64) -> f64 {
        let input = [x, y, self.time * 0.05];
        let skew = input.iter().sum::<f64>() * (1. / 3.);
        let cell = input.map(|v| (v + skew).floor());
        let unskew = cell.iter().sum::<f64>() * (1. / 6.);
        let local: [f64; 3] = std::array::from_fn(|i| input[i] - (cell[i] - unskew));
        let mut order = [0, 1, 2];
        order.sort_by(|&a, &b| local[b].total_cmp(&local[a]));
        let mut offset = [0usize; 3];
        let mut total = 0.;
        let grad = [1., 1., 0., -1., 1., 0., 1., -1., 0., -1., -1., 0., 1., 0.];
        for corner in 0..4 {
            if corner > 0 {
                offset[order[corner - 1]] = 1;
            }
            let [u, v, w]: [f64; 3] =
                std::array::from_fn(|i| local[i] - offset[i] as f64 + corner as f64 * (1. / 6.));
            // Particle EQ uses y*x rather than y*y for its last simplex corner.
            let falloff = 0.6 - u * u - v * (if corner == 3 { u } else { v }) - w * w;
            if falloff <= 0. {
                continue;
            }
            let mut index = 0;
            for i in (0..3).rev() {
                index =
                    self.permutation[((cell[i] as i64 as usize & 255) + offset[i] + index) & 255];
            }
            let k = index % 12;
            let f = falloff * falloff;
            total += f * f * (grad[k] * u + grad[k + 1] * v + grad[k + 2] * w);
        }
        total * 32.
    }
    fn spawn(&self, h: &Host, bar: usize, n: usize) -> Particle {
        let x = bar as f64 * self.width + h.random() * self.width;
        let y = self.height - self.size * 3.;
        let v = 1. - y / self.height;
        let u = bar as f64 / n as f64;
        let color = if h.text("colorMode") == "Static" {
            hex(h.text("staticColor"))
        } else {
            let hue = match h.text("colorMode") {
                "Vertical Gradient" => u * 0.5 + v * 0.5,
                "Vaporwave" => u * 0.3 + 0.75 + v * 0.1,
                "Ocean" => u * 0.3 + 0.5 + v * 0.1,
                "Heat" => u * 0.17 + v * 0.05,
                "Pastel" => u + v * 0.1,
                "Cyberpunk" => u * 0.5 + 0.7,
                "Forest" => u * 0.3 + 0.25,
                "Neon" => u * 0.8,
                _ => u,
            } % 1.;
            // Degrees are converted to sectors only after the multiply by 360.
            let sector = hue * 360. / 60.;
            let i = sector.floor();
            let f = sector - i;
            let up = 1. - (1. - f);
            let down = 1. - f;
            match i as usize {
                0 => [1., up, 0.],
                1 => [down, 1., 0.],
                2 => [0., 1., up],
                3 => [0., down, 1.],
                4 => [up, 0., 1.],
                _ => [1., 0., down],
            }
            .map(|v| (v * 255.).round())
        };
        Particle {
            x,
            y,
            bar,
            color,
            ..Default::default()
        }
    }
    fn step(&self, p: &mut Particle, bar: f64, h: &Host, sparks: &mut Vec<Spark>) {
        if p.timer > 0. {
            p.timer -= self.dt * 1000.;
        }
        let left = p.bar as f64 * self.width;
        let right = left + self.width - self.size;
        let floor = if p.loose { self.height } else { bar };
        let scale = (100. - self.turbulence) * 0.005 + 0.001;
        let x = p.x * scale;
        let y = p.y * scale;
        let factor = self.turbulence / 100.;
        if p.y + self.size > floor {
            p.vy -= ((p.y + self.size - floor) * 0.5 + self.gravity * 0.5) * self.dt;
        } else {
            p.vy += self.gravity * 0.5 * self.dt;
        }
        p.vy += self.noise(x + 10., y + 5.) * 0.5 * factor;
        p.vx += self.noise(x, y) * factor;
        if !p.loose {
            p.vx += (left + self.width / 2. - p.x) * 0.1 * self.dt;
            p.loose = p.x < left || p.x > right;
        }
        p.vx *= 0.95;
        p.vy *= 0.9;
        p.y += p.vy;
        p.x += p.vx;
        if p.loose && p.y + self.size >= self.height {
            p.y = self.height - self.size;
            if p.vy > 0.5 && p.timer <= 0. {
                p.timer = 500.;
                for _ in 0..self.sparks {
                    let r = || h.random();
                    sparks.push(Spark {
                        x: p.x + self.size / 2.,
                        y: self.height,
                        vx: (r() - 0.5) * (4. + r() * 2.),
                        vy: (r() - 1.) * (2. + r() * 4.),
                        life: 0.5 + r(),
                        size: (r() * (self.size * 1.5)).floor() + 1.,
                        weight: 0.5 + r(),
                        bounces: 0,
                    });
                }
            }
            if p.vy.abs() > 0.1 {
                p.vy *= -0.75;
                p.bounces += 1;
            } else {
                p.vy = 0.;
            }
            p.vx *= 0.8;
        }
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.permutation = (0..256).collect();
        for i in (1..=255).rev() {
            self.permutation
                .swap(i, (h.random() * (i + 1) as f64) as usize);
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let mut dt = ((h.time - self.previous) / 1000.).min(0.033);
        self.previous = h.time;
        if dt <= 0. {
            dt = 1. / 60.;
        }
        let fallback = |key, default| {
            let v = h.num(key);
            if v == 0. {
                default
            } else {
                v
            }
        };
        let n = h.num("barCount") as usize;
        let mirror = h.num("mirrorLine") / 100.;
        let height = 200. * (1. - mirror);
        let size = h.num("particleSize");
        let field = Field {
            permutation: &self.permutation,
            time: self.frame,
            dt,
            width: 320. / n as f64,
            height,
            gravity: fallback("gravity", 20.),
            turbulence: fallback("turbulence", 10.),
            size,
            sparks: h.num("sparkleCount").ceil() as usize,
        };
        if self.bars.is_empty() {
            self.bars.resize(
                n,
                height.min(200. * (1. - fallback("mirrorLine", 20.) / 100.)),
            );
            for i in 0..n {
                for _ in 0..2 {
                    self.particles.push(field.spawn(h, i, n));
                }
            }
        }
        let freq = &h.audio().freq;
        let off = &mut self.offscreen;
        off.fill_rect(
            0.,
            0.,
            320.,
            200.,
            &rgba(0., 0., 0., 1. - h.num("glow") / 100.),
        );
        off.op = "lighter".into();
        let decay = h.num("decaySpeed") / 10. * (dt * 100.);
        let log = h.num("logScale") / 100.;
        for (i, y) in self.bars.iter_mut().enumerate() {
            let vol = freq[i * 200 / n..(i + 1) * 200 / n]
                .iter()
                .map(|&x| (x as i32 as i8 as f64).abs() / 128.)
                .fold(0., f64::max);
            let target = height - vol.powf(log) * height * 0.95;
            let diff = target - *y;
            if diff < 0. {
                *y += diff * 0.2;
            } else if diff > 0.1 {
                *y += diff.min(decay);
            }
            if *y < height - size * 5. && h.random() < 0.2 {
                self.particles.push(field.spawn(h, i, n));
            }
        }
        for p in self.particles.iter_mut().rev() {
            field.step(p, self.bars[p.bar], h, &mut self.sparks);
            let alpha = ((height - p.y + 5.) / 20.).min(1.);
            let r = size / 2.;
            let [red, green, blue] = if p.timer > 0. { [255.; 3] } else { p.color };
            off.begin();
            off.arc(p.x.floor() + r, p.y.floor() + r, r, 0., TAU);
            off.fill(&rgba(red, green, blue, alpha));
        }
        self.particles.retain(|p| {
            p.y <= 220.
                && p.x >= -20.
                && p.x <= 340.
                && !(p.loose && p.bounces > 2 && p.y + size >= height && p.vy.abs() < 0.2)
        });
        for s in self.sparks.iter_mut().rev() {
            s.vy += field.gravity * s.weight * 0.5 * dt;
            s.x += s.vx * dt * 60.;
            s.y += s.vy * dt * 60.;
            s.life -= dt / (s.life * 0.8);
            if s.y + s.size >= height {
                s.y = height - s.size;
                if s.vy > 0.1 {
                    s.vy *= -0.4;
                    s.vx *= 0.8;
                    s.bounces += 1;
                } else {
                    s.vy = 0.;
                }
            }
            if s.life > 0. {
                off.fill_rect(
                    s.x,
                    s.y,
                    s.size,
                    s.size,
                    &rgba(255., 255., 255., (s.life * 2.).min(1.)),
                );
            }
        }
        self.sparks.retain(|s| {
            s.life > 0.
                && s.y <= height + 5.
                && !(s.bounces > 2 && s.y + s.size >= height && s.vy.abs() < 0.2)
        });
        c.fill_rect(0., 0., 320., 200., "black");
        c.draw_image(off, 0., 0., 320., height);
        if mirror > 0. {
            // The compatibility copy routine only consumes the destination rectangle
            // and opacity. Its clip and transform are not applied to image copies.
            let smear = &mut self.smear;
            smear.clear_rect(0., 0., 320., 200.);
            smear.draw_image(off, 0., 0., 320., height);
            let amount = h.num("smearAmount");
            c.save();
            if amount > 0. {
                c.alpha = 1. / 4.5;
                for j in 1..=3 {
                    let offset = j as f64 / 3. * amount;
                    c.draw_image(smear, offset, 0., 320., 200.);
                    c.draw_image(smear, -offset, 0., 320., 200.);
                }
                c.alpha = 1. / 3.;
            } else {
                c.alpha = 0.8;
            }
            c.draw_image(smear, 0., 0., 320., 200.);
            c.restore();
            if amount > 0. {
                let gradient = linear(
                    0.,
                    height,
                    0.,
                    200.,
                    &[
                        (0., "rgba(0,0,0,0)"),
                        (0.8, "rgba(0,0,0,0.8)"),
                        (1., "rgba(0,0,0,1)"),
                    ],
                );
                c.fill_rect(0., height, 320., 200. * mirror, &gradient);
            }
        }
        off.op = "source-over".into();
        off.clear_rect(0., 0., 320., 200.);
        off.draw_image(c, 0., 0., 320., 200.);
        self.frame += 1.;
    }
}
