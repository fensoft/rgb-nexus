//! Direct LED sampling for the bundled Aurore sonore script.
use super::*;

pub(super) static INFO: Info = Info {
    key: "4a90d14e2c756bf0c31c0cdd70caa1648431030fa87001661a699f0e2bf5de3c",
    title: "Aurore sonore",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Spectrum>::default(),
};

#[derive(Default)]
struct Spectrum {
    heights: [f32; 22],
    previous: f64,
    silent_sites: models::Points,
}

impl Snapshot for Spectrum {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        // A paused remap renders onto a fresh surface, even during silence.
        Some(Box::new(Self {
            heights: self.heights,
            previous: self.previous,
            silent_sites: vec![],
        }))
    }
}

fn coverage(pixel: f64, start: f64, end: f64) -> f64 {
    (end.min(pixel + 1.) - start.max(pixel)).max(0.)
}

fn blend(dst: &mut [u8; 3], src: [f64; 3], alpha: f64, area: f64) {
    if area == 0. {
        return;
    }
    // Match tiny-skia's lowp pipeline: premultiply, scale by coverage,
    // then source-over. Each stage rounds up after dividing by 256.
    let scale = |x: u16, y: u16| (x * y + 255) >> 8;
    let alpha = (alpha as f32 * 255.) as u16;
    let mask = (area * 256.).round().min(255.) as u16;
    let opacity = scale(alpha, mask);
    for (out, color) in dst.iter_mut().zip(src) {
        let premul = scale(color.round() as u16, alpha);
        *out = (scale(premul, mask) + scale(*out as u16, 255 - opacity)).min(255) as u8;
    }
}

impl Light for Spectrum {
    fn supports(&self, values: &Value) -> bool {
        ["bassColor", "trebleColor"].iter().all(|&key| {
            values[key]
                .as_str()
                .and_then(|s| s.parse::<csscolorparser::Color>().ok())
                .is_some_and(|c| c.a == 1.)
        })
    }

    fn draw(&mut self, canvas: &mut Canvas, h: &Host) {
        let bins = &h.audio().freq;
        let release = (-(h.time - self.previous) / h.num("decay")).exp();
        self.previous = h.time;
        let sensitivity = h.num("sensitivity");
        for (i, height) in self.heights.iter_mut().enumerate() {
            let peak = bins[i * 200 / 22..(i + 1) * 200 / 22]
                .iter()
                .copied()
                .fold(0., f64::max);
            let target = (peak * sensitivity / 25500.).min(1.);
            *height = target.max(*height as f64 * release) as f32;
            // Below this threshold neither alpha nor edge coverage changes visibly.
            if *height < 1e-5 {
                *height = 0.;
            }
        }
        if self.heights == [0.; 22] {
            if self.silent_sites == h.points {
                return;
            }
            self.silent_sites.clear();
            self.silent_sites.extend_from_slice(h.points);
        } else {
            self.silent_sites.clear();
        }

        let bass = hex(h.text("bassColor"));
        let treble = hex(h.text("trebleColor"));
        let middle = [153., 91., 255.];
        for &[x, y] in h.points {
            let x = f64::from(x);
            let y = f64::from(y);
            let t = (x + 0.5) / 320.;
            let (a, b, f) = if t < 0.52 {
                (bass, middle, t / 0.52)
            } else {
                (middle, treble, (t - 0.52) / 0.48)
            };
            let gradient = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f);
            let mut rgb = [6, 5, 26];
            // Adjacent 15px washes overlap; composite in script order.
            let column = (x as usize * 22) / 320;
            for i in column.saturating_sub(1)..=(column + 1).min(21) {
                let center = (i as f64 + 0.5) * 320. / 22.;
                let wash = coverage(x, center - 7.5, center + 7.5);
                if wash == 0. {
                    continue;
                }
                let v = f64::from(self.heights[i]);
                let radius = 3. + 97. * v;
                let top = 100. - radius;
                let bottom = 100. + radius;
                blend(&mut rgb, gradient, 0.06 + 0.18 * v, wash);
                // runtime/canvas.js maps roundRect to a rectangular path.
                // tiny-skia supersamples paths at 4x, unlike fillRect.
                let q = |v: f64| (v * 4.).round() / 4.;
                let body =
                    coverage(x, q(center - 6.), q(center + 6.)) * coverage(y, q(top), q(bottom));
                blend(&mut rgb, gradient, 0.24 + 0.76 * v, body);
                let tips = coverage(x, center - 5., center + 5.)
                    * (coverage(y, top, top + 2.) + coverage(y, bottom - 2., bottom));
                blend(&mut rgb, [255.; 3], 0.65 * v, tips);
            }
            canvas.put(x, y, rgb);
        }
    }
}
