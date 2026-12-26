// Rust port of https://github.com/FastLED/FastLED at aa69975f6f463b1c1287cdb22e643710f03c5714.
// Copyright (c) 2013 FastLED. MIT; see LICENSE.upstream.
// examples/LuminescentGrand/{LuminescentGrand.ino,shared/{Keyboard.cpp,util.cpp,
// color_mapper.cpp,led_layout_array.cpp,Painter.cpp}} by FastLED contributors.
// Interpolation based on Zach Vorhies' public-domain ApproximatingFunction.h.
// Silent default demo (DEBUG_FORCED_KEYBOARD, kVUMidNote); no MIDI output.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "fastled:luminescentgrand",
    name: "LuminescentGrand",
    source: "FastLED",
    sha256: Some("dbfea32049e3902735e9936742babde2551dda8cb236524c195f5f436e7051c7"),
    audio: false,
    clock: false,
    parameters: &[Parameter::new("scheme", "Color scheme", "number", 0, 6, 0)],
    create: || Box::<Grand>::default(),
};

const HEIGHTS: [usize; 88] = [
    25, 25, 26, 26, 27, 27, 28, 27, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 27, 28, 27, 27, 26,
    26, 25, 25, 24, 24, 23, 23, 21, 20, 18, 17, 15, 14, 12, 11, 10, 10, 9, 9, 8, 8, 7, 7, 6, 6, 5,
    6, 5, 5, 4, 5, 4, 4, 3, 4, 3, 3, 2, 2, 1,
];
const SCHEMES: [[Color; 12]; 7] = [
    [
        [255, 0, 0],
        [0, 128, 255],
        [255, 255, 0],
        [128, 0, 255],
        [0, 255, 0],
        [255, 0, 128],
        [0, 255, 255],
        [255, 128, 0],
        [0, 0, 255],
        [128, 255, 0],
        [255, 0, 255],
        [0, 255, 128],
    ],
    [
        [252, 255, 0],
        [0, 255, 115],
        [0, 167, 255],
        [0, 32, 255],
        [53, 0, 255],
        [86, 0, 182],
        [78, 0, 108],
        [159, 0, 0],
        [219, 0, 0],
        [255, 54, 0],
        [255, 193, 0],
        [191, 255, 0],
    ],
    [
        [255, 0, 0],
        [143, 0, 255],
        [255, 255, 0],
        [113, 99, 149],
        [79, 161, 194],
        [193, 1, 1],
        [0, 0, 255],
        [255, 102, 0],
        [150, 0, 255],
        [0, 255, 0],
        [113, 99, 149],
        [79, 161, 194],
    ],
    [
        [0, 0, 255],
        [13, 152, 186],
        [0, 255, 0],
        [128, 128, 0],
        [255, 255, 0],
        [255, 215, 0],
        [255, 90, 0],
        [255, 0, 0],
        [220, 20, 60],
        [143, 0, 255],
        [34, 0, 205],
        [90, 0, 149],
    ],
    [
        [255, 255, 6],
        [0, 255, 0],
        [33, 158, 189],
        [0, 128, 255],
        [111, 0, 255],
        [143, 0, 255],
        [255, 0, 0],
        [255, 32, 0],
        [255, 56, 0],
        [255, 63, 0],
        [255, 63, 52],
        [255, 165, 0],
    ],
    [
        [154, 205, 50],
        [0, 255, 0],
        [0, 221, 221],
        [0, 0, 255],
        [111, 0, 255],
        [143, 0, 255],
        [127, 26, 229],
        [189, 0, 32],
        [255, 0, 0],
        [255, 68, 0],
        [255, 196, 0],
        [255, 255, 0],
    ],
    [
        [154, 205, 50],
        [0, 255, 0],
        [33, 158, 189],
        [0, 0, 255],
        [138, 43, 226],
        [139, 0, 255],
        [247, 83, 148],
        [189, 0, 32],
        [238, 32, 77],
        [255, 63, 52],
        [255, 165, 0],
        [255, 255, 0],
    ],
];

// MapDecayTime, before 1.3x bias and velocity weighting.
fn decay_seconds(index: usize) -> f32 {
    const TABLE: [(usize, f32); 20] = [
        (0, 21.),
        (11, 19.4),
        (22, 15.1),
        (35, 12.5),
        (44, 10.),
        (50, 8.1),
        (53, 5.3),
        (61, 4.),
        (66, 5.),
        (69, 4.6),
        (70, 4.4),
        (71, 4.3),
        (74, 3.9),
        (80, 1.9),
        (81, 1.8),
        (82, 1.7),
        (83, 1.5),
        (84, 1.3),
        (86, 1.),
        (87, 0.9),
    ];
    for pair in TABLE.windows(2) {
        let ((a, x), (b, y)) = (pair[0], pair[1]);
        if index <= b {
            return x + (index - a) as f32 * (y - x) / (b - a) as f32;
        }
    }
    TABLE[19].1
}

#[derive(Default, Copy, Clone)]
struct Key {
    down: bool,
    event: u64,
    strength: f32,
    color: Color,
}
impl Key {
    fn tick(&mut self, index: usize, now: u64, dt: u64) {
        if self.down {
            // The sketch deliberately advances the keyboard by one extra delta.
            let age = (now.saturating_sub(self.event) + dt) as f32;
            let velocity = 64. / 127.;
            let duration = decay_seconds(index) * 1300. * velocity * 1.1;
            let attack = 0.5 + 0.5 * (age / 80.).min(1.);
            let intensity = (1. - age / duration).max(0.) * velocity * attack;
            self.strength = 0.9 * intensity + 0.1 * self.strength;
        } else if self.strength > 0. {
            let secs = dt as f32 / 1000.;
            if self.strength > 0.5 {
                self.strength *= (-12. * secs).exp();
            } else {
                self.strength = (self.strength - 2. * secs).max(0.);
            }
        }
    }

    fn paint(&self, now: u64, brightness: f32) -> Color {
        // Painter::PaintVuMidNotesFade replaces V with 1 or the edge fraction.
        // Interpolate from white to the full-saturation hue (50ms attack).
        let sat = if self.down {
            (now.saturating_sub(self.event) as f32 / 50.).min(1.)
        } else {
            1.
        };
        let lo = *self.color.iter().min().unwrap() as f32;
        let hi = *self.color.iter().max().unwrap() as f32;
        self.color.map(|v| {
            let channel = (v as f32 - lo) / (hi - lo).max(1.);
            ((1. - sat * (1. - channel)) * brightness * 255.).round() as u8
        })
    }
}

fn fill(height: usize, row: usize, intensity: f32) -> f32 {
    let half = height.div_ceil(2);
    let distance = half - 1 - row.min(height - row - 1);
    (half as f32 * intensity - distance as f32).clamp(0., 1.)
}

struct Grand {
    keys: [Key; 88],
    image: [Color; 132],
    scheme: usize,
    last: u64,
    event: u64,
    toggle: bool,
    rng: u32,
}
impl Default for Grand {
    fn default() -> Self {
        Self {
            keys: [Key::default(); 88],
            image: [[0; 3]; 132],
            scheme: 0,
            last: 0,
            event: 0,
            toggle: false,
            rng: 1,
        }
    }
}
impl Effect for Grand {
    fn configure_pattern(&mut self, p: &[f64], seed: Option<u32>) {
        self.scheme = p[0] as usize;
        self.rng = seed.unwrap_or(1);
    }
    fn update(&mut self, ctx: &Context) {
        let now = ctx.now_ms as u64;
        let dt = now.saturating_sub(self.last);
        self.last = now;
        if now.saturating_sub(self.event) >= if self.toggle { 500 } else { 25 } {
            self.event = now;
            self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
            // The sketch draws 0..87 before applying KeyboardState::KeyIndex.
            let pitch = ((self.rng as u64 * 88) >> 32) as usize;
            let key = &mut self.keys[pitch.saturating_sub(21)];
            key.event = now;
            key.down = self.toggle;
            if key.down {
                key.color = SCHEMES[self.scheme][pitch % 12];
            }
            self.toggle = !self.toggle;
        }
        self.image.fill([0; 3]);
        for (i, key) in self.keys.iter_mut().enumerate() {
            key.tick(i, now, dt);
            if key.strength <= 0. {
                continue;
            }
            let height = HEIGHTS[i];
            // Project the piano's variable-length columns onto the host matrix;
            // retain the brightest LED per channel when four keys share a column.
            for row in 0..height {
                let rgb = key.paint(now, fill(height, row, key.strength));
                let dst = &mut self.image[(5 - row * 6 / height) * 22 + i / 4];
                for (d, v) in dst.iter_mut().zip(rgb) {
                    *d = (*d).max(v);
                }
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
    fn simulated_keyboard_starts_with_release_then_attack() {
        let mut fx = Grand::default();
        for now in [0., 25., 524.] {
            fx.update(&Context {
                now_ms: now,
                audio: &serde_json::Value::Null,
                clock: [0; 2],
            });
            assert!(fx.image.iter().all(|&rgb| rgb == [0; 3]));
        }
        fx.update(&Context {
            now_ms: 525.,
            audio: &serde_json::Value::Null,
            clock: [0; 2],
        });
        assert_eq!(fx.keys.iter().filter(|k| k.down).count(), 1);
        assert!(fx.image.iter().any(|&rgb| rgb != [0; 3]));
    }
    #[test]
    fn mid_note_uses_fractional_symmetric_edges() {
        assert_eq!(
            (0..7).map(|i| fill(7, i, 0.375)).collect::<Vec<_>>(),
            [0., 0., 0.5, 1., 0.5, 0., 0.]
        );
        assert_eq!(
            (0..6).map(|i| fill(6, i, 0.5)).collect::<Vec<_>>(),
            [0., 0.5, 1., 1., 0.5, 0.]
        );
    }
    #[test]
    fn upper_keys_decay_more_quickly() {
        let mut low = Key {
            down: true,
            ..Key::default()
        };
        let mut high = low;
        low.tick(0, 1200, 0);
        high.tick(87, 1200, 0);
        assert!(low.strength > 0.4);
        assert_eq!(high.strength, 0.);
    }
}
