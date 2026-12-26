//! Per-pattern compatibility state for the floating-point Pixelblaze adapter.
use super::super::math::{max, min, seeded_noise};
use super::{grid_points, Color, Context};
use std::{
    cell::{Cell, RefCell},
    hash::{BuildHasher, RandomState},
};

const U32_RANGE: f64 = 4_294_967_296.;
const IDENTITY: [f64; 6] = [1., 0., 0., 1., 0., 0.];

pub fn truth(x: f64) -> bool {
    x != 0. && !x.is_nan()
}

pub fn int(x: f64) -> i32 {
    (x % U32_RANGE) as i64 as i32
}

pub fn round(x: f64) -> f64 {
    // JavaScript ties go towards +infinity, preserving -0 for [-0.5, 0).
    let t = x.trunc();
    let remainder = x - t;
    if remainder >= 0.5 {
        t + 1.
    } else if remainder < -0.5 {
        t - 1.
    } else {
        t
    }
}

pub fn modulo(a: f64, b: f64) -> f64 {
    ((a % b) + b) % b
}

pub fn frac(t: f64) -> f64 {
    modulo(t, 1.)
}

pub fn triangle(t: f64) -> f64 {
    1. - (frac(t) * 2. - 1.).abs()
}

pub fn square(t: f64, d: f64) -> f64 {
    (frac(t) < d) as u8 as f64
}

pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn clamp(x: f64, l: f64, h: f64) -> f64 {
    max(l, min(h, x))
}

pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp((x - a) / (b - a), 0., 1.);
    t * t * (3. - 2. * t)
}

pub struct Runtime {
    last: Cell<f64>,
    pressed_until: Cell<f64>,
    elapsed: Cell<f64>,
    matrix: Cell<[f64; 6]>,
    z: Cell<[f64; 3]>,
    color: Cell<Color>,
    palette: RefCell<Vec<f64>>,
    random: Cell<u32>,
    prng: Cell<u32>,
    wrap: Cell<[f64; 3]>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            last: Cell::new(0.),
            pressed_until: Cell::new(0.),
            elapsed: Cell::new(0.),
            matrix: Cell::new(IDENTITY),
            z: Cell::new([0.; 3]),
            color: Cell::new([0; 3]),
            palette: RefCell::default(),
            random: Cell::new(RandomState::new().hash_one(0u8) as u32),
            prng: Cell::new(42),
            wrap: Cell::new([0.; 3]),
        }
    }
}

impl Runtime {
    pub fn begin(&self, ctx: &Context, tempo: f64) -> f64 {
        self.advance(ctx.now_ms, tempo)
    }

    fn advance(&self, now: f64, tempo: f64) -> f64 {
        let dt = clamp(now - self.last.replace(now), 1., 100.) * tempo / 100.;
        self.elapsed.set(self.elapsed.get() + dt);
        dt
    }

    pub fn tap(&self, now_ms: f64) {
        self.pressed_until.set(now_ms + 120.);
    }
    pub fn button_pressed(&self) -> f64 {
        f64::from(self.last.get() < self.pressed_until.get())
    }
    pub fn time(&self, n: f64) -> f64 {
        let period = 65536. * n;
        frac(self.elapsed.get() / if truth(period) { period } else { 1. })
    }

    pub fn position(&self, index: usize) -> [f64; 3] {
        let p = &grid_points()[index];
        let [a, b, c, d, e, f] = self.matrix.get();
        let [u, v, w] = self.z.get();
        [
            a * p.x + c * p.y + e,
            b * p.x + d * p.y + f,
            u * p.x + v * p.y + w,
        ]
    }

    pub fn reset_transform(&self) {
        self.matrix.set(IDENTITY);
        self.z.set([0.; 3]);
    }

    pub fn translate(&self, x: f64, y: f64) {
        let mut m = self.matrix.get();
        m[4] += x;
        m[5] += y;
        self.matrix.set(m);
    }

    pub fn scale(&self, x: f64, y: f64) {
        let [a, b, c, d, e, f] = self.matrix.get();
        self.matrix.set([a * x, b * y, c * x, d * y, e * x, f * y]);
    }

    pub fn rotate(&self, angle: f64) {
        let (sin, cos) = angle.sin_cos();
        let mut m = self.matrix.get();
        for pair in m.chunks_exact_mut(2) {
            let (x, y) = (pair[0], pair[1]);
            pair[0] = x * cos - y * sin;
            pair[1] = x * sin + y * cos;
        }
        self.matrix.set(m);
    }

    fn tilt(&self, axis: usize, angle: f64) {
        let mut m = self.matrix.get();
        let mut z = self.z.get();
        let (sin, cos) = angle.sin_cos();
        for (pair, depth) in m.chunks_exact_mut(2).zip(&mut z) {
            let v = pair[axis];
            pair[axis] = v * cos + *depth * sin;
            *depth = *depth * cos - v * sin;
        }
        self.matrix.set(m);
        self.z.set(z);
    }
    pub fn rotate_x(&self, angle: f64) {
        self.tilt(1, -angle);
    }
    pub fn rotate_y(&self, angle: f64) {
        self.tilt(0, angle);
    }

    pub fn translate3d(&self, x: f64, y: f64, z: f64) {
        self.translate(x, y);
        let mut depth = self.z.get();
        depth[2] += z;
        self.z.set(depth);
    }

    pub fn scale3d(&self, x: f64, y: f64, z: f64) {
        self.scale(x, y);
        self.z.set(self.z.get().map(|q| q * z));
    }

    pub fn reset_color(&self) {
        self.color.set([0; 3]);
    }

    pub fn color(&self) -> Color {
        self.color.get()
    }

    pub fn rgb(&self, r: f64, g: f64, b: f64) {
        // A NaN casts to zero, like the adapter's (x || 0).
        self.color
            .set([r, g, b].map(|x| (255. * x.clamp(0., 1.)).round() as u8));
    }

    pub fn hsv(&self, h: f64, s: f64, v: f64) {
        let channel = |n| {
            let f = clamp((modulo(h * 6. + n, 6.) - 3.).abs() - 1., 0., 1.);
            v * mix(1., f, clamp(s, 0., 1.))
        };
        self.rgb(channel(0.), channel(4.), channel(2.));
    }

    pub fn set_palette(&self, colors: &[f64]) {
        let mut p = self.palette.borrow_mut();
        p.clear();
        p.extend_from_slice(colors);
    }

    pub fn paint(&self, t: f64, v: f64) {
        let p = self.palette.borrow();
        if p.len() < 8 {
            return self.hsv(t, 1., v);
        }
        let mut j = 4;
        while j < p.len() - 4 && p[j] < t {
            j += 4;
        }
        let width = p[j] - p[j - 4];
        let weight = clamp(
            (t - p[j - 4]) / if truth(width) { width } else { 1. },
            0.,
            1.,
        );
        let channel = |i: usize| {
            let end = p.get(j + i).copied().unwrap_or(f64::NAN);
            v * mix(p[j - 4 + i], end, weight)
        };
        self.rgb(channel(1), channel(2), channel(3));
    }

    /// Overrides the independent Math.random stream for reproducible playback.
    pub fn seed(&self, seed: u32) {
        self.random.set(seed);
    }

    fn next(state: &Cell<u32>) -> f64 {
        let next = state
            .get()
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        state.set(next);
        f64::from(next)
    }

    pub fn random(&self, n: f64) -> f64 {
        Self::next(&self.random) / U32_RANGE * n
    }

    pub fn prng_seed(&self, n: f64) {
        self.prng.set(int(n) as u32);
    }

    pub fn prng(&self, n: f64) -> f64 {
        n * Self::next(&self.prng) / U32_RANGE
    }

    pub fn set_perlin_wrap(&self, x: f64, y: f64, z: f64) {
        self.wrap.set([x, y, z]);
    }

    pub fn perlin(&self, x: f64, y: f64, z: f64) -> f64 {
        let wrap = |v, w| if truth(w) { modulo(v, w) } else { v };
        let [a, b, c] = self.wrap.get();
        seeded_noise(wrap(x, a), wrap(y, b), wrap(z, c), 1) * 2. - 1.
    }

    fn octaves(
        &self,
        mut p: [f64; 3],
        lac: f64,
        gain: f64,
        n: f64,
        op: impl Fn(f64) -> f64,
    ) -> f64 {
        let mut out = 0.;
        let mut amp = 1.;
        for _ in 0..(n.ceil() as usize).min(16) {
            out += op(self.perlin(p[0], p[1], p[2])) * amp;
            p = p.map(|x| x * lac);
            amp *= gain;
        }
        out
    }

    pub fn perlin_fbm(&self, x: f64, y: f64, z: f64, l: f64, g: f64, n: f64) -> f64 {
        self.octaves([x, y, z], l, g, n, |v| v)
    }

    #[allow(clippy::too_many_arguments)] // Pixelblaze call signature.
    pub fn perlin_ridge(&self, x: f64, y: f64, z: f64, l: f64, g: f64, offset: f64, n: f64) -> f64 {
        self.octaves([x, y, z], l, g, n, |v| (offset - v.abs()).powi(2))
    }

    pub fn perlin_turbulence(&self, x: f64, y: f64, z: f64, l: f64, g: f64, n: f64) -> f64 {
        self.octaves([x, y, z], l, g, n, f64::abs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Samples evaluated with studio/runtime/{pixelblaze,pixel_helpers,noise}.js.
    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-13, "{actual} != {expected}");
    }

    #[test]
    fn javascript_numbers_preserve_negative_ties_and_wrap_bits() {
        assert_eq!(round(-1.5), -1.);
        assert!(round(-0.5).is_sign_negative());
        assert_eq!(round(0.49999999999999994), 0.);
        assert_eq!(int(4_294_967_295.9), -1);
        assert_eq!(int(f64::INFINITY), 0);
        assert!(!truth(f64::NAN));
        assert_eq!(modulo(-3.5, 3.), 2.5);
        assert_eq!(triangle(-1.25), 0.5);
        assert_eq!(square(-0.5, 0.5), 0.);
        assert_eq!(smoothstep(1., 0., 0.25), 0.84375);
    }

    #[test]
    fn button_pulses_expire_on_the_effect_timeline() {
        let rt = Runtime::default();
        assert_eq!(rt.button_pressed(), 0.);
        rt.tap(10.);
        rt.advance(129., 150.);
        assert_eq!(rt.button_pressed(), 1.);
        rt.advance(130., 150.);
        assert_eq!(rt.button_pressed(), 0.);
    }
    #[test]
    fn time_clamps_the_frame_delta_before_scaling_tempo() {
        let rt = Runtime::default();
        assert_eq!(rt.advance(0., 150.), 1.5);
        assert_eq!(rt.advance(500., 150.), 150.);
        assert_eq!(rt.advance(505., 50.), 2.5);
        assert_eq!(rt.time(0.5), 154. / 32768.);
        assert_eq!(rt.time(0.), 0.);
    }

    #[test]
    fn transforms_include_translations_in_subsequent_rotation_and_scaling() {
        let rt = Runtime::default();
        rt.translate3d(0.3, -0.25, -1.);
        rt.rotate(0.8);
        rt.scale3d(2.5, 1.7, -2.5);
        let [x, y, z] = rt.position(22);
        close(x, 0.5621156404960084);
        close(y, 0.39356763714351084);
        assert_eq!(z, 2.5);
        rt.reset_transform();
        assert_eq!(rt.position(22), [0.5 / 22., 0.25, 0.]);
    }

    #[test]
    fn pixelblaze_hsv_clamps_rgb_after_applying_brightness() {
        let rt = Runtime::default();
        rt.hsv(-0.125, 0.5, 0.75);
        assert_eq!(rt.color(), [191, 96, 167]);
        rt.hsv(0.125, 1.1, 3.);
        assert_eq!(rt.color(), [255, 255, 0]);
        rt.rgb(f64::NAN, 0.5, -0.2);
        assert_eq!(rt.color(), [0, 128, 0]);
        rt.reset_color();
        assert_eq!(rt.color(), [0; 3]);
    }

    #[test]
    fn paint_interpolates_between_stops_and_falls_back_to_hsv() {
        let rt = Runtime::default();
        rt.paint(0., 1.);
        assert_eq!(rt.color(), [255, 0, 0]);
        rt.set_palette(&[0., 1., 0., 0., 0.4, 0., 0.8, 0., 1., 0., 0., 0.5]);
        rt.paint(0.7, 0.65);
        assert_eq!(rt.color(), [0, 66, 41]);
        rt.paint(1.1, 0.65);
        assert_eq!(rt.color(), [0, 0, 83]);
    }

    #[test]
    fn random_and_prng_have_independent_streams() {
        let rt = Runtime::default();
        rt.seed(0x1234_5678);
        assert_eq!(rt.random(1.), 0.45805594115518034);
        assert_eq!(rt.prng(1.), 0.2523451747838408);
        assert_eq!(rt.random(15.), 12.022789490874857);
        assert_eq!(rt.prng(15.), 1.321875681169331);
        rt.prng_seed(-1.5);
        assert_eq!(rt.prng(1.), 0.2356804204173386);
    }

    #[test]
    fn wrapped_noise_preserves_the_seed_and_fractional_octave_count() {
        let rt = Runtime::default();
        close(rt.perlin(0.1, 0.2, 0.3), -0.1303214887825408);
        rt.set_perlin_wrap(1.7, 0., 3.8);
        close(rt.perlin(-2.2, -4., -1.7), 0.13565757951999968);
        close(
            rt.perlin_fbm(-2.2, -4., -1.7, 1.2, 0.6, 2.1),
            0.2830287132104934,
        );
        close(
            rt.perlin_ridge(-2.2, -4., -1.7, 1.2, 0.6, 0.72, 2.1),
            0.6534186351814163,
        );
        close(
            rt.perlin_turbulence(-2.2, -4., -1.7, 1.2, 0.6, 22.),
            0.4055267008364094,
        );
    }
}

#[test]
fn rotations_preserve_depth_across_transforms_and_reset() {
    let rt = Runtime::default();
    let [x, y, _] = rt.position(37);
    rt.translate3d(0., 0., 0.25);
    rt.rotate_x(std::f64::consts::FRAC_PI_2);
    rt.rotate_y(std::f64::consts::FRAC_PI_2);
    for (a, b) in rt.position(37).into_iter().zip([y, -0.25, -x]) {
        assert!((a - b).abs() < 1e-12);
    }
    rt.reset_transform();
    assert_eq!(rt.position(37), [x, y, 0.]);
}
