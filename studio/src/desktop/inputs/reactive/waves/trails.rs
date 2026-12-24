//! Flights, trails and particle effects, sampled directly at the pulse age.
use super::*;
use std::f32::consts::TAU;

fn dot(b: &mut Brush<'_>, u: f32, v: f32, width: f32, strength: f32) {
    b.stroke(width, strength, |x, y| radius(x - u, y - v));
}

// Reflect a straight path between two walls without tracking collisions.
fn bounce(distance: f32, span: f32) -> f32 {
    span - (distance.rem_euclid(2. * span) - span).abs()
}

pub(super) fn paint(b: &mut Brush<'_>, kind: Reaction, age: f32) {
    let open = (age * 6.).min(1.);
    match kind {
        TwinJets => b.stroke(16., 1., |x, y| {
            let y = y.abs();
            trail(0.9 * x + 0.44 * y, 0.9 * y - 0.44 * x, age * 180., 0.28)
        }),
        Boomerang => {
            // A spinning elbow flies out on one side of the loop and back on the other.
            let phase = age * 1.9;
            let (u, v) = (105. * phase.sin(), -26. * (2. * phase).sin());
            let (s, c) = (age * 7.).sin_cos();
            b.stroke(15., 1., |x, y| {
                let (x, y) = (x - u, y - v);
                let along = x * c + y * s;
                let across = (y * c - x * s).abs();
                (0.8 * along + 0.6 * across).abs().max(across - 24. * open)
            });
        }
        Corkscrew => b.stroke(15., 1., |x, y| {
            let coil = 18. * (x * 0.061 - age * 4.).sin();
            trail(x, y.abs() - coil.abs(), age * 153., 0.15)
        }),
        Zigzag => b.stroke(16., 1., |x, y| {
            let bend = bounce(18. - x * 1.1, 36.) - 18.;
            trail(-x, y - bend, age * 175., 0.19)
        }),
        Laser => {
            let (s, c) = (age * 2.6).sin_cos();
            b.stroke(12., 1., |x, y| {
                (x * s - y * c)
                    .abs()
                    .max((x * c + y * s).abs() - age * 310.)
            });
        }
        Railgun => {
            let head = age * 235.;
            b.stroke(13., 0.75, |x, y| trail(x, y.abs() - 16. * open, head, 0.11));
            b.stroke(16., 1., |x, y| radius(x - head, (y.abs() - 16.).max(0.)));
        }
        Slingshot => {
            // Stretch the two bands backwards, then let them snap to the posts.
            let head = -100. * age + 350. * (age - 0.28).max(0.);
            if head < 20. {
                let band = head.min(0.);
                let post = 20. * open;
                let length = radius(band, post).max(1.);
                b.stroke(14., 0.8 * (1. - head.max(0.) / 20.), |x, y| {
                    let distance = ((x - band) * post + y.abs() * band).abs() / length;
                    distance.max(x).max(band - x).max(y.abs() - post)
                });
            }
            dot(b, head, 0., 22., 1.);
        }
        Ricochet => {
            let [u, v] = b.origin.map(f32::from);
            for (lag, strength) in [(0., 1.), (0.07, 0.68), (0.14, 0.42), (0.21, 0.23)] {
                let t = (age - lag).max(0.);
                let x = bounce(u + t * 215., 319.) - u;
                let y = (bounce(v + t * 190., 199.) - v) * (2. / 3.);
                dot(b, x, y, 19., strength);
            }
        }
        Zipper => {
            let head = age * 140.;
            b.stroke(14., 1., |x, y| {
                // Alternating teeth converge into one seam behind the slider.
                let tooth = bounce(x, 32.) - 16.;
                let gap = (x.abs() - head + 28.).clamp(0., 28.);
                let seam = (y - tooth * (gap / 28.)).abs();
                seam.max(x.abs() - head).max((head - x.abs()) * 0.16)
            });
        }
        Pendulum => {
            let (s, c) = (1.15 * (age * 5.).sin()).sin_cos();
            let length = 46. * (1. - (-age * 7.).exp());
            b.stroke(13., 0.6, |x, y| {
                let along = s * x + c * y;
                (c * x - s * y).abs().max(-along).max(along - length)
            });
            dot(b, s * length, c * length, 22., 1.);
        }
        Fireflies => {
            for i in 0..5 {
                let phase = i as f32 * 2.4;
                let (s, c) = (phase + age * (2. + i as f32 * 0.43)).sin_cos();
                let x = (18. * (i as f32 - 2.) + 14. * c) * open;
                let y = 19. * s * open - 14. * age;
                dot(b, x, y, 17., 0.72 + 0.28 * (phase + age * 6.).sin());
            }
        }
        Volcano => {
            // Fast ejecta rise higher than the broad, low spray at the sides.
            for (drift, rise) in [(0., 172.), (64., 142.), (117., 100.)] {
                let height = age * (rise - age * 126.);
                b.stroke(18., 1., |x, y| radius(x.abs() - age * drift, y + height));
            }
            b.stroke(20., 0.65, |x, y| trail(-y, x, age * 110., 0.36));
        }
        Fountain => {
            // Continue the parabola along its tangent after 100 px so the
            // slope stays below 2 and a 22 px tile margin covers both axes.
            let head = age * 106.;
            b.detail(16., 1., 22., |x, y| {
                let d = x.abs().min(100.);
                let arc = d * (0.017 * d - 1.5) + 1.9 * (x.abs() - d);
                (y - arc)
                    .abs()
                    .max(x.abs() - head)
                    .max((head - x.abs()) * 0.09)
            });
        }
        Waterfall => {
            for (column, speed) in [(-24., 84.), (-8., 155.), (8., 122.), (24., 104.)] {
                b.stroke(14., 1., |x, y| {
                    trail(y, x - open * column, age * speed, 0.18)
                });
            }
        }
        Snowfall => {
            for (i, speed) in [42., 89., 26., 69., 48., 98., 33.].into_iter().enumerate() {
                let sway = (i as f32 * 1.7 + age * 4.).sin() * 9.;
                let x = (16. * (i as f32 - 3.) + sway) * open;
                dot(b, x, speed * age, 14., 0.95);
            }
        }
        Aurora => {
            let front = age * 190.;
            b.stroke(24., 1., |x, y| {
                let ridge = 16. * (x * 0.046 - age * 4.).sin();
                let d = y - ridge;
                // A bright lower edge with a diffuse curtain rising above it.
                (1.5 * d).max(-0.49 * d).max(x.abs() - front)
            });
        }
        Blossom => {
            let reach = 53. * (1. - (-age * 4.).exp());
            for i in 0..5 {
                let (s, c) = (TAU * i as f32 / 5. + age * 0.8).sin_cos();
                b.stroke(14., 1., |x, y| {
                    radius(0.56 * (x * c + y * s - reach), y * c - x * s)
                });
            }
            dot(b, 0., 0., 19., 0.8);
        }
        SolarFlare => {
            let (s, c) = (age * 1.7).sin_cos();
            let reach = age * 199.;
            b.stroke(14., 1., |x, y| {
                let (a, b) = ((c * x + s * y).abs(), (c * y - s * x).abs());
                let rays = a.min(b).max(a.max(b) - reach);
                let sparks = ((a - b).abs() * 0.71).max((a + b) * 0.71 - reach * 0.64);
                rays.min(sparks).max(radius(x, y) * 0.09)
            });
            b.stroke(22. + 24. * open, 1., radius);
        }
        Wind => {
            let head = age * 163.;
            b.stroke(13., 1., |x, y| {
                let bend = 11. * ((x - head) * 0.04).sin();
                let lane = y - bend;
                let middle = trail(x, lane, head, 0.18);
                let edges = trail(x, lane.abs() - open * 23., head * 0.65, 0.25);
                middle.min(edges)
            });
        }
        MeteorShower => {
            for (offset, speed) in [(-31., 120.), (0., 177.), (28., 87.)] {
                b.stroke(16., 1., |x, y| {
                    let x = x - offset * open;
                    trail(0.8 * y - 0.6 * x, 0.8 * x + 0.6 * y, age * speed, 0.36)
                });
            }
        }
        _ => unreachable!(),
    }
}
