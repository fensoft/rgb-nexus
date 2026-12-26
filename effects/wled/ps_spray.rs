// Rust port of https://github.com/wled/WLED at cfd79d91833149bd5f35764eff814a64296c2ccd.
// Copyright (c) 2016-present Christian Schwinne and individual WLED contributors.
// EUPL-1.2-or-later; see LICENSE.upstream.
// wled00/FX.cpp: mode_particlespray and FXparticleSystem.cpp by DedeHai (Damian Schneider).
// Default non-colliding mode, PartyColors_gc22 from wled00/palettes.cpp.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "wled:ps_spray",
    name: "PS Spray",
    source: "WLED",
    sha256: Some("df8c27538e64c2ab502d50e1b92ea3a163cf21a30f7ca5a8fbf5644c705a44ef"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("speed", "Speed", "number", 0, 255, 150),
        Parameter::new("intensity", "Intensity", "number", 0, 255, 150),
        Parameter::new("sourceX", "Left / Right", "number", 0, 255, 220),
        Parameter::new("sourceY", "Up / Down", "number", 0, 255, 30),
        Parameter::new("angle", "Angle", "number", 0, 31, 21),
        Parameter::new("gravity", "Gravity", "boolean", 0, 1, 0),
        Parameter::new("cylinder", "Cylinder", "boolean", 0, 1, 0),
    ],
    create: || Box::<Spray>::default(),
};
use crate::compiled::upstream_wled::{add, gamma, inverse, palette, random, scale, sin16, smear};

const PARTY: [Color; 16] = [
    [155, 0, 213],
    [189, 0, 184],
    [218, 0, 146],
    [243, 0, 92],
    [244, 85, 0],
    [220, 143, 0],
    [213, 180, 0],
    [213, 213, 0],
    [213, 155, 0],
    [239, 102, 0],
    [249, 0, 68],
    [225, 0, 134],
    [196, 0, 176],
    [163, 0, 207],
    [118, 0, 232],
    [0, 50, 252],
];
const MAX_X: i32 = 22 * 64 - 1;
const MAX_Y: i32 = 6 * 64 - 1;
#[derive(Clone, Copy, Default)]
struct Particle {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    ttl: i32,
    hue: u8,
}

impl Particle {
    fn advance(&mut self, gravity: bool, cylinder: bool) {
        self.ttl -= 1;
        self.x += self.vx;
        self.y += self.vy;
        if self.y < 64 || (!gravity && self.y > MAX_Y - 64) {
            self.vy = (-self.vy * 200 + 128) >> 8;
            self.y = self.y.clamp(64, MAX_Y - 64);
        }
        if cylinder {
            self.x = self.x.rem_euclid(MAX_X + 1);
        } else if !(64..=MAX_X - 64).contains(&self.x) {
            self.vx = (-self.vx * 200 + 128) >> 8;
            self.x = self.x.clamp(64, MAX_X - 64);
        }
    }

    fn draw(&self, image: &mut [Color; 132], cylinder: bool) {
        if self.ttl <= 0 || self.y > MAX_Y + 32 {
            return;
        }
        let color = palette(&PARTY, self.hue);
        let brightness = gamma((self.ttl * 2).min(255) as usize);
        let (x, y) = ((self.x + 32) >> 6, (self.y + 32) >> 6);
        let (dx, dy) = ((self.x + 32) & 63, (self.y + 32) & 63);
        for (col, wx) in [(x - 1, 64 - dx), (x, dx)] {
            let col = if cylinder { col.rem_euclid(22) } else { col };
            for (row, wy) in [(y - 1, 64 - dy), (y, dy)] {
                if (0..22).contains(&col) && (0..6).contains(&row) {
                    let i = ((5 - row) * 22 + col) as usize;
                    add(&mut image[i], color, inverse((wx * wy * brightness) >> 12));
                }
            }
        }
    }
}

struct Spray {
    image: [Color; 132],
    particles: [Particle; 132],
    cursor: usize,
    calls: i32,
    rng: u32,
    hue: u8,
    speed: i32,
    intensity: i32,
    x: i32,
    y: i32,
    angle: u16,
    gravity: bool,
    cylinder: bool,
}

impl Default for Spray {
    fn default() -> Self {
        Self {
            image: [[0; 3]; 132],
            particles: [Particle::default(); 132],
            cursor: 0,
            calls: 0,
            rng: 1,
            hue: 0,
            speed: 150,
            intensity: 150,
            x: 220 * MAX_X / 255,
            y: 30 * MAX_Y / 255,
            angle: 80 << 8,
            gravity: false,
            cylinder: false,
        }
    }
}

impl Spray {
    fn emit(&mut self, speed: i32, variance: i32, min_life: i32, max_life: i32) {
        for _ in 0..132 {
            self.cursor = (self.cursor + 1) % 132;
            if self.particles[self.cursor].ttl != 0 {
                continue;
            }
            let mut spread = || random(&mut self.rng, (variance * 2) as u32) as i32 - variance;
            let (dx, dy) = loop {
                let (x, y) = (spread(), spread());
                if variance <= 5 || x * x + y * y <= variance * variance {
                    break (x, y);
                }
            };
            self.particles[self.cursor] = Particle {
                x: self.x,
                y: self.y,
                hue: self.hue,
                vx: sin16(self.angle.wrapping_add(16384)) * speed / 32600 + dx,
                vy: sin16(self.angle) * speed / 32600 + dy,
                ttl: min_life + random(&mut self.rng, (max_life - min_life).max(0) as u32) as i32,
            };
            break;
        }
    }
}

impl Effect for Spray {
    fn configure_pattern(&mut self, p: &[f64], seed: Option<u32>) {
        self.speed = p[0] as i32;
        self.intensity = p[1] as i32;
        self.x = p[2] as i32 * MAX_X / 255;
        self.y = p[3] as i32 * MAX_Y / 255;
        self.angle = ((31 - p[4] as u16) * 8) << 8;
        self.gravity = p[5] != 0.;
        self.cylinder = p[6] != 0.;
        self.rng = seed.unwrap_or(1);
    }
    fn update(&mut self, ctx: &Context) {
        if self.calls == 0 {
            self.hue = random(&mut self.rng, 65536) as u8;
        }
        // Nexus exposes normalized density rather than WLED's two volume channels.
        let volume = ctx.audio["density"]
            .as_f64()
            .filter(|_| ctx.audio["status"] != "off");
        if let Some(level) = volume {
            let raw = (level.clamp(0., 1.) * 255.) as i32;
            let smooth = ctx.audio["volumeSmth"]
                .as_i64()
                .map_or(raw, |v| v.clamp(0, 255) as i32);
            if self.calls % 20 == 0 || self.calls % (11 - smooth / 25) == 0 {
                self.hue = self.hue.wrapping_add((smooth / 30) as u8);
                self.emit(
                    (self.speed >> 2) + (raw >> 3),
                    1 + ((raw * self.speed) >> 12),
                    30,
                    (smooth >> 1) + (self.intensity >> 1),
                );
            }
        } else if self.calls % (11 - self.intensity / 25) == 0 {
            self.hue = self.hue.wrapping_add(1);
            self.emit(
                self.speed >> 2,
                3,
                150 + self.intensity,
                300 + self.intensity,
            );
        }
        self.image.iter_mut().for_each(|c| *c = scale(*c, 200));
        for part in self.particles.iter_mut().filter(|p| p.ttl > 0) {
            if self.gravity && self.calls & 1 != 0 {
                part.vy = (part.vy - 1).max(-120);
            }
            part.advance(self.gravity, self.cylinder);
            part.draw(&mut self.image, self.cylinder);
        }
        for row in self.image.chunks_exact_mut(22) {
            smear(row, 1, 10);
        }
        for x in 0..22 {
            smear(&mut self.image[x..], 22, 10);
        }
        self.calls = self.calls.wrapping_add(1);
    }
    fn render(&self, p: Point) -> Color {
        self.image[p.i as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wall_hardness_reflects_and_limits_position() {
        let mut p = Particle {
            x: 65,
            y: 318,
            vx: -32,
            vy: 8,
            ttl: 3,
            hue: 0,
        };
        p.advance(false, false);
        assert_eq!((p.x, p.y, p.vx, p.vy, p.ttl), (64, 319, 25, -6, 2));
    }
    #[test]
    fn gravity_leaves_ceiling_open_and_cylinder_wraps_x() {
        let mut p = Particle {
            x: 0,
            y: 383,
            vx: -1,
            vy: 20,
            ttl: 2,
            hue: 0,
        };
        p.advance(true, true);
        assert_eq!((p.x, p.y), (1407, 403));
    }
    #[test]
    fn fallback_emits_every_fifth_frame_at_default_intensity() {
        let mut fx = Spray::default();
        for n in 0..6 {
            fx.update(&Context {
                now_ms: n as f64 * 24.,
                audio: &serde_json::Value::Null,
                clock: [0; 2],
            });
            assert_eq!(fx.particles.iter().filter(|p| p.ttl > 0).count(), 1 + n / 5);
        }
        assert!(fx.image.iter().any(|&rgb| rgb != [0; 3]));
    }
}
