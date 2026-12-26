// Rust port of https://github.com/wled/WLED at cfd79d91833149bd5f35764eff814a64296c2ccd.
// Copyright (c) 2016-present Christian Schwinne and individual WLED contributors.
// EUPL-1.2-or-later; see LICENSE.upstream.
// wled00/FX.cpp mode_particleSpringy and FXparticleSystem.cpp by DedeHai (Damian Schneider).
// A 22-pixel strip repeated vertically. Temperature gradient from wled00/palettes.cpp.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "wled:ps_springy",
    name: "PS Springy",
    source: "WLED",
    sha256: Some("1b105cfd5f83f95b6e81b2be83684f7d9ed1ae631061703c05faffdbba1e1043"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("speed", "Stiffness", "number", 0, 255, 128),
        Parameter::new("damping", "Damping", "number", 0, 255, 128),
        Parameter::new("density", "Particle density", "number", 0, 255, 128),
        Parameter::new("color", "Hue mode", "number", 0, 255, 0),
        Parameter::new("mode", "Mode / audio band", "number", 0, 31, 23),
        Parameter::new("smear", "Smear", "boolean", 0, 1, 0),
        Parameter::new("xl", "XL", "boolean", 0, 1, 0),
        Parameter::new("reactive", "Audio reactive", "boolean", 0, 1, 0),
    ],
    create: || Box::<Springy>::default(),
};
use crate::compiled::upstream_wled::{add, inverse, palette, random, scale, sin16, smear};

// Output of loadDynamicGradientPalette(temperature_gp).
const TEMPERATURE: [Color; 16] = [
    [15, 111, 186],
    [6, 142, 211],
    [2, 161, 227],
    [16, 181, 239],
    [38, 188, 201],
    [86, 204, 200],
    [139, 219, 176],
    [196, 230, 63],
    [241, 240, 22],
    [254, 222, 30],
    [251, 199, 4],
    [247, 157, 9],
    [243, 114, 15],
    [228, 72, 22],
    [213, 30, 29],
    [151, 38, 35],
];
const MAX: i32 = 22 * 32 - 1;
#[derive(Clone, Default)]
struct Spring {
    x: i32,
    v: i32,
    counter: i32,
}
impl Spring {
    fn push(&mut self, force: i32) {
        let dv = if force.abs() < 16 {
            self.counter += force.abs();
            if self.counter < 16 {
                return;
            }
            self.counter -= 16;
            force.signum()
        } else {
            force / 16
        };
        self.v = (self.v + dv).clamp(-120, 120);
    }

    fn draw(&self, image: &mut [Color; 22], color: Color, xl: bool) {
        if xl {
            // Size 120: squared-distance falloff with subpixel radius 120+33.
            for (i, pixel) in image.iter_mut().enumerate() {
                let dx = i as i32 * 32 + 16 - self.x;
                let dist = dx * dx * 256 / (153 * 153);
                if dist < 256 {
                    add(pixel, color, (((256 - dist) * 255) >> 8) as u8);
                }
            }
        } else {
            let x = (self.x + 16) >> 5;
            let dx = (self.x + 16) & 31;
            for (col, w) in [(x - 1, 32 - dx), (x, dx)] {
                if let Some(pixel) = image.get_mut(col as usize) {
                    add(pixel, color, inverse((w * 255) >> 5));
                }
            }
        }
    }
}

#[derive(Default)]
struct Springy {
    particles: Vec<Spring>,
    image: [Color; 22],
    calls: i32,
    pulse: u64,
    rng: u32,
    speed: i32,
    damping: i32,
    density: i32,
    color: i32,
    mode: i32,
    smear: bool,
    xl: bool,
    reactive: bool,
}

impl Springy {
    fn forces(&mut self, length: i32, k: i32) -> [i32; 12] {
        let mut f = [0; 12];
        let limit = (2 + ((255 - self.speed) >> 5)) * length;
        let p = &mut self.particles;
        p[0].x = p[0].x.clamp(-length, limit);
        f[0] = (length / 2 - p[0].x) * k;
        for i in 1..p.len() {
            if p[i].x < p[i - 1].x {
                let (l, r) = p.split_at_mut(i);
                std::mem::swap(&mut l[i - 1].x, &mut r[0].x);
            }
            p[i].x = p[i].x.min(p[i - 1].x + limit);
            let restoring = (length - (p[i].x - p[i - 1].x)) * k;
            f[i] += restoring;
            f[i - 1] -= restoring;
            if i == p.len() - 1 {
                p[i].x = p[i].x.min(MAX + length);
                f[i] -= (length / 2 - (MAX - p[i].x)) * k;
            }
        }
        f
    }

    fn drive(&mut self, ctx: &Context) {
        let now = ctx.now_ms as u64;
        let center = self.particles.len() / 2;
        if self.reactive {
            // Compress the host's 200 FFT magnitudes to WLED's 16 bands.
            let band = self.mode as usize * 14 / 31;
            let peak = |n: usize| {
                (n * 200 / 16..(n + 1) * 200 / 16)
                    .map(|i| {
                        ctx.audio["freq"][i]
                            .as_f64()
                            .unwrap_or_default()
                            .clamp(0., 255.) as i32
                    })
                    .max()
                    .unwrap_or_default()
            };
            let loudness = peak(band) + peak(band + 1);
            let p = &mut self.particles[center];
            if loudness > 80 && (MAX / 2 - p.x).abs() < MAX >> 5 {
                p.v = if p.v > 0 {
                    loudness >> 3
                } else {
                    -(loudness >> 3)
                };
            }
        } else if self.mode <= 10 {
            let rate = self.mode % 6;
            let interval = 7500 - ((self.speed << 3) + (rate << 10));
            if now.saturating_sub(self.pulse) >= interval as u64 {
                self.pulse = now;
                let i = if self.mode > 5 { center } else { 0 };
                let v = self.particles[i].v + 40 + (self.density >> 2);
                self.particles[i].v = v as i8 as i32;
            }
        } else if self.mode <= 30 {
            let i = if self.mode > 20 { center } else { 0 };
            let speed = self.mode - 10 - if i > 0 { 10 } else { 0 };
            let amplitude = (5 + (self.density >> 2)) << u32::from(self.xl);
            let phase = (now as u16).wrapping_mul(((1 + (self.speed >> 4)) * speed) as u16);
            let rest = if i > 0 { MAX / 2 } else { 0 };
            self.particles[i].x = rest + ((sin16(phase) * amplitude) >> 12);
        } else if random(&mut self.rng, 65536) < 656 {
            let amp = if self.xl { 120 } else { 60 };
            let v = self.particles[center].v + random(&mut self.rng, 2 * amp) as i32 - amp as i32;
            self.particles[center].v = v as i8 as i32;
        }
    }

    fn hue(&self, i: usize, length: i32) -> u8 {
        let p = &self.particles;
        if self.color == 255 {
            return ((p[i].v.abs() >> 2) << 4).min(240) as u8;
        }
        if self.color > 0 {
            return (i as i32 * (self.color >> 2)) as u8;
        }
        let deviation = if i == 0 {
            length / 2 - p[i].x
        } else if i == p.len() - 1 {
            length / 2 - (MAX - p[i].x)
        } else {
            length - ((p[i + 1].x - p[i - 1].x) >> 1).max(0)
        };
        (127 + deviation.clamp(-127, 112)) as u8
    }
}

impl Effect for Springy {
    fn configure_pattern(&mut self, values: &[f64], seed: Option<u32>) {
        self.speed = values[0] as i32;
        self.damping = values[1] as i32;
        self.density = values[2] as i32;
        self.color = values[3] as i32;
        self.mode = values[4] as i32;
        self.smear = values[5] != 0.;
        self.xl = values[6] != 0.;
        self.reactive = values[7] != 0.;
        self.rng = seed.unwrap_or(1);
        // WLED rounds the minimum allocation of 10 particles to a multiple of 4.
        let percentage = if self.xl {
            15 + self.density * 48 / 255
        } else {
            30 + self.density * 225 / 255
        };
        let count = ((12 * (percentage + 1)) >> 8).max(1);
        self.particles = (1..=count)
            .map(|i| Spring {
                x: i * (MAX / count),
                ..Default::default()
            })
            .collect();
    }
    fn update(&mut self, ctx: &Context) {
        let n = self.particles.len();
        let length = MAX / n as i32;
        let stiffness = 5 + self.speed * 30 / 255;
        let forces = self.forces(length, stiffness);
        let damp = self.calls % (9 - (self.speed >> 5)) == 0;
        let friction = self.calls % (65 - ((self.damping * (1 + (self.speed >> 3))) >> 7)) == 0;
        for (i, p) in self.particles.iter_mut().enumerate() {
            let f = (forces[i] / 64).clamp(-120, 120);
            p.push(f);
            if damp && p.v.abs() < 3 && f.abs() < (stiffness >> 2) {
                p.v = p.v * 254 / 256;
            }
            if friction {
                p.v = p.v * (255 - (self.damping >> 2)) / 255;
            }
            if i > 0 && i < n - 1 {
                p.push((length / 2 + i as i32 * length - p.x).signum());
            }
        }
        self.drive(ctx);
        let hues: [u8; 12] = std::array::from_fn(|i| if i < n { self.hue(i, length) } else { 0 });
        for pixel in &mut self.image {
            *pixel = if self.smear {
                scale(*pixel, 220)
            } else {
                [0; 3]
            };
        }
        for (p, hue) in self.particles.iter_mut().zip(hues) {
            p.x += p.v;
            p.draw(&mut self.image, palette(&TEMPERATURE, hue), self.xl);
        }
        smear(&mut self.image, 1, 50);
        self.calls = self.calls.wrapping_add(1);
    }
    fn render(&self, p: Point) -> Color {
        self.image[p.col as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_forces_accumulate_but_large_forces_truncate() {
        let mut p = Spring::default();
        p.push(-8);
        assert_eq!(p.v, 0);
        p.push(-8);
        assert_eq!(p.v, -1);
        p.push(31);
        assert_eq!(p.v, 0);
        assert_eq!(p.counter, 0);
    }
    #[test]
    fn compression_exerts_equal_opposite_forces() {
        let mut fx = Springy::default();
        fx.particles = vec![Spring::default(); 3];
        fx.particles[0].x = 117;
        fx.particles[1].x = 251;
        fx.particles[2].x = 585;
        let f = fx.forces(234, 20);
        assert_eq!(&f[..3], &[-2000, 4000, -1980]);
    }
}
