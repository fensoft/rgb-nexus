//! Geometric reactions in the brush's pitch-corrected coordinates.
use super::*;
use std::f32::consts::FRAC_1_SQRT_2;

// Rotate the sampling frame, evaluating the angle only once per pulse.
fn frame(angle: f32) -> impl Fn(f32, f32) -> (f32, f32) {
    let (s, c) = angle.sin_cos();
    move |x, y| (c * x + s * y, c * y - s * x)
}

// Fold six identical sectors onto a single spoke and its upper half-branch.
fn sector(x: f32, y: f32) -> (f32, f32) {
    let (x, y) = (x.abs(), y.abs());
    if 0.866 * y > 0.5 * x {
        (0.5 * x + 0.866 * y, (0.866 * x - 0.5 * y).abs())
    } else {
        (x, y)
    }
}

pub(super) fn paint(b: &mut Brush<'_>, kind: Reaction, age: f32) {
    match kind {
        Halo => {
            let lift = 30. * age;
            let band = 24. * (1. - (-8. * age).exp()) + 4. * (5. * age).sin();
            b.stroke(13., 1., |x, y| (radius(0.65 * x, y + lift) - band).abs());
        }
        Sonar => {
            // A pair of opposed transducers sends out successive arcs.
            let front = 155. * age;
            b.stroke(14., 1., |x, y| {
                let r = radius(x, y);
                let ping = ((front - r + 26.).rem_euclid(52.) - 26.).abs();
                ping.max(r - front).max(y.abs() - 0.64 * x.abs())
            });
        }
        Tidal => {
            let reach = 185. * age;
            b.stroke(16., 1., |x, y| {
                let edge = (x.abs() - reach).max(y.abs() - 15.);
                if edge >= 16. {
                    return edge;
                }
                let crest = 15. * (x * 0.08 - age * 6.).sin();
                (y - crest).abs().max(edge)
            });
        }
        Shockwave => {
            let front = 270. * age / (1. + 0.85 * age);
            b.detail(16., 1., 25., |x, y| {
                // Corrugate the leading edge and leave a softer wake.
                let ridge = ((x.abs() + y.abs() * 0.6).rem_euclid(36.) - 18.).abs();
                let d = radius(x, y) - front + ridge - 9.;
                d.max(-0.49 * d)
            });
        }
        Hourglass => {
            let h = 49. * (1. - (-4. * age).exp());
            b.stroke(12., 1., |x, y| {
                let (x, y) = (x.abs(), y.abs());
                let wall = (x - 0.78 * y).abs().max(y - h);
                let cap = (y - h).abs().max(x - 0.78 * h);
                wall.min(cap)
            });
            let grain = h * (1.6 * age - 1.);
            b.stroke(13., 0.85, |x, y| radius(x, y - grain).max(y.abs() - h));
        }
        Spiral => {
            let reach = 146. * age;
            let pitch = 58. / std::f32::consts::TAU;
            // One turn per 58 px. Cap at r to smooth out the polar singularity.
            b.detail(14., 1., 29., |x, y| {
                let r = radius(x, y);
                if r > reach + 14. {
                    return r - reach;
                }
                let phase = r - pitch * y.atan2(x) - age * 44.;
                let arm = ((phase + 29.).rem_euclid(58.) - 29.).abs();
                arm.min(r).max(r - reach)
            });
        }
        Whirlpool => {
            // Two opposing semicircular currents wind in as the pool drains.
            let rotate = frame(-3.8 * age);
            let r = 43. * (1. - (-5. * age).exp()) / (1. + 0.45 * age);
            b.stroke(13., 1., |x, y| {
                let (x, y) = rotate(x, y);
                let a = (radius(x - r, y) - r).abs().max(-y);
                let b = (radius(x + r, y) - r).abs().max(y);
                a.min(b)
            });
        }
        Portal => {
            let open = 1. - (-6. * age).exp();
            let drift = 65. * age;
            let tilt = (age * 3.).sin() * 0.42;
            b.stroke(12., 1., |x, y| {
                let u = x.abs() - drift - y * tilt;
                (radius(u, y * 0.56) - 17. * open).abs()
            });
        }
        Radar => {
            let rotate = frame(4.6 * age);
            let reach = 85. * (1. - (-4. * age).exp());
            b.stroke(12., 0.42, |x, y| (radius(x, y) - reach).abs());
            b.stroke(16., 1., |x, y| {
                let (along, across) = rotate(x, y);
                across
                    .max(-0.47 * across)
                    .max(-along)
                    .max(radius(x, y) - reach)
            });
        }
        Vortex => {
            // Nested tilted ellipses spiral down a funnel towards its throat.
            let open = 1. - (-5. * age).exp();
            for i in 0..3 {
                let depth = (age * 0.65 + i as f32 / 3.).fract();
                let r = 60. * open * (1. - depth);
                let rotate = frame(2.4 * age + depth);
                let strength = (depth * (1. - depth) * 6.).min(1.);
                b.stroke(13., strength, |x, y| {
                    let (u, v) = rotate(x, y);
                    (radius(u * 0.56, v + r * 0.32) - r * 0.58).abs()
                });
            }
        }
        Square => {
            let rotate = frame(age * 0.85);
            b.stroke(13., 1., |x, y| {
                let (u, v) = rotate(x, y);
                (u.abs().max(v.abs()) - age * 126.).abs()
            });
        }
        Hexagon => b.stroke(13., 1., |x, y| (sector(x, y).0 - age * 144.).abs()),
        Triangle => {
            let rotate = frame(-0.55 * age);
            b.stroke(13., 1., |x, y| {
                let (u, v) = rotate(x, y);
                (v.max(0.866 * u.abs() - 0.5 * v) - age * 86.).abs()
            });
        }
        Starburst => {
            let front = 210. * age;
            b.stroke(12., 1., |x, y| {
                let (x, y) = (x.abs(), y.abs());
                let ray = trail(x.max(y), x.min(y), front, 0.21);
                let spark = trail(
                    (x + y) * FRAC_1_SQRT_2,
                    (x - y) * FRAC_1_SQRT_2,
                    front * 0.7,
                    0.28,
                );
                ray.min(spark)
            });
        }
        Pinwheel => {
            let rotate = frame(3.2 * age);
            let reach = 76. * (1. - (-4. * age).exp());
            b.stroke(10., 1., |x, y| {
                let (u, v) = rotate(x, y);
                let blade = |a: f32, b: f32| (-b).max(b - 0.6 * a).max(a + 0.48 * b - reach);
                blade(u, v)
                    .min(blade(-u, -v))
                    .min(blade(v, -u))
                    .min(blade(-v, u))
                    .max(0.)
            });
        }
        Petals => {
            let rotate = frame(age * 0.75);
            let r = 39. * (1. - (-4. * age).exp());
            b.stroke(10., 1., |x, y| {
                let (u, v) = rotate(x, y);
                let (along, across) = sector(u, v);
                (radius((along - r) * 0.52, across) - 0.47 * r).abs()
            });
        }
        Snowflake => {
            let reach = 92. * (1. - (-2.7 * age).exp());
            b.stroke(10., 1., |x, y| {
                let (u, v) = sector(x, y);
                let fork = (v - (u - 0.49 * reach)).abs().max(v - reach * 0.24);
                v.min(fork).max(u - reach)
            });
        }
        Heart => {
            let size = (51. + 6. * (7. * age).sin()) * (1. - (-5. * age).exp());
            b.stroke(12., 1., |x, y| {
                let x = x.abs();
                // Join each semicircular lobe tangentially to the lower V.
                if x - y > 0.65 * size {
                    (radius(x - 0.4 * size, y + 0.25 * size) - 0.8 * FRAC_1_SQRT_2 * size).abs()
                } else {
                    radius(x, y + 0.65 * size).min((x + y - 0.95 * size).abs() * FRAC_1_SQRT_2)
                }
            });
        }
        Butterfly => {
            let span = (1. - (-6. * age).exp()) * (32. + 11. * (7. * age).cos());
            b.stroke(12., 1., |x, y| {
                let upper = (radius(x.abs() - span, y + 0.62 * span) - span).abs();
                let lower = (radius(x.abs() - span * 0.7, y - span) - 0.71 * span).abs();
                upper.min(lower).min(x.abs().max(y.abs() - span))
            });
        }
        Infinity => {
            let span = 47. * (1. - (-5. * age).exp());
            let rotate = frame(0.3 * (age * 3.).sin());
            b.stroke(12., 1., |x, y| {
                let (u, v) = rotate(x, y);
                let (u, v) = (u.abs(), v.abs());
                // Tangents to the rounded ends meet at the central crossing.
                if 0.8 * (u - span) + 0.6 * v > 0. {
                    (radius(u - span, v) - 0.6 * span).abs()
                } else {
                    (0.6 * u - 0.8 * v).abs()
                }
            });
        }
        _ => unreachable!(),
    }
}
