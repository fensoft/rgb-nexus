#[derive(Default)]
struct Kernel {
    frame: f64,
    hue: f64,
    seed: Sequence,
    field: Vec<usize>,
    particles: Vec<Particle>,
}

// This effect owns a separate Date.now()-seeded random sequence.
#[derive(Default)]
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> f64 {
        self.0 = self.0 * 16807 % 2147483647;
        (self.0 - 1) as f64 / 2147483646.0
    }
}

fn noise(table: &[usize], x: f64, y: f64, z: f64) -> f64 {
    const G: f64 = 1.0 / 6.0;
    let skew = (x + y + z) * (1.0 / 3.0);
    let cell = [x, y, z].map(|v| (v + skew).floor());
    let t = (cell[0] + cell[1] + cell[2]) * G;
    let [i, j, k] = cell.map(|v| (v as i32 & 255) as usize);
    let (a, b, c) = (x - cell[0] + t, y - cell[1] + t, z - cell[2] + t);
    // Rank axes to select the two intermediate vertices of the simplex.
    let rank = [
        usize::from(a >= b) + usize::from(a >= c),
        usize::from(b > a) + usize::from(b >= c),
        usize::from(c > a) + usize::from(c > b),
    ];
    let mut total = 0.0;
    for corner in 0..4 {
        let [dx, dy, dz] = rank.map(|r| usize::from(r + corner >= 3));
        let shift = corner as f64 * G;
        let (u, v, w) = (
            a - dx as f64 + shift,
            b - dy as f64 + shift,
            c - dz as f64 + shift,
        );
        let fade = 0.6 - u * u - v * v - w * w;
        if fade < 0.0 {
            continue;
        }
        let gradient = table[i + dx + table[j + dy + table[k + dz]]] % 12;
        let (p, q) = match gradient / 4 {
            0 => (u, v),
            1 => (u, w),
            _ => (v, w),
        };
        let dot =
            (if gradient & 1 == 0 { p } else { -p }) + (if gradient & 2 == 0 { q } else { -q });
        let square = fade * fade;
        total += square * square * dot;
    }
    total * 32.0
}

fn static_tone(color: &str) -> [f64; 3] {
    let [r, g, b] = hex(color).map(|c| c / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return [0.0, 0.0, l * 100.0];
    }
    let d = max - min;
    let s = d / if l > 0.5 { 2.0 - max - min } else { max + min };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0 * 360.0, s * 100.0, l * 100.0]
}

struct Particle {
    x: f64,
    y: f64,
    prev_x: f64,
    prev_y: f64,
    vx: f64,
    vy: f64,
    age: f64,
    life: f64,
    color: usize,
}

impl Particle {
    fn spawn(seed: &mut Sequence, choices: usize) -> Self {
        let x = (seed.next() * 320.0).floor();
        let y = (seed.next() * 200.0).floor();
        let life = 1000.0 + seed.next() * 9000.0;
        let color = if choices == 0 {
            0
        } else {
            (seed.next() * choices as f64) as usize
        };
        Self {
            x,
            y,
            prev_x: x,
            prev_y: y,
            vx: 0.0,
            vy: 0.0,
            age: 0.0,
            life,
            color,
        }
    }

    fn step(&mut self, seed: &mut Sequence, field: &[usize], z: f64, force: f64, step: f64) {
        let angle = seed.next() * std::f64::consts::TAU;
        let magnitude = seed.next() / 4.0;
        let (u, v) = (self.x / 100.0, self.y / 100.0);
        self.vx += (magnitude * angle.sin() + noise(field, u, v, -z)) * force;
        self.vy += (magnitude * angle.cos() + noise(field, u, v, z)) * force;
        self.prev_x = self.x;
        self.prev_y = self.y;
        self.x += self.vx * step;
        self.y += self.vy * step;
        self.vx *= 0.94;
        self.vy *= 0.94;
        if self.x > 320.0 {
            self.x = 0.0;
        } else if self.x < 0.0 {
            self.x = 320.0;
        } else if self.y > 200.0 {
            self.y = 0.0;
        } else if self.y < 0.0 {
            self.y = 200.0;
        } else {
            return;
        }
        self.prev_x = self.x;
        self.prev_y = self.y;
    }
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.seed.0 = h.now as u64 % 2147483647;
        if self.seed.0 == 0 {
            self.seed.0 = 2147483646;
        }
        self.field = PERMUTATION
            .iter()
            .map(|&v| v as usize ^ (self.seed.next() * 255.0) as usize)
            .collect();
        self.field.extend_from_within(..);
        // The script's buffer is opaque from initialization onwards, and
        // copied 1:1 to the output, so the main surface can hold the trails.
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "#000");
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        self.frame += 1.0;
        let mode = h.text("colorMode");
        let stops = palette(mode);
        let choices = if matches!(mode, "Static" | "Color Cycle") {
            0
        } else {
            stops.len()
        };
        let count = h.num("particleCount") as usize;
        self.particles
            .resize_with(count, || Particle::spawn(&mut self.seed, choices));
        let audio = if h.flag("soundResponsive") {
            h.audio()
                .freq
                .iter()
                .map(|&v| (v as i32 as i8 as f64).abs())
                .sum::<f64>()
                / (200.0 * 128.0)
        } else {
            0.0
        };
        let force = if audio > 0.01 {
            1.0 + audio * (h.num("responsiveness") / 10.0)
        } else {
            1.0
        };
        let step = h.num("speed") / 40.0;
        let z = self.frame * 0.01;
        let mut order = Vec::with_capacity(stops.len());
        for p in &mut self.particles {
            if p.age > p.life {
                *p = Particle::spawn(&mut self.seed, choices);
            } else {
                p.age += 1.0;
            }
            p.step(&mut self.seed, &self.field, z, force, step);
            if !order.contains(&p.color) {
                order.push(p.color);
            }
        }
        c.op = "source-over".into();
        c.fill_rect(
            0.0,
            0.0,
            320.0,
            200.0,
            &rgba(0.0, 0.0, 0.0, 1.0 - h.num("trailAmount") / 100.0),
        );
        c.op = "lighter".into();
        c.width = 1.0;
        let opacity = h.num("particleOpacity") / 100.0;
        for index in order {
            let [hue, sat, light] = match mode {
                "Color Cycle" => [self.hue, 75.0, 50.0],
                "Static" => static_tone(h.text("staticColor")),
                _ => [stops[index][0], stops[index][1], 50.0],
            };
            c.begin();
            for p in self.particles.iter().filter(|p| p.color == index) {
                c.move_to(p.prev_x, p.prev_y);
                c.line_to(p.x, p.y);
            }
            c.stroke(&format!("hsla({hue},{sat}%,{light}%,{opacity})"));
        }
        self.hue = (self.hue + 0.5) % 360.0;
    }
}
