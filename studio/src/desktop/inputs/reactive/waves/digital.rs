use super::*;

// Anchor the grid to the hit so resampling never reshuffles its pixels.
fn cell(v: f32) -> i32 {
    (v / 16.).round() as i32
}

fn repeat(v: f32, pitch: f32) -> f32 {
    (v - (v / pitch).round() * pitch).abs()
}

pub(super) fn paint(b: &mut Brush<'_>, kind: Reaction, age: f32) {
    // Cap discontinuous details at the stroke width before combining them
    // with the smooth bounds: a dark cell must not cull its whole tile.
    match kind {
        Pixels => {
            let front = age * 145.;
            b.stroke(20., 1., |x, y| {
                let (i, j) = (cell(x), cell(y));
                let delay = (i * 7 + j * 11 + i * j * 5).rem_euclid(17) as f32 * 2.;
                let arrival = 16. * i.abs().max(j.abs()) as f32 + delay;
                let edge = (x - 16. * i as f32).abs().max((y - 16. * j as f32).abs());
                let pixel = (arrival - front).abs().max(edge);
                let d = x.abs().max(y.abs()) - front;
                pixel.min(20.).max(d).max(-d - 40.)
            });
        }
        Checker => b.stroke(15., 1., |x, y| {
            let square = if (cell(x) + cell(y)) & 1 == 0 {
                0.
            } else {
                15.
            };
            let d = x.abs().max(y.abs()) - age * 160.;
            d.max(-d * 0.25).max(square)
        }),
        Barcode => b.stroke(12., 1., |x, y| {
            // Alternating single and double bars, revealed from the center.
            let bar = repeat(x + 32., 96.).min((repeat(x - 8., 96.) - 8.).max(0.));
            let d = x.abs() - age * 205.;
            bar.max(y.abs() - (age * 155.).min(28.))
                .max(d)
                .max(-d * 0.12)
        }),
        Glitch => {
            let shift = (age * 11.).sin() * 12.;
            b.stroke(11., 1., |x, y| {
                let row = cell(y);
                let skew = (row * 3).rem_euclid(7) as f32 - 3.;
                let offset = skew * (age * 46. + shift);
                let tear = (x - offset).abs() - 12. - 6. * skew.abs();
                let bounds = (x.abs() - age * 310.).max(y.abs() - age * 110.);
                tear.max(repeat(y, 16.) * 1.2).min(11.).max(bounds)
            });
        }
        Matrix => b.stroke(15., 1., |x, y| {
            // Neighboring columns start at different times and fall at
            // different rates, with a bright tip and a long trailing tail.
            let col = cell(x);
            let speed = 92. + (col * 5).rem_euclid(7) as f32 * 11.;
            let head = age * speed - 9. * col.abs() as f32;
            let drop = trail(y, x - 16. * col as f32, head, 0.25);
            let bounds = (x.abs() * 0.55 - age * 158. - 5.)
                .max(y - age * 158.)
                .max(-y);
            drop.min(15.).max(bounds)
        }),
        Binary => {
            // A hollow zero and a solid one slide apart like a bit pair.
            let shift = age * 104.;
            let height = (age * 95.).min(19.);
            b.stroke(13., 1., |x, y| {
                let zero = ((x + shift).abs().max(y.abs()) - height).abs();
                let one = (x - shift).abs().max(y.abs() - height);
                zero.min(one)
            });
        }
        Circuit => b.stroke(12., 1., |x, y| {
            // Split the trace into two parallel rails via 45-degree bends.
            let x = x.abs();
            let bend = (x - 16.).clamp(0., 22.);
            let wire = (y.abs() - bend).abs();
            let pad = radius(repeat(x - 48., 64.), y.abs() - 22.);
            let d = x + bend * 0.414 - age * 190.;
            wire.min((pad - 5.).max(0.)).max(d).max(-d * 0.09)
        }),
        Equalizer => b.stroke(12., 1., |x, y| {
            let col = cell(x);
            let phase = (col * 5).rem_euclid(9) as f32 * 9.;
            let height = repeat(age * 88. + phase, 80.) + 5.;
            let bar = ((x - 16. * col as f32).abs() * 1.4).max(-y - height);
            let bounds = (x.abs() - age * 185.).max(y.abs() - age * 170.).max(y);
            bar.min(12.).max(bounds)
        }),
        Scanline => {
            let head = age * 84.;
            b.stroke(14., 1., |x, y| {
                let line = (y - head).abs().min((y - head + 24.).abs() + 6.);
                line.max(x.abs() - age * 275.).max(-y)
            });
        }
        Synthwave => {
            let reach = age * 210.;
            let sun = 42. * (1. - (-age * 6.).exp());
            b.stroke(11., 1., |x, y| {
                let stripes = repeat(y, 20.).max(y);
                let disk = (radius(x, y) - sun).max(stripes);
                let rails = (x.abs() - y * 1.5).abs().min((x.abs() - y * 0.5).abs());
                let grid = rails.min(repeat(y - age * 64., 24.)).max(-y).max(0.);
                disk.min(grid).max(x.abs().max(y.abs()) - reach)
            });
        }
        _ => unreachable!(),
    }
}
