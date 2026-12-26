#[derive(Default)]
struct Kernel {
    permutation: Vec<usize>,
    z: f64,
}

impl Kernel {
    fn perlin(&self, x: f64, y: f64) -> f64 {
        let [ix, iy, iz] = [x, y, self.z].map(|v| v.floor() as usize & 255);
        let [x, y, z] = [x, y, self.z].map(|v| v - v.floor());
        let hash = |n: usize| self.permutation[n & 255];
        let corner = |i: usize, j: usize, k: usize| {
            let code = hash(ix + i + hash(iy + j + hash(iz + k))) % 12;
            let (x, y, z) = (x - i as f64, y - j as f64, z - k as f64);
            let (u, v) = match code / 4 {
                0 => (x, y),
                1 => (x, z),
                _ => (y, z),
            };
            (if code & 1 == 0 { u } else { -u }) + (if code & 2 == 0 { v } else { -v })
        };
        let fade = |v: f64| v * v * v * (v * (v * 6. - 15.) + 10.);
        let lerp = |a: f64, b: f64, t: f64| (1. - t) * a + t * b;
        let row = |j, k| lerp(corner(0, j, k), corner(1, j, k), fade(x));
        let plane = |j| lerp(row(j, 0), row(j, 1), fade(z));
        lerp(plane(0), plane(1), fade(y))
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        let mut seed = (h.random() * 65536.) as usize;
        if seed < 256 {
            seed |= seed << 8;
        }
        self.permutation = PERM
            .iter()
            .enumerate()
            .map(|(i, &n)| n as usize ^ (if i % 2 == 0 { seed >> 8 } else { seed & 255 }))
            .collect();
        // The script's immediate render uses its own speed. The first
        // RAF clears that image after Studio reinstalls the user controls.
        self.z = 0.02 * (2. / 100.);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        self.z += 0.02 * (h.num("speed") / 100.);
        let width = h.num("dotSize") + 5.;
        let stride = width + h.num("gap");
        c.fill_rect(0., 0., 320., 200., "black");
        let mut x = 0.;
        while x < 320. {
            let mut y = 0.;
            while y < 200. {
                let intensity = self.perlin(y / 200., x / 200.) * 20.;
                let light = ((120. + 0.2 * (intensity * 150.)) / 4.).abs();
                let style = format!("hsla({HUE},100%, {light}%)");
                c.fill_rect(x, y, width, width, &style);
                y += stride;
            }
            x += stride;
        }
    }
}
