// Rust port of https://github.com/wled/WLED at cfd79d91833149bd5f35764eff814a64296c2ccd.
// Copyright (c) 2016-present Christian Schwinne and individual WLED contributors.
// EUPL-1.2-or-later; see effects/wled/LICENSE.upstream.
// wled00/palettes.cpp: RainbowColors_gc22; colors.cpp: ColorFromPalette.
use super::Color;

pub(super) fn rainbow(index: u8) -> Color {
    const PALETTE: [u32; 16] = [
        0xFF0000, 0xEB7000, 0xD59B00, 0xD5BA00, 0xD5D500, 0x9CEB00, 0x00FF00, 0x00EB70, 0x00D59B,
        0x009CD4, 0x0000FF, 0x7000EB, 0x9B00D5, 0xBA00BB, 0xD5009B, 0xEB0072,
    ];
    // LINEARBLEND_NOWRAP: compress the lookup range before interpolation.
    let index = usize::from(index) * 240 >> 8;
    let base = index >> 4;
    let weight = (index & 15) as u32;
    [16, 8, 0].map(|shift| {
        let a = (PALETTE[base] >> shift) & 255u32;
        let b = (PALETTE[base + 1] >> shift) & 255u32;
        ((a * (16 - weight) + b * weight) >> 4) as u8
    })
}

// WLED uses hardware randomness. Use an instance-local stream to allow seeded playback.
pub(super) fn random(state: &mut u32, limit: u32) -> u32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    ((u64::from(*state) * u64::from(limit)) >> 32) as u32
}

// wled00/wled_math.cpp, sin16_t by DedeHai (Damian Schneider).
pub(super) fn sin16(angle: u16) -> i32 {
    let q = u32::from(angle & 0x7fff);
    let q = q.min(0x8000 - q);
    let q2 = (q * q) >> 12;
    let t = 5221 - ((295 * q2) >> 16);
    let t = 42332 - ((t * q2) >> 16);
    let t = 102939 - ((t * q2) >> 16);
    let y = ((q * t + 16384) >> 15) as i32;
    if angle & 0x8000 != 0 {
        -y
    } else {
        y
    }
}

// ParticleSystem uses LINEARBLEND with wrap rather than LINEARBLEND_NOWRAP.
pub(super) fn palette(pal: &[Color; 16], hue: u8) -> Color {
    let base = (hue >> 4) as usize;
    let w = (hue & 15) as u16;
    std::array::from_fn(|i| {
        ((pal[base][i] as u16 * (16 - w) + pal[(base + 1) % 16][i] as u16 * w) >> 4) as u8
    })
}

// wled00/colors.cpp GammaCurve: WLED default 2.2 curve with linear toe.
static GAMMA: std::sync::LazyLock<[[u8; 256]; 2]> = std::sync::LazyLock::new(|| {
    let g = 2.2f32;
    let toe = 0.0009f32;
    let t = toe.powf(1. / g);
    let b = t / (g - t * (g - 1.));
    let c = b * (g - 1.);
    std::array::from_fn(|table| {
        std::array::from_fn(|i| {
            let x = i as f32 * (1. / 255.);
            let y = if table == 0 {
                if x <= b {
                    x * (toe / b)
                } else {
                    ((x + c) / (1. + c)).powf(g)
                }
            } else if x <= toe {
                x * (b / toe)
            } else {
                (1. + c) * x.powf(1. / g) - c
            };
            (y * 255. + 0.5) as u8
        })
    })
});
pub(super) fn gamma(value: usize) -> i32 {
    GAMMA[0][value] as i32
}
pub(super) fn inverse(value: i32) -> u8 {
    GAMMA[1][value as usize]
}

// FXparticleSystem.cpp fast_color_scaleAdd: rescale all channels on overflow.
pub(super) fn add(dst: &mut Color, color: Color, brightness: u8) {
    let rgb: [u32; 3] =
        std::array::from_fn(|i| dst[i] as u32 + ((color[i] as u32 * brightness as u32) >> 8));
    let peak = rgb[0].max(rgb[1]).max(rgb[2]);
    let scale = if peak > 255 { 65280 / peak } else { 256 };
    *dst = rgb.map(|c| ((c * scale) >> 8) as u8);
}
pub(super) fn scale(color: Color, value: u8) -> Color {
    color.map(|c| ((c as u16 * value as u16) >> 8) as u8)
}

// FX_fcn.cpp Segment::blur(smear=true); strided to also cover blur2D columns.
pub(super) fn smear(frame: &mut [Color], stride: usize, amount: u8) {
    let mut carry = [0u8; 3];
    for i in (0..frame.len()).step_by(stride) {
        let part = scale(frame[i], amount >> 1);
        let current = scale(frame[i], 255);
        frame[i] = std::array::from_fn(|k| current[k].saturating_add(carry[k]));
        if i > 0 {
            let prev = &mut frame[i - stride];
            *prev = std::array::from_fn(|k| prev[k].saturating_add(part[k]));
        }
        carry = part;
    }
}
