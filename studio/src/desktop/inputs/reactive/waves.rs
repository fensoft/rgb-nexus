//! Moving keyboard reactions. All distances are in scene pixels; the new
//! brushes compensate for the taller row pitch of the keyboard projection.
use super::{Layout, Reaction};
use Reaction::*;

pub(super) fn lifetime(kind: Reaction) -> f32 {
    match kind {
        Lightning => 0.95,
        Nova => 1.15,
        Rain | Embers => 1.45,
        Orbit => 1.7,
        Ripple | Cross | Comet | Sweep => 2.0,
        Echo | Prism | Diamond => 2.6,
        Frost => 3.2,
        Typing | Heatmap => unreachable!(),
    }
}

struct Brush<'a> {
    layout: &'a Layout,
    origin: [u16; 2],
    energy: &'a mut [f32],
    gain: f32,
}

impl Brush<'_> {
    fn stroke(&mut self, width: f32, strength: f32, distance: impl Fn(f32, f32) -> f32) {
        self.detail(width, strength, 20., distance);
    }

    fn detail(
        &mut self,
        width: f32,
        strength: f32,
        margin: f32,
        distance: impl Fn(f32, f32) -> f32,
    ) {
        let [x, y] = self.origin.map(f32::from);
        // A tile spans at most ±8 horizontally and ±5.34 vertically.
        // Allow both offsets together, including the zigzag's extra slope.
        self.layout.stroke(
            width,
            margin,
            |[u, v]| distance(u as f32 - x, (v as f32 - y) * (2.0 / 3.0)),
            |i, weight| self.energy[i] = self.energy[i].max(weight * strength * self.gain),
        );
    }
}

fn radius(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

// A round leading edge, a tapered wake and no trail behind the struck key.
fn trail(along: f32, across: f32, head: f32, taper: f32) -> f32 {
    let d = along - head;
    radius(d.max(-d * taper).max(-along), across)
}

pub(super) fn paint(
    layout: &Layout,
    energy: &mut [f32],
    kind: Reaction,
    origin: [u16; 2],
    age: f32,
    lifetime: f32,
) {
    let remaining = 1.0 - age / lifetime;
    if kind == Ripple {
        layout.illuminate(origin, age * 200.0, 14.0, |i, weight| {
            energy[i] = energy[i].max(weight * remaining);
        });
        return;
    }
    let mut brush = Brush {
        layout,
        origin,
        energy,
        gain: remaining * remaining * (3.0 - 2.0 * remaining),
    };
    match kind {
        Echo => {
            let front = age * 170.0;
            for (lag, strength) in [(0., 1.), (37., 0.64), (74., 0.36)] {
                if front + 14.0 > lag {
                    brush.stroke(14., strength, |x, y| (radius(x, y) - front + lag).abs());
                }
            }
        }
        Cross => brush.stroke(14., 1., |x, y| {
            let (x, y) = (x.abs(), y.abs());
            trail(x.max(y), x.min(y), age * 190., 0.22)
        }),
        Comet => brush.stroke(15., 1., |x, y| trail(x, y, age * 205., 0.18)),
        Rain => brush.stroke(16., 1., |x, y| trail(y, x, age * 165., 0.32)),
        Nova => {
            let front = age * 135.;
            brush.stroke(20. + front * 0.65, 1., |x, y| (radius(x, y) - front).abs());
            brush.stroke(18. + front, remaining * 0.85, radius);
        }
        Frost => {
            let reach = 20. + 95. * age / (age + 0.75);
            brush.stroke(reach, 0.55, radius);
            // Three intersecting axes form six gently growing ice crystals.
            brush.stroke(17., 1., |x, y| {
                let spoke = x.abs().min((0.5 * x.abs() - 0.866 * y.abs()).abs());
                spoke.max(radius(x, y) - reach * 0.58)
            });
        }
        Embers => {
            for (drift, rise, strength) in [(-52., 91., 0.85), (6., 150., 1.), (60., 117., 0.7)] {
                let sway = drift * age + 5. * (age * 8.).sin();
                brush.stroke(16., strength, |x, y| trail(-y, x - sway, age * rise, 0.58));
            }
        }
        Prism => brush.stroke(23., 1., |x, y| (radius(x, y) - age * 160.).abs()),
        Diamond => brush.stroke(17., 1., |x, y| (x.abs() + y.abs() - age * 180.).abs()),
        Orbit => {
            let r = 43. * (1. - (-age * 6.).exp());
            let (s, c) = (age * 6.).sin_cos();
            for (side, strength) in [(-1., 0.8), (1., 1.)] {
                brush.stroke(21., strength, |x, y| {
                    radius(x - side * r * c, y - side * r * s)
                });
            }
            brush.stroke(16., 0.48 * remaining, radius);
        }
        Sweep => brush.stroke(17., 1., |x, y| radius(x.abs() - age * 165., y)),
        Lightning => {
            let reach = age * 255.;
            brush.stroke(14., 1., |x, y| {
                // A fixed triangular path grows outwards, never flickering
                // or changing its branches between frames.
                let zig = 11. - ((x + 11.).rem_euclid(44.) - 22.).abs();
                let branch = (x.abs() - 24.).max(0.) * 0.68;
                let wire = (y - zig).abs();
                wire.min((wire - branch).abs()).max(x.abs() - reach)
            });
        }
        Typing | Ripple | Heatmap => unreachable!(),
    }
}

pub(super) fn color(kind: Reaction, [x, y]: [u16; 2], t: f32) -> [u8; 3] {
    if t == 0. {
        return [0; 3];
    }
    // Interpolate from the dim perimeter to the hot core of each stroke.
    let (edge, core) = match kind {
        Echo => ([88., 20., 255.], [236., 146., 255.]),
        Cross => ([0., 255., 125.], [159., 255., 229.]),
        Comet => ([255., 45., 6.], [255., 242., 157.]),
        Rain => ([5., 74., 255.], [97., 245., 255.]),
        Nova => ([255., 9., 77.], [255., 227., 164.]),
        Frost => ([29., 116., 255.], [213., 254., 255.]),
        Embers => ([255., 18., 0.], [255., 179., 43.]),
        Prism => {
            let hue = x as f32 / 96. + y as f32 / 288. + t * 0.12;
            return [0., 4., 2.].map(|shift| {
                let ramp = ((hue * 6. + shift).rem_euclid(6.) - 3.).abs() - 1.;
                (255. * t * (0.08 + 0.92 * ramp.clamp(0., 1.))).round() as u8
            });
        }
        Diamond => ([255., 15., 125.], [255., 153., 225.]),
        Orbit => ([86., 22., 255.], [143., 200., 255.]),
        Sweep => ([46., 255., 69.], [230., 255., 96.]),
        Lightning => ([72., 31., 255.], [226., 231., 255.]),
        Typing | Ripple | Heatmap => unreachable!(),
    };
    std::array::from_fn(|i| (t * (edge[i] + t * (core[i] - edge[i]))).round() as u8)
}
