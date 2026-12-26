// Rust port of https://github.com/FastLED/FastLED at aa69975f6f463b1c1287cdb22e643710f03c5714.
// Copyright (c) 2013 FastLED. MIT; see LICENSE.upstream.
// examples/Sailboat/Sailboat.ino; src/fl/fx/1d/perlin_particle_punch.cpp.hpp,
// src/noise.cpp.hpp, src/fl/math/{sin32,random8}, src/fl/audio/detector/vibe.cpp.hpp.
// Original sailboat-lights by Zackees (Zach Vorhies); FastLED contributors.
// Port of the 200 LED strip and Vibe bass callback, using the Nexus FFT input.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "fastled:sailboat",
    name: "Sailboat",
    source: "FastLED",
    sha256: Some("3cbee4bf54277c66a27292d4b0afbf05e1d7ea1b4b2ac6ae8747900f67f3d57b"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("ambient", "Ambient particles", "boolean", 0, 1, 1),
        Parameter::new("meteors", "Beat meteors", "boolean", 0, 1, 1),
        Parameter::new(
            "meteorThreshold",
            "Meteor threshold (×0.1)",
            "number",
            15,
            60,
            15,
        ),
        Parameter::new(
            "ambientThreshold",
            "Ambient threshold (×0.1)",
            "number",
            5,
            30,
            10,
        ),
        Parameter::new("drag", "Particle drag (%)", "number", 0, 100, 6),
        Parameter::new("speed", "Particle speed (×0.1)", "number", 1, 30, 26),
        Parameter::new("ambientTrail", "Ambient trail", "number", 0, 255, 217),
        Parameter::new("meteorTrail", "Meteor trail", "number", 0, 255, 171),
        Parameter::new("ambientFade", "Ambient fade (‰)", "number", 900, 1000, 955),
        Parameter::new("minVelocity", "Min velocity (×0.01)", "number", 1, 50, 1),
        Parameter::new("debrisFade", "Debris fade (%)", "number", 80, 100, 96),
        Parameter::new("debrisDrag", "Debris drag (%)", "number", 80, 100, 95),
    ],
    create: || Box::<Sailboat>::default(),
};
const PERM: [u8; 256] = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69,
    142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219,
    203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125, 136, 171, 168, 68, 175,
    74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122, 60, 211, 133, 230,
    220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216, 80, 73, 209, 76,
    132, 187, 208, 89, 18, 169, 200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173,
    186, 3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212, 207, 206,
    59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213, 119, 248, 152, 2, 44, 154, 163,
    70, 221, 153, 101, 155, 167, 43, 172, 9, 129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232,
    178, 185, 112, 104, 218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162,
    241, 81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157, 184, 84, 204,
    176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141,
    128, 195, 78, 66, 215, 61, 156, 180,
];

// The first two columns of sinCosPairedLut (cosine is the reversed quarter wave).
const LUT: [[i64; 2]; 65] = [
    [0, 52705570],
    [52700279, 52689696],
    [105368813, 52642084],
    [157973876, 52562762],
    [210483782, 52451778],
    [262866901, 52309200],
    [315091678, 52135112],
    [367126656, 51929620],
    [418940491, 51692847],
    [470501971, 51424937],
    [521780039, 51126050],
    [572743806, 50796367],
    [623362574, 50436086],
    [673605851, 50045424],
    [723443373, 49624617],
    [772845120, 49173917],
    [821781334, 48693597],
    [870222537, 48183946],
    [918139552, 47645271],
    [965503513, 47077896],
    [1012285891, 46482163],
    [1058458505, 45858431],
    [1103993544, 45207075],
    [1148863579, 44528489],
    [1193041581, 43823080],
    [1236500939, 43091274],
    [1279215476, 42333511],
    [1321159461, 41550248],
    [1362307629, 40741957],
    [1402635193, 39909124],
    [1442117863, 39052251],
    [1480731855, 38171855],
    [1518453909, 37268466],
    [1555261303, 36342627],
    [1591131867, 35394898],
    [1626043992, 34425847],
    [1659976648, 33436060],
    [1692909397, 32426132],
    [1724822401, 31396671],
    [1755696436, 30348299],
    [1785512905, 29281646],
    [1814253848, 28197355],
    [1841901952, 27096078],
    [1868440564, 25978480],
    [1893853696, 24845234],
    [1918126042, 23697021],
    [1941242981, 22534535],
    [1963190588, 21358474],
    [1983955641, 20169548],
    [2003525635, 18968473],
    [2021888779, 17755972],
    [2039034013, 16532775],
    [2054951009, 15299619],
    [2069630180, 14057248],
    [2083062682, 12806409],
    [2095240426, 11547856],
    [2106156075, 10282347],
    [2115803055, 9010644],
    [2124175553, 7733513],
    [2131268528, 6451724],
    [2137077707, 5166049],
    [2141599590, 3877262],
    [2144831453, 2586140],
    [2146771350, 1293459],
    [2147418112, 0],
];
fn sine(angle: i64) -> i64 {
    let q = (angle >> 22) & 3;
    let pos = ((angle >> 16) & 63) as usize;
    let (i, j, sign) = if q & 1 == 0 {
        (pos, pos + 1, 1)
    } else {
        (64 - pos, 63 - pos, -1)
    };
    let y = LUT[i][0];
    let slope = LUT[i][1] * sign;
    let t = angle & 65535;
    let r = (((LUT[j][0] - y - slope) * t) >> 16) + slope;
    let value = y + ((r * t) >> 16);
    (if q >= 2 { -value } else { value }) >> 15
}

fn noise16(x: u32, y: u32, z: u32) -> u16 {
    fn ease(t: i32) -> i32 {
        let j = t.min(65535 - t);
        let v = ((j * (j + 1)) >> 16) * 2;
        if t >= 32768 {
            65535 - v
        } else {
            v
        }
    }
    fn lerp(a: i32, b: i32, f: i32) -> i32 {
        a + (((b - a) as i64 * (f + 1) as i64) / 65536) as i32
    }
    let perm = |n: i32| PERM[(n & 255) as usize] as i32;
    let [a, b, c] = [x, y, z].map(|v| (v >> 16) as i32);
    let [u, v, w] = [x, y, z].map(|v| (v & 65535) as i32);
    let corner = |i: i32, j: i32, k: i32| {
        let h = perm(perm(perm(a + i) + b + j) + c + k) & 15;
        let (x, y, z) = (
            (u >> 1) - i * 32768,
            (v >> 1) - j * 32768,
            (w >> 1) - k * 32768,
        );
        let mut p = if h < 8 { x } else { y };
        let mut q = match h {
            0..=3 => y,
            12 | 14 => x,
            _ => z,
        };
        if h & 1 != 0 {
            p = (-p) as i16 as i32;
        }
        if h & 2 != 0 {
            q = (-q) as i16 as i32;
        }
        (p >> 1) + (q >> 1) + (p & 1)
    };
    let row = |j, k| lerp(corner(0, j, k), corner(1, j, k), ease(u));
    let plane = |k| lerp(row(0, k), row(1, k), ease(v));
    (((lerp(plane(0), plane(1), ease(w)) + 19052) * 440) >> 8) as u16
}

fn circle(now: u32, led: usize) -> Color {
    // All transforms in s16.16, including intermediate truncation on each square.
    let theta = (led as i32 * (411774 / 200)).wrapping_sub(now.wrapping_mul(32) as i32);
    let angle = (theta as i64 * 2670177) >> 16;
    let coord = |a| (((sine(a) + 65536) * 0xafff) >> 16) as u32;
    let z = now.wrapping_add(1000).wrapping_mul(15) as f32 as u32;
    let n = noise16(coord(angle + 4194304), coord(angle), z);
    let mut value = ((u64::from(n) << 16) / 0xcfff).min(65536);
    value = value * value >> 16;
    value = value * value >> 16;
    let level = (((value * 255).saturating_sub(32 << 16) / 223 * 255) >> 16) as u8;
    blue(level, level)
}

fn scale(c: u8, amount: u8) -> u8 {
    ((u16::from(c) * (amount as u16 + 1)) >> 8) as u8
}
fn blue(index: u8, brightness: u8) -> Color {
    if brightness == 0 {
        return [0; 3];
    }
    let entry = |n: usize| -> Color {
        let (base, delta) = match n {
            0..=4 => ([0, 0, 40], [0, 8, 16]),
            5..=9 => ([0, 40, 120], [20, 24, 27]),
            _ => ([100, 160, 255], [31, 19, 0]),
        };
        let offset = if n == 15 { 5 } else { n % 5 } as u8;
        std::array::from_fn(|i| base[i] + delta[i] * offset)
    };
    let n = (index >> 4) as usize;
    let (a, b) = (entry(n), entry((n + 1) & 15));
    let f = (index & 15) << 4;
    std::array::from_fn(|i| {
        scale(
            scale(a[i], 255 - f) + scale(b[i], f),
            brightness.saturating_add(1),
        )
    })
}

fn tint(t: f32) -> Color {
    let ratio = (t * 255.) as u32;
    let mid = [140u32, 180, 255];
    let tail = [0u32, 40, 120];
    std::array::from_fn(|i| ((mid[i] * (256 - ratio) + tail[i] * (ratio + 1)) >> 8) as u8)
}
fn random(seed: &mut u16, min: u16, max: u16) -> u8 {
    *seed = seed.wrapping_mul(2053).wrapping_add(13849);
    let v = (*seed as u8).wrapping_add((*seed >> 8) as u8);
    (min + ((v as u16 * (max - min)) >> 8)) as u8
}

type Strip = [Color; 200];
fn draw(strip: &mut Strip, i: i32, rgb: Color, amount: u8) {
    if let Some(pixel) = strip.get_mut(i as usize) {
        for (c, v) in pixel.iter_mut().zip(rgb) {
            *c = (*c).max(scale(v, amount));
        }
    }
}
struct Spark {
    pos: f32,
    velocity: f32,
    brightness: f32,
    color: Color,
    index: u8,
    width: i32,
}
struct Meteor {
    pos: f32,
    velocity: f32,
    intensity: f32,
    frame: u8,
    spawned: u8,
}

struct Sailboat {
    image: Strip,
    trails: Strip,
    ambient: Vec<Spark>,
    meteors: Vec<Meteor>,
    debris: Vec<Spark>,
    rng: u16,
    last: Option<f64>,
    avg: f32,
    long: f32,
    meteor_threshold: f32,
    ambient_threshold: f32,
    drag: f32,
    speed: f32,
    trail: u8,
    ambient_fade: f32,
    min_velocity: f32,
    debris_fade: f32,
    debris_drag: f32,
}
impl Default for Sailboat {
    fn default() -> Self {
        Self {
            image: [[0; 3]; 200],
            trails: [[0; 3]; 200],
            ambient: Vec::new(),
            meteors: Vec::new(),
            debris: Vec::new(),
            rng: 1337,
            last: None,
            avg: 0.,
            long: 0.,
            meteor_threshold: 1.5,
            ambient_threshold: 1.,
            drag: 0.9786,
            speed: 2.6,
            trail: 217,
            ambient_fade: 0.955,
            min_velocity: 0.01,
            debris_fade: 0.96,
            debris_drag: 0.95,
        }
    }
}
impl Sailboat {
    fn vibe(&mut self, ctx: &Context) {
        let Some(bins) = ctx.audio["freq"].as_array() else {
            return;
        };
        // Vibe's first linear band ends at 3688 Hz. Undo the host's dB mapping
        // over the corresponding 30–3688 Hz bins before the short and long EMAs.
        let bass = bins
            .iter()
            .take(151)
            .map(|bin| bin.as_f64().unwrap_or_default() as f32)
            .filter(|&v| v > 0.)
            .map(|v| 10f32.powf((v * 70. / 255. - 80.) / 20.))
            .sum::<f32>();
        let Some(last) = self.last.replace(ctx.now_ms) else {
            self.avg = bass;
            self.long = bass;
            return;
        };
        let dt = (ctx.now_ms - last).max(0.) as f32 * 0.03;
        let rate = if bass > self.avg { 0.2f32 } else { 0.5f32 }.powf(dt);
        self.avg = self.avg * rate + bass * (1. - rate);
        let slow = 0.992f32.powf(dt);
        self.long = self.long * slow + self.avg * (1. - slow);
        if self.long < 0.001 || bass <= self.avg {
            return;
        }
        let level = bass / self.long;
        if level > self.ambient_threshold {
            let amt = ((level - self.ambient_threshold) / self.ambient_threshold).clamp(0.3, 1.);
            for _ in 0..=(amt * 2.) as usize {
                if self.ambient.len() == 50 {
                    break;
                }
                let jitter = random(&mut self.rng, 80, 120) as f32 / 100.;
                self.ambient.push(Spark {
                    pos: 0.,
                    velocity: (0.5 + amt * 1.5) * self.speed * jitter,
                    brightness: 128. + amt * 127.,
                    color: [0; 3],
                    index: random(&mut self.rng, 0, 256),
                    width: 3 + random(&mut self.rng, 0, 3) as i32,
                });
            }
        }
        if level > self.meteor_threshold && self.meteors.len() < 5 {
            let intensity =
                ((level - self.meteor_threshold) / self.meteor_threshold).clamp(0.4, 1.);
            self.meteors.push(Meteor {
                pos: 0.,
                velocity: (1.5 + intensity * 5.) * self.speed,
                intensity,
                frame: 0,
                spawned: 0,
            });
        }
    }

    fn particles(&mut self) {
        let strip = &mut self.trails;
        self.ambient.retain_mut(|p| {
            p.velocity *= self.drag;
            p.pos += p.velocity;
            p.brightness *= self.ambient_fade;
            if p.pos >= 200. || p.brightness < 8. || p.velocity < self.min_velocity {
                return false;
            }
            let base = blue(p.index, p.brightness as u8);
            for offset in 0..p.width {
                let falloff = 1. - offset as f32 / p.width as f32 * 0.8;
                let rgb = base.map(|v| scale(v, (falloff * 255.) as u8));
                let i = p.pos as i32 - offset;
                if offset == 0 && p.pos.fract() > 0.01 {
                    draw(strip, i + 1, rgb, (p.pos.fract() * 255.) as u8);
                    draw(strip, i, rgb, ((1. - p.pos.fract()) * 255.) as u8);
                } else {
                    draw(strip, i, rgb, 255);
                }
            }
            true
        });
        self.meteors.retain_mut(|m| {
            if m.frame > 2
                && m.frame % 5 == 0
                && m.spawned < (5. + m.intensity * 5.) as u8
                && self.debris.len() < 50
            {
                let length = (m.velocity * 3.).clamp(5., 25.);
                let offset = random(&mut self.rng, 2, length as u16) as f32;
                self.debris.push(Spark {
                    pos: (m.pos - offset).max(0.),
                    velocity: random(&mut self.rng, 10, 40) as f32 / 100.,
                    brightness: 180.,
                    color: tint(offset / length),
                    index: 0,
                    width: 1,
                });
                m.spawned += 1;
            }
            m.velocity *= 1. - (1. - self.drag) * 1.5;
            m.pos += m.velocity;
            m.frame = m.frame.wrapping_add(1);
            if m.pos >= 200. || m.velocity < self.min_velocity {
                return false;
            }
            let center = m.pos as i32;
            for (j, w) in [0.15, 0.6, 1., 0.6, 0.15].into_iter().enumerate() {
                let i = center + j as i32 - 2;
                if !(0..200).contains(&i) {
                    continue;
                }
                let bri = scale(
                    (255. * m.intensity * w) as u8,
                    random(&mut self.rng, 153, 255),
                );
                draw(strip, i, [255; 3], bri);
            }
            let length = (m.velocity * 3.).clamp(5., 25.) as i32;
            for j in 1..=length.min(center) {
                let t = j as f32 / length as f32;
                draw(
                    strip,
                    center - j,
                    tint(t),
                    ((1. - t * t) * m.intensity * 255.) as u8,
                );
            }
            true
        });
        self.debris.retain_mut(|p| {
            p.pos += p.velocity;
            p.velocity *= self.debris_drag;
            p.brightness *= self.debris_fade;
            if p.brightness < 5. || p.pos >= 200. {
                return false;
            }
            let rgb = p.color.map(|c| scale(c, p.brightness as u8));
            draw(
                strip,
                p.pos as i32,
                rgb,
                ((1. - p.pos.fract()) * 255.) as u8,
            );
            if p.pos.fract() > 0.01 {
                draw(strip, p.pos as i32 + 1, rgb, (p.pos.fract() * 255.) as u8);
            }
            true
        });
    }
}
impl Effect for Sailboat {
    fn configure_pattern(&mut self, p: &[f64], seed: Option<u32>) {
        self.rng = seed.unwrap_or(1337) as u16;
        self.ambient_threshold = if p[0] == 0. {
            f32::INFINITY
        } else {
            p[3] as f32 / 10.
        };
        self.meteor_threshold = if p[1] == 0. {
            f32::INFINITY
        } else {
            p[2] as f32 / 10.
        };
        self.drag = 0.99 - p[4] as f32 / 100. * 0.19;
        self.speed = p[5] as f32 / 10.;
        self.trail = p[6].max(p[7]) as u8;
        self.ambient_fade = p[8] as f32 / 1000.;
        self.min_velocity = p[9] as f32 / 100.;
        self.debris_fade = p[10] as f32 / 100.;
        self.debris_drag = p[11] as f32 / 100.;
    }
    fn update(&mut self, ctx: &Context) {
        self.vibe(ctx);
        for rgb in &mut self.trails {
            *rgb = rgb.map(|c| scale(c, self.trail));
        }
        self.particles();
        for (i, pixel) in self.image.iter_mut().enumerate() {
            let noise = circle(ctx.now_ms as u32, i);
            *pixel = std::array::from_fn(|k| noise[k].max(self.trails[i][k]));
        }
    }
    fn render(&self, p: Point) -> Color {
        self.image[(p.x * 200.) as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integer_noise_matches_fastled_cpp() {
        assert_eq!(noise16(0, 0, 0), 32745);
        assert_eq!(noise16(90108, 45055, 15000), 34405);
        assert_eq!(noise16(100, 30000, 333333), 36196);
    }
    #[test]
    fn normalized_spike_creates_trails_and_fifth_frame_debris() {
        let mut fx = Sailboat::default();
        fx.configure_pattern(
            &[1., 1., 15., 10., 6., 26., 217., 171., 955., 1., 96., 95.],
            Some(1),
        );
        for n in 0..7 {
            let audio = serde_json::json!({"freq": vec![if n==1 {245} else {100};200]});
            fx.update(&Context {
                now_ms: n as f64 * 33.,
                audio: &audio,
                clock: [0; 2],
            });
            if n == 0 {
                assert!(fx.meteors.is_empty());
            }
            if n == 1 {
                assert_eq!(fx.meteors.len(), 1);
                assert_eq!(fx.ambient.len(), 3);
            }
        }
        assert_eq!(fx.debris.len(), 1);
        assert!(fx.trails.iter().any(|&pixel| pixel != [0; 3]));
    }
}
