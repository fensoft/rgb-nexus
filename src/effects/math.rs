//! Math shared by the RGB Hub recipes, using JavaScript's double precision.

pub use std::f64::consts::{PI, TAU};

pub fn abs(x: f64) -> f64 {
    x.abs()
}

pub fn min(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        f64::NAN
    } else {
        x.min(y)
    }
}

pub fn max(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        f64::NAN
    } else {
        x.max(y)
    }
}

pub fn sin(x: f64) -> f64 {
    x.sin()
}

pub fn cos(x: f64) -> f64 {
    x.cos()
}

pub fn floor(x: f64) -> f64 {
    x.floor()
}

pub fn pow(x: f64, exponent: f64) -> f64 {
    x.powf(exponent)
}

pub fn hypot(x: f64, y: f64) -> f64 {
    x.hypot(y)
}

pub fn atan2(y: f64, x: f64) -> f64 {
    y.atan2(x)
}

pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}

pub fn fract(x: f64) -> f64 {
    x - floor(x)
}

pub fn tri(x: f64) -> f64 {
    1.0 - abs(fract(x) * 2.0 - 1.0)
}

pub fn wave(x: f64) -> f64 {
    0.5 + 0.5 * sin(TAU * x)
}

pub fn clamp(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

pub fn rand(x: f64) -> f64 {
    fract(sin(72.19 * x + 9.0) * 43758.54)
}

pub fn pulse(d: f64, w: f64) -> f64 {
    clamp(1.0 - abs(d) / w)
}

/// Seeded gradient noise from studio/runtime/noise.js.
pub fn noise(x: f64, y: f64, z: f64) -> f64 {
    seeded_noise(x, y, z, 33)
}

pub(super) fn seeded_noise(x: f64, y: f64, z: f64, seed: u32) -> f64 {
    // Math.imul keeps the low 32 bits, including for negative lattice cells.
    // Hash each axis once rather than repeating the products at all eight corners.
    fn axis(value: f64, prime: u32) -> (f64, [u32; 2]) {
        let base = floor(value);
        let cell = (base % 4_294_967_296.0) as i64 as u32;
        let hash = cell.wrapping_mul(prime);
        (value - base, [hash, hash.wrapping_add(prime)])
    }
    fn fade(t: f64) -> f64 {
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }
    fn mix(a: f64, b: f64, t: f64) -> f64 {
        a + (b - a) * t
    }

    let (x, xs) = axis(x, 73_856_093);
    let (y, ys) = axis(y, 19_349_663);
    let (z, zs) = axis(z, 83_492_791);
    let grad = |i: usize, j: usize, k: usize| {
        let h = xs[i] ^ ys[j] ^ zs[k] ^ seed;
        let h = (h ^ (h >> 16)).wrapping_mul(0x045d_9f3b);
        let h = (h ^ (h >> 16)) & 15;
        let dx = x - i as f64;
        let dy = y - j as f64;
        let u = if h < 8 { dx } else { dy };
        let v = match h {
            0..=3 => dy,
            12 | 14 => dx,
            _ => z - k as f64,
        };
        (if h & 1 != 0 { -u } else { u }) + (if h & 2 != 0 { -v } else { v })
    };
    let row = |j, k| mix(grad(0, j, k), grad(1, j, k), fade(x));
    let layer = |k| mix(row(0, k), row(1, k), fade(y));
    clamp(0.5 + 0.5 * mix(layer(0), layer(1), fade(z)))
}

/// Keep adapt.js's hue origin (yellow at zero) and round only the final channels.
pub fn hsv(h: f64, s: f64, v: f64) -> [u8; 3] {
    let hue = fract(h) * 6.0;
    let saturation = clamp(s);
    let value = 255.0 * clamp(v);
    [0.0, 4.0, 2.0].map(|offset| {
        let k = (hue + offset) % 6.0;
        (value * (1.0 - saturation * clamp(min(k, 4.0 - k)))).round() as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Reference samples from studio/runtime/{adapt,noise}.js.
    #[test]
    fn phases_wrap_below_zero_and_pulses_stop_at_their_width() {
        assert_eq!(fract(-1.25), 0.75);
        assert_eq!(tri(-0.125), 0.25);
        assert!((wave(-0.125) - 0.14644660940672627).abs() < 1e-14);
        assert_eq!(pulse(-0.125, 0.2), 0.375);
        assert_eq!(pulse(0.3, 0.2), 0.0);
    }

    #[test]
    fn random_values_match_the_recipe_seed_function() {
        // The large multiplier amplifies platform differences in sin().
        assert!((rand(-1.25) - 0.10576335042424034).abs() < 1e-10);
        assert!((rand(125.0) - 0.13029213806294138).abs() < 1e-10);
    }

    #[test]
    fn noise_matches_seed_33_across_negative_and_wrapped_lattice_cells() {
        for (x, y, z, expected) in [
            (0.1, 0.2, 0.3, 0.4745373561540608),
            (-0.125, 0.75, -2.5, 0.5583487935364246),
            (1.73, 49.506, 738.7, 0.3252539368112267),
            (-2_147_483_650.5, 4_294_967_301.2, -2.99, 0.5521305671626943),
        ] {
            assert!((noise(x, y, z) - expected).abs() < 1e-14, "{x}, {y}, {z}");
        }
    }

    #[test]
    fn recipe_colors_keep_the_original_hue_offset_clamping_and_rounding() {
        assert_eq!(hsv(0.0, 1.0, 1.0), [255, 255, 0]);
        assert_eq!(hsv(-0.125, 0.5, 0.75), [191, 120, 96]);
        assert_eq!(hsv(0.125, 1.1, 3.0), [64, 255, 0]);
        assert_eq!(hsv(2.375, -2.0, 0.5), [128, 128, 128]);
        assert_eq!(hsv(0.3, 0.5, 0.7), [89, 179, 161]);
    }
}
