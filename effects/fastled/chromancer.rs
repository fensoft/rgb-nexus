// Rust port of https://github.com/FastLED/FastLED at aa69975f6f463b1c1287cdb22e643710f03c5714.
// Copyright (c) 2013 FastLED. MIT; see LICENSE.upstream.
// examples/Chromancer/{Chromancer.ino,ripple.h,mapping.h,detail.h,screenmap.json.h}.
// Original Chromance by Zack Freedman, copyright (c) Voidstar Lab LLC 2021.
// FastLED autonomous mode: random, cube and starburst pulses + simulated biometrics.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "fastled:chromancer",
    name: "Chromancer",
    source: "FastLED",
    sha256: Some("e74ba74698899c4a59f4b509fca60a2be63db300b493ed10dc1b2e7192979e73"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("decay", "Trail retention (%)", "number", 80, 100, 97),
        Parameter::new("biometrics", "Simulated biometrics", "boolean", 0, 1, 1),
        Parameter::new("starburst", "Starburst pulses", "boolean", 0, 1, 1),
    ],
    create: || Box::<Chromancer>::default(),
};

const NODES: [[i8; 6]; 25] = [
    [-1, -1, 1, -1, 0, -1],
    [-1, -1, 3, -1, 2, -1],
    [-1, -1, 5, -1, 4, -1],
    [-1, 0, 6, 12, -1, -1],
    [-1, 2, 8, 14, 7, 1],
    [-1, 4, 10, 16, 9, 3],
    [-1, -1, -1, 18, 11, 5],
    [-1, 7, -1, 13, -1, 6],
    [-1, 9, -1, 15, -1, 8],
    [-1, 11, -1, 17, -1, 10],
    [12, -1, 19, -1, -1, -1],
    [14, -1, 21, -1, 20, -1],
    [16, -1, 23, -1, 22, -1],
    [18, -1, -1, -1, 24, -1],
    [13, 20, 25, 29, -1, -1],
    [15, 22, 27, 31, 26, 21],
    [17, 24, -1, 33, 28, 23],
    [-1, 26, -1, 30, -1, 25],
    [-1, 28, -1, 32, -1, 27],
    [29, -1, 34, -1, -1, -1],
    [31, -1, 36, -1, 35, -1],
    [33, -1, -1, -1, 37, -1],
    [30, 35, 38, -1, -1, 34],
    [32, 37, -1, -1, 39, 36],
    [-1, 39, -1, -1, -1, 38],
];
const ENDS: [[usize; 2]; 40] = [
    [0, 3],
    [0, 4],
    [1, 4],
    [1, 5],
    [2, 5],
    [2, 6],
    [3, 7],
    [4, 7],
    [4, 8],
    [5, 8],
    [5, 9],
    [6, 9],
    [3, 10],
    [7, 14],
    [4, 11],
    [8, 15],
    [5, 12],
    [9, 16],
    [6, 13],
    [10, 14],
    [11, 14],
    [11, 15],
    [12, 15],
    [12, 16],
    [13, 16],
    [14, 17],
    [15, 17],
    [15, 18],
    [16, 18],
    [14, 19],
    [17, 22],
    [15, 20],
    [18, 23],
    [16, 21],
    [19, 22],
    [20, 22],
    [20, 23],
    [21, 23],
    [22, 24],
    [23, 24],
];
const BORDER: [usize; 10] = [0, 1, 2, 3, 6, 10, 13, 19, 21, 24];
// Use actual array length, not the sketch's one-past-the-end count of 8.
const CUBES: [usize; 7] = [7, 8, 9, 11, 12, 17, 18];
// ledAssignments mapped via each strip's screenmap.json.h XY, normalized
// to the 22x6 grid (nearest cell; flip Y). Preserve all 560 LEDs until sampling.
const GRID: [[usize; 14]; 40] = [
    [43, 43, 20, 20, 20, 20, 19, 19, 19, 19, 18, 18, 18, 18],
    [36, 36, 15, 15, 15, 15, 16, 16, 16, 16, 17, 17, 17, 17],
    [36, 36, 13, 13, 13, 13, 12, 12, 12, 12, 11, 11, 11, 11],
    [29, 29, 8, 8, 8, 8, 9, 9, 9, 9, 10, 10, 10, 10],
    [29, 29, 6, 6, 6, 6, 5, 5, 5, 5, 4, 4, 4, 4],
    [22, 22, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3],
    [40, 40, 40, 40, 41, 41, 41, 41, 42, 42, 42, 42, 43, 43],
    [25, 25, 25, 25, 24, 24, 24, 24, 23, 23, 23, 23, 22, 22],
    [33, 33, 33, 33, 34, 34, 34, 34, 35, 35, 35, 35, 36, 36],
    [32, 32, 32, 32, 31, 31, 31, 31, 30, 30, 30, 30, 29, 29],
    [26, 26, 26, 26, 27, 27, 27, 27, 28, 28, 28, 28, 29, 29],
    [39, 39, 39, 39, 38, 38, 38, 38, 37, 37, 37, 37, 36, 36],
    [65, 65, 65, 65, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43],
    [47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 47, 25, 25, 25],
    [58, 58, 58, 58, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36],
    [55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 33, 33, 33],
    [51, 51, 51, 51, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29],
    [62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 62, 40, 40, 40],
    [44, 44, 44, 44, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22],
    [62, 62, 62, 62, 63, 63, 63, 63, 64, 64, 64, 64, 65, 65],
    [48, 48, 48, 48, 49, 49, 49, 49, 50, 50, 50, 50, 51, 51],
    [54, 54, 54, 54, 53, 53, 53, 53, 52, 52, 52, 52, 51, 51],
    [55, 55, 55, 55, 56, 56, 56, 56, 57, 57, 57, 57, 58, 58],
    [61, 61, 61, 61, 60, 60, 60, 60, 59, 59, 59, 59, 58, 58],
    [47, 47, 47, 47, 46, 46, 46, 46, 45, 45, 45, 45, 44, 44],
    [73, 73, 72, 72, 72, 72, 71, 71, 71, 71, 70, 70, 70, 70],
    [99, 99, 99, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77],
    [73, 73, 74, 74, 74, 74, 75, 75, 75, 75, 76, 76, 76, 76],
    [80, 80, 81, 81, 81, 81, 82, 82, 82, 82, 83, 83, 83, 83],
    [91, 91, 91, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69, 69],
    [95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 73, 73, 73, 73],
    [80, 80, 79, 79, 79, 79, 78, 78, 78, 78, 77, 77, 77, 77],
    [
        102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 80, 80, 80, 80,
    ],
    [106, 106, 106, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84],
    [95, 95, 94, 94, 94, 94, 93, 93, 93, 93, 92, 92, 92, 92],
    [95, 95, 96, 96, 96, 96, 97, 97, 97, 97, 98, 98, 98, 98],
    [
        102, 102, 101, 101, 101, 101, 100, 100, 100, 100, 99, 99, 99, 99,
    ],
    [
        102, 102, 103, 103, 103, 103, 104, 104, 104, 104, 105, 105, 105, 105,
    ],
    [
        120, 120, 120, 120, 119, 119, 119, 119, 118, 118, 118, 118, 95, 95,
    ],
    [
        121, 121, 121, 121, 122, 122, 122, 122, 123, 123, 123, 123, 102, 102,
    ],
];

fn random(rng: &mut u32, limit: usize) -> usize {
    *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*rng as u64 * limit as u64) >> 32) as usize
}

// Adafruit_DotStar_ColorHSV at full value and saturation. Ripple::renderLed
// intentionally decodes the packed color green-first.
fn hue_color(hue: usize) -> Color {
    let n = (((hue & 65535) * 1530 + 32768) >> 16) % 1530;
    let v = (n % 255) as u8;
    match n / 255 {
        0 => [v, 255, 0],
        1 => [255, 255 - v, 0],
        2 => [255, 0, v],
        3 => [255 - v, 0, 255],
        4 => [0, v, 255],
        _ => [0, 255, 255 - v],
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Place {
    Start(usize, usize),
    Node(usize, usize),
    Beam(usize, i8, i8),
}

struct Ripple {
    place: Place,
    color: Color,
    born: u64,
    lifespan: u64,
    speed: f32,
    pressure: f32,
    behavior: usize,
}
impl Ripple {
    fn new(
        born: u64,
        node: usize,
        dir: usize,
        color: Color,
        speed: f32,
        lifespan: u64,
        behavior: usize,
    ) -> Self {
        Self {
            place: Place::Start(node, dir),
            color,
            born,
            lifespan,
            speed,
            pressure: 0.,
            behavior,
        }
    }
    fn exit(&self, node: usize, entry: usize, rng: &mut u32) -> usize {
        let open = |offset| NODES[node][(entry + offset) % 6] >= 0;
        if self.behavior >= 3 {
            let order = if self.behavior == 3 {
                [1, 2, 3, 4, 5]
            } else {
                [5, 4, 3, 2, 1]
            };
            for offset in order {
                if open(offset) {
                    return (entry + offset) % 6;
                }
            }
        } else {
            if self.behavior == 0 && open(3) {
                return (entry + 3) % 6;
            }
            let order = if self.behavior == 2 { [1, 2] } else { [2, 1] };
            for left in order {
                let right = 6 - left;
                let offset = match (open(left), open(right)) {
                    (true, true) => {
                        if random(rng, 2) == 1 {
                            left
                        } else {
                            right
                        }
                    }
                    (true, false) => left,
                    (false, true) => right,
                    (false, false) => continue,
                };
                return (entry + offset) % 6;
            }
        }
        entry
    }
    fn advance(&mut self, rng: &mut u32) {
        let (node, dir) = match self.place {
            Place::Start(n, d) => (n, d),
            Place::Node(n, d) => (n, self.exit(n, d, rng)),
            Place::Beam(beam, pos, step) => {
                let next = pos + step;
                self.place = if (0..14).contains(&next) {
                    Place::Beam(beam, next, step)
                } else {
                    let n = ENDS[beam][usize::from(step < 0)];
                    let entry = NODES[n].iter().position(|&b| b == beam as i8).unwrap();
                    Place::Node(n, entry)
                };
                return;
            }
        };
        let beam = NODES[node][dir] as usize;
        self.place = if matches!(dir, 0 | 1 | 5) {
            Place::Beam(beam, 0, 1)
        } else {
            Place::Beam(beam, 13, -1)
        };
    }
    fn paint(&self, leds: &mut [[Color; 14]; 40], age: f32) {
        if let Place::Beam(b, p, _) = self.place {
            for (dst, c) in leds[b][p as usize].iter_mut().zip(self.color) {
                let amount = (c as f32 - age * c as f32 / self.lifespan as f32) as i32;
                *dst = (*dst as i32 + amount).clamp(0, 255) as u8;
            }
        }
    }
    fn tick(&mut self, now: u64, rng: &mut u32, leds: &mut [[Color; 14]; 40]) -> bool {
        let age = now.saturating_sub(self.born);
        self.pressure += self.speed - age as f32 * self.speed / self.lifespan as f32;
        if self.pressure < 1. {
            self.paint(leds, age as f32);
        }
        while self.pressure >= 1. {
            self.advance(rng);
            self.pressure -= 1.;
            self.paint(leds, age as f32);
        }
        age < self.lifespan
    }
}

struct Chromancer {
    leds: [[Color; 14]; 40],
    image: [Color; 132],
    ripples: Vec<Ripple>,
    rng: u32,
    decay: f32,
    biometrics: bool,
    starburst: bool,
    last_pulse: u64,
    last_node: usize,
    kind: usize,
    changed: u64,
    heartbeat: u64,
    eda: u64,
}
impl Default for Chromancer {
    fn default() -> Self {
        Self {
            leds: [[[0; 3]; 14]; 40],
            image: [[0; 3]; 132],
            ripples: Vec::with_capacity(30),
            rng: 1,
            decay: 0.97,
            biometrics: true,
            starburst: true,
            last_pulse: 0,
            last_node: 255,
            kind: 255,
            changed: 0,
            heartbeat: 0,
            eda: 0,
        }
    }
}
impl Chromancer {
    fn random(&mut self, limit: usize) -> usize {
        random(&mut self.rng, limit)
    }
    fn pulse(&mut self, now: u64) {
        let base = self.random(65535);
        if self.kind == 255 || now - self.changed >= 30000 {
            loop {
                let kind = self.random(3);
                if kind != self.kind && (kind != 2 || self.starburst) {
                    self.kind = kind;
                    self.changed = now;
                    break;
                }
            }
        }
        let node = if self.kind == 2 {
            15
        } else {
            loop {
                let n = if self.kind == 1 {
                    CUBES[self.random(CUBES.len())]
                } else {
                    self.random(25)
                };
                if !BORDER.contains(&n) && n != self.last_node {
                    break n;
                }
            }
        };
        self.last_node = node;
        let behavior = if self.kind == 0 {
            1
        } else {
            3 + self.random(2)
        };
        for dir in 0..6 {
            if self.ripples.len() == 30 || NODES[node][dir] < 0 {
                continue;
            }
            let (hue, speed, lifetime) = match self.kind {
                0 => (base, 0.5 + self.random(100) as f32 * 0.002, 3000),
                1 => (base, 0.5, 2000),
                _ => (base + (65535 / 6) * dir, 0.65, 1500),
            };
            self.ripples.push(Ripple::new(
                now,
                node,
                dir,
                hue_color(hue),
                speed,
                lifetime,
                behavior,
            ));
        }
        self.last_pulse = now;
    }
    fn simulate(&mut self, now: u64) {
        if now >= self.heartbeat {
            for dir in 0..6 {
                if self.ripples.len() == 30 {
                    break;
                }
                let speed = 0.4 + self.random(100) as f32 * 0.001;
                self.ripples
                    .push(Ripple::new(now, 15, dir, [17, 238, 17], speed, 1000, 0));
            }
            self.heartbeat = now + 600 + self.random(200) as u64;
        }
        if now >= self.eda {
            for _ in 0..10 {
                if self.ripples.len() == 30 {
                    break;
                }
                let node = BORDER[self.random(10)];
                let dir = loop {
                    let d = self.random(6);
                    if NODES[node][d] >= 0 {
                        break d;
                    }
                };
                let speed = 2. + self.random(100) as f32 * 0.005;
                self.ripples
                    .push(Ripple::new(now, node, dir, [17, 17, 238], speed, 300, 2));
            }
            self.eda = now + 1000 + self.random(10000) as u64;
        }
    }
}

impl Effect for Chromancer {
    fn configure_pattern(&mut self, p: &[f64], seed: Option<u32>) {
        self.decay = p[0] as f32 / 100.;
        self.biometrics = p[1] != 0.;
        self.starburst = p[2] != 0.;
        self.rng = seed.unwrap_or(1);
    }
    fn update(&mut self, ctx: &Context) {
        let now = ctx.now_ms as u64;
        for rgb in self.leds.iter_mut().flatten() {
            *rgb = rgb.map(|c| (c as f32 * self.decay) as u8);
        }
        self.ripples
            .retain_mut(|r| r.tick(now, &mut self.rng, &mut self.leds));
        self.image.fill([0; 3]);
        for (&idx, src) in GRID.iter().flatten().zip(self.leds.iter().flatten()) {
            for (dst, &c) in self.image[idx].iter_mut().zip(src) {
                *dst = (*dst).max(c);
            }
        }
        if now >= 5000 {
            if now.saturating_sub(self.last_pulse) >= 2000 {
                self.pulse(now);
            }
            if self.biometrics {
                self.simulate(now);
            }
        }
    }
    fn render(&self, p: Point) -> Color {
        self.image[p.i as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn straight_ripple_passes_through_node_before_entering_next_beam() {
        let mut r = Ripple::new(0, 15, 0, [10, 20, 30], 1., 1000, 0);
        let mut rng = 7;
        r.advance(&mut rng);
        assert_eq!(r.place, Place::Beam(15, 0, 1));
        for _ in 0..14 {
            r.advance(&mut rng);
        }
        assert_eq!(r.place, Place::Node(8, 3));
        r.advance(&mut rng);
        assert!(matches!(r.place, Place::Beam(8 | 9, 0, 1)));
    }
    #[test]
    fn heartbeat_obeys_boot_delay_and_starts_in_all_six_directions() {
        let mut fx = Chromancer::default();
        fx.configure_pattern(&[97., 1., 1.], Some(13));
        for now in [0., 4999.] {
            fx.update(&Context {
                now_ms: now,
                audio: &serde_json::Value::Null,
                clock: [0; 2],
            });
            assert!(fx.ripples.is_empty());
        }
        fx.update(&Context {
            now_ms: 5000.,
            audio: &serde_json::Value::Null,
            clock: [0; 2],
        });
        assert_eq!(
            fx.ripples
                .iter()
                .filter(|r| r.color == [17, 238, 17])
                .count(),
            6
        );
        for n in 1..300 {
            fx.update(&Context {
                now_ms: 5000. + n as f64 * 20.,
                audio: &serde_json::Value::Null,
                clock: [0; 2],
            });
        }
        assert!(fx.image.iter().any(|&rgb| rgb != [0; 3]));
    }
}
