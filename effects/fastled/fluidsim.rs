// Rust port of https://github.com/FastLED/FastLED at aa69975f6f463b1c1287cdb22e643710f03c5714.
// Copyright (c) 2013 FastLED. MIT; see LICENSE.upstream.
// examples/FluidSim/FluidSim.ino; src/fl/fx/2d/{fluid_solver.h,fluid_sim.cpp.hpp};
// src/fl/gfx/colorutils.cpp.hpp. Concept by Stefan Petrick, solver by FastLED
// contributors following Jos Stam's Stable Fluids. FLUID_W=22, FLUID_H=6.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "fastled:fluidsim",
    name: "FluidSim",
    source: "FastLED",
    sha256: Some("d64fe9b4a90942c9b16db6c08c33f6c2683c34f3d31b88685cbee04117218531"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("viscosity", "Viscosity (×0.00001)", "number", 0, 100, 10),
        Parameter::new("diffusion", "Diffusion (×0.00001)", "number", 0, 100, 10),
        Parameter::new(
            "dissipation",
            "Density retention (‰)",
            "number",
            900,
            1000,
            995,
        ),
        Parameter::new("iterations", "Solver iterations", "number", 4, 40, 12),
        Parameter::new("force", "Force strength (×0.1)", "number", 5, 400, 120),
        Parameter::new("radius", "Splat radius (×0.1)", "number", 5, 120, 25),
        Parameter::new("jetSpeed", "Jet angle speed (%)", "number", 0, 100, 35),
        Parameter::new("dye", "Dye per second (×0.01)", "number", 0, 500, 90),
        Parameter::new("colorMode", "0 Heat · 1 Ink · 2 Aurora", "number", 0, 2, 0),
    ],
    create: || Box::<Fluid>::default(),
};

const W: usize = 22;
const H: usize = 6;
const STRIDE: usize = W + 2;
const SIZE: usize = STRIDE * (H + 2);
type Field = [f32; SIZE];

struct Fluid {
    u: Field,
    v: Field,
    d: Field,
    u0: Field,
    v0: Field,
    d0: Field,
    last: Option<u64>,
    viscosity: f32,
    diffusion: f32,
    dissipation: f32,
    iterations: usize,
    force: f32,
    radius: f32,
    jet_speed: f32,
    dye: f32,
    color_mode: u8,
}

impl Default for Fluid {
    fn default() -> Self {
        Self {
            u: [0.; SIZE],
            v: [0.; SIZE],
            d: [0.; SIZE],
            u0: [0.; SIZE],
            v0: [0.; SIZE],
            d0: [0.; SIZE],
            last: None,
            viscosity: 0.0001,
            diffusion: 0.0001,
            dissipation: 0.995,
            iterations: 12,
            force: 12.,
            radius: 2.5,
            jet_speed: 0.35,
            dye: 0.9,
            color_mode: 0,
        }
    }
}

fn cells() -> impl Iterator<Item = (usize, usize, usize)> {
    (1..=H).flat_map(|y| (1..=W).map(move |x| (x, y, y * STRIDE + x)))
}

// Ghost cells mirror scalars and tangential velocity; normal velocity changes sign.
fn boundary(f: &mut Field, axis: u8) {
    let sx = if axis == 1 { -1. } else { 1. };
    let sy = if axis == 2 { -1. } else { 1. };
    let bottom = STRIDE * (H + 1);
    for x in 1..=W {
        f[x] = sy * f[x + STRIDE];
        f[x + bottom] = sy * f[x + bottom - STRIDE];
    }
    for y in 1..=H {
        let j = y * STRIDE;
        f[j] = sx * f[j + 1];
        f[j + W + 1] = sx * f[j + W];
    }
    for (x, a) in [(0, 1), (W + 1, W)] {
        for (y, b) in [(0, STRIDE), (bottom, bottom - STRIDE)] {
            f[x + y] = 0.5 * (f[a + y] + f[x + b]);
        }
    }
}

fn solve(f: &mut Field, src: &Field, axis: u8, iterations: usize, weight: f32, recip: f32) {
    for _ in 0..iterations {
        for (_, _, i) in cells() {
            let sum = f[i - 1] + f[i + 1] + f[i - STRIDE] + f[i + STRIDE];
            f[i] = (src[i] + weight * sum) * recip;
        }
        boundary(f, axis);
    }
}
fn project(u: &mut Field, v: &mut Field, iterations: usize) {
    let h = 1. / W as f32;
    let mut div = [0.; SIZE];
    let mut p = [0.; SIZE];
    for (_, _, i) in cells() {
        div[i] = -0.5 * h * (u[i + 1] - u[i - 1] + v[i + STRIDE] - v[i - STRIDE]);
    }
    boundary(&mut div, 0);
    solve(&mut p, &div, 0, iterations, 1., 0.25);
    for (_, _, i) in cells() {
        u[i] -= 0.5 * (p[i + 1] - p[i - 1]) / h;
        v[i] -= 0.5 * (p[i + STRIDE] - p[i - STRIDE]) / h;
    }
    boundary(u, 1);
    boundary(v, 2);
}
fn advect(dst: &mut Field, src: &Field, u: &Field, v: &Field, axis: u8, dt: f32) {
    for (x, y, i) in cells() {
        let a = (x as f32 - dt * W as f32 * u[i]).clamp(0.5, W as f32 + 0.5);
        let b = (y as f32 - dt * H as f32 * v[i]).clamp(0.5, H as f32 + 0.5);
        let j = a as usize + STRIDE * b as usize;
        let (s, t) = (a.fract(), b.fract());
        dst[i] = (1. - s) * ((1. - t) * src[j] + t * src[j + STRIDE])
            + s * ((1. - t) * src[j + 1] + t * src[j + STRIDE + 1]);
    }
    boundary(dst, axis);
}
impl Fluid {
    fn step(&mut self, dt: f32) {
        let n = self.iterations;
        let a = dt * self.viscosity * W as f32 * W as f32;
        let b = dt * self.diffusion * W as f32 * W as f32;
        solve(&mut self.u0, &self.u, 1, n, a, 1. / (1. + 4. * a));
        solve(&mut self.v0, &self.v, 2, n, a, 1. / (1. + 4. * a));
        project(&mut self.u0, &mut self.v0, n);
        advect(&mut self.u, &self.u0, &self.u0, &self.v0, 1, dt);
        advect(&mut self.v, &self.v0, &self.u0, &self.v0, 2, dt);
        project(&mut self.u, &mut self.v, n);
        solve(&mut self.d0, &self.d, 0, n, b, 1. / (1. + 4. * b));
        advect(&mut self.d, &self.d0, &self.u, &self.v, 0, dt);
        let decay = self.dissipation.powf(dt * 60.);
        for d in &mut self.d {
            *d *= decay;
        }
    }

    fn inject(&mut self, time: f32, dt: f32) {
        let inv_r2 = 1. / (self.radius * self.radius);
        for k in 0..3 {
            let phase = time * self.jet_speed + k as f32 * 2.094;
            let angle = phase.sin() * 1.7 + (phase * 0.7).cos();
            let cx = (0.5 + 0.35 * (phase * 0.83).sin()) * W as f32;
            let cy = (0.5 + 0.35 * (phase * 0.61).cos()) * H as f32;
            let (fy, fx) = angle.sin_cos();
            for (x, y, i) in cells() {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                let w = (-(dx * dx + dy * dy) * inv_r2).exp();
                if w >= 0.001 {
                    self.u[i] += dt * (fx * self.force) * w;
                    self.v[i] += dt * (fy * self.force) * w;
                    self.d[i] += dt * self.dye * w;
                }
            }
        }
    }
}

impl Effect for Fluid {
    fn configure_pattern(&mut self, p: &[f64], _: Option<u32>) {
        self.viscosity = p[0] as f32 / 100000.;
        self.diffusion = p[1] as f32 / 100000.;
        self.dissipation = p[2] as f32 / 1000.;
        self.iterations = p[3] as usize;
        self.force = p[4] as f32 / 10.;
        self.radius = p[5] as f32 / 10.;
        self.jet_speed = p[6] as f32 / 100.;
        self.dye = p[7] as f32 / 100.;
        self.color_mode = p[8] as u8;
    }
    fn update(&mut self, ctx: &Context) {
        let now = ctx.now_ms as u64;
        let mut remaining = self
            .last
            .replace(now)
            .map_or(0.016, |old| now.saturating_sub(old) as f32 * 0.001);
        for _ in 0..4 {
            if remaining <= 0. {
                break;
            }
            let dt = remaining.min(0.05);
            self.inject(now as f32 * 0.001, dt);
            self.step(dt);
            remaining -= dt;
        }
    }
    fn render(&self, p: Point) -> Color {
        let density = self.d[(p.row as usize + 1) * STRIDE + p.col as usize + 1];
        let f = ((density - 0.020) / 0.300).clamp(0., 1.);
        let v = (255. * f) as u8;
        match self.color_mode {
            1 => [v, v / 3, ((255 - v) as f32 * f) as u8],
            2 => [v / 2, v, ((v / 4) as f32 + 40. * f) as u8],
            _ => {
                let heat = ((v as u16 * 191) >> 8) as u8 + u8::from(v != 0);
                let ramp = (heat & 63) << 2;
                match heat >> 6 {
                    0 => [ramp, 0, 0],
                    1 => [255, ramp, 0],
                    _ => [255, 255, ramp],
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wall_reflects_only_normal_velocity() {
        let mut f = [1.; SIZE];
        boundary(&mut f, 1);
        assert_eq!((f[STRIDE], f[1], f[0]), (-1., 1., 0.));
        boundary(&mut f, 2);
        assert_eq!((f[STRIDE], f[1], f[0]), (1., -1., 0.));
    }
    #[test]
    fn half_cell_trace_interpolates_neighboring_density() {
        let mut d = [0.; SIZE];
        let mut src = [0.; SIZE];
        src[STRIDE + 1] = 1.;
        advect(&mut d, &src, &[1.; SIZE], &[0.; SIZE], 0, 0.5 / W as f32);
        assert_eq!(d[STRIDE + 2], 0.5);
    }
    #[test]
    fn uniform_dye_decays_without_drift() {
        let mut sim = Fluid::default();
        sim.d.fill(1.);
        sim.step(1. / 60.);
        assert!(sim.d.iter().all(|&d| (d - 0.995).abs() < 1e-5));
    }
}
