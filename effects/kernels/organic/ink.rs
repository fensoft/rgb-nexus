#[derive(Default)]
struct Kernel {
    time: f64,
    slice: usize,
    noise: Vec<f32>,
    drops: Vec<Drop>,
    image: Vec<[u8; 3]>,
}
struct Drop {
    x: f64,
    y: f64,
    radius: f64,
    color: Color,
}
const CYCLE: f64 = 12. * 1.05;
const LIFE: f64 = CYCLE - 0.4;
impl Kernel {
    fn sample(noise: &[f32], x: f64, y: f64) -> f64 {
        let (x, y) = (x + 4096., y + 4096.);
        let (u, v) = (cubic(x.fract()), cubic(y.fract()));
        let (i, j) = (x as usize, y as usize);
        let at = |x: usize, y: usize| f64::from(noise[(x & 63) + 64 * (y & 63)]);
        let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
        a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.image.resize(4000, [0; 3]);
        let seed = h.num("seed");
        let mut rng = Mulberry((seed * 7919. + 13.) as u32);
        self.noise = (0..4096).map(|_| rng.next() as f32).collect();
        for n in 0..6 {
            let mut rng = Mulberry((seed * 613. + n as f64 * 101. + 3.) as u32);
            let x = (n as f64 * 0.6180339 + rng.next() * 0.15 + seed * 0.37) % 1.;
            let y = (n as f64 * 0.381966 + rng.next() * 0.15 + seed * 0.21) % 1.;
            self.drops.push(Drop {
                x: 20. + x * 280.,
                y: 15. + y * 170.,
                radius: 95. + rng.next() * 50.,
                color: hex(h.text(["ink1", "ink2", "ink3"][n % 3])),
            });
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let speed = h.num("speed");
        if speed > 0. {
            self.time += (0.3 + speed / 40.) / 60.;
        }
        self.time -= CYCLE * (self.time / CYCLE).floor();
        let mut active = Vec::with_capacity(6);
        for (i, d) in self.drops.iter().enumerate() {
            let mut age = self.time - i as f64 * (CYCLE / 6.);
            if age < 0. {
                age += CYCLE;
            }
            if age > LIFE {
                continue;
            }
            let gain = smooth(0., 0.6, age) * (1. - smooth(LIFE - 5., LIFE, age));
            let r = d.radius * (1. - (-age / 3.).exp()) + 6.;
            active.push((d, gain, r));
        }
        let water = hex(h.text("water"));
        let amp = 25. + h.num("curl") / 100. * 80.;
        let theta = std::f64::consts::TAU * self.time / CYCLE;
        let offsets = [(0., 0.45), (2.1, 0.45), (4., 0.35), (1., 0.35), (3., 0.25)]
            .map(|(phase, scale)| ((theta + phase).cos() * scale, (theta + phase).sin() * scale));
        let noise = |i: usize, x: f64, y: f64| {
            Self::sample(&self.noise, x + offsets[i].0, y + offsets[i].1)
        };
        for row in (self.slice..50).step_by(8) {
            for col in 0..80 {
                let (x, y) = ((col as f64 + 0.5) * 4., (row as f64 + 0.5) * 4.);
                let u = x + (noise(0, x * 0.018, y * 0.018 + 3.1) - 0.5) * (amp * 2.);
                let v = y + (noise(1, x * 0.018 + 7.7, y * 0.018) - 0.5) * (amp * 2.);
                let qx = u + (noise(2, u * 0.03, v * 0.03) - 0.5) * (amp * 1.4);
                let qy = v + (noise(3, u * 0.03 + 11., v * 0.03) - 0.5) * (amp * 1.4);
                let f = 1. - (noise(4, qx * 0.045, qy * 0.045) * 2. - 1.).abs();
                let fil = f * f * f;
                let mut color = water;
                for &(drop, gain, r) in &active {
                    let (dx, dy) = (qx - drop.x, qy - drop.y);
                    let d2 = dx * dx + dy * dy;
                    if d2 >= r * r {
                        continue;
                    }
                    let env = smooth(r, r * 0.15, d2.sqrt());
                    let density = (env * gain * (0.22 + 0.95 * fil + 0.4 * env)).clamp(0., 0.97);
                    for (ch, ink) in color.iter_mut().zip(drop.color) {
                        *ch += (ink - *ch) * density;
                    }
                }
                self.image[row * 80 + col] = color.map(byte);
            }
        }
        self.slice = (self.slice + 1) % 8;
        if self.slice == 0 {
            for (i, &pixel) in self.image.iter().enumerate() {
                c.put((i % 80) as f64, (i / 80) as f64, pixel);
            }
        }
    }
}
