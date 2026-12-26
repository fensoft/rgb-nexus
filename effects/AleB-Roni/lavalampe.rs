// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: AleB-Roni
// Git repository: https://github.com/AleB-Roni/AleRGB
// Git commit: 6ef34d20f64077f530b84c136801b6303f43061b
// Source: https://github.com/AleB-Roni/AleRGB/blob/6ef34d20f64077f530b84c136801b6303f43061b/assets/effects/lavalampe.html
// Source SHA-256: e2bb5897318647aba4d680a2749f4c392fada34e9b176fea8f166522ad0a837e
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    non_snake_case
)]
use super::*;
pub(super) const INFO: Info = Info {
    key: "e2bb5897318647aba4d680a2749f4c392fada34e9b176fea8f166522ad0a837e",
    title: "Lavalampe",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

const DENSE: bool = true;

#[derive(Default, Clone)]
struct Kernel {
    phase: f64,
    last: f64,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {}
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let n = |key: &str| h.num(key);
        let dt = if self.last == 0. {
            0.
        } else {
            ((h.time - self.last) / 1000.).min(0.1)
        };
        let elapsed = (h.time - self.last) / 1000.;
        self.last = h.time;
        self.phase += h.num("speed") / 900.0;
        let t = self.phase;

        let (a, b, g) = (
            hex(h.text("colorA")),
            hex(h.text("colorB")),
            hex(h.text("bg")),
        );
        let blobs: Vec<_> = (0..n("blobs").round() as usize)
            .map(|i| {
                let i = i as f64;
                (
                    40. + (t * (0.7 + i * 0.13) + i * 2.1).sin() * 80. * 0.38,
                    25. + (t * (0.5 + i * 0.17) + i * 1.3).cos() * 50. * 0.42,
                    6. + (i % 3.) * 3.,
                )
            })
            .collect();
        for &[x, y] in h.points {
            if x >= 80 || y >= 50 {
                continue;
            }
            let offset = y as usize * 80 + x as usize;
            if offset >= 4000 {
                continue;
            }
            let (u, v) = ((offset % 80) as f64, (offset / 80) as f64);
            let value: f64 = blobs
                .iter()
                .map(|&(cx, cy, r)| r * r / ((u - cx).powi(2) + (v - cy).powi(2) + 1.))
                .sum();
            let inside = ((value - 0.8) * 2.5).clamp(0., 1.);
            let glow = (value * 0.6).min(1.);
            c.put(
                u,
                v,
                [0, 1, 2].map(|i| {
                    byte(g[i] * (1. - glow) + (a[i] * inside + b[i] * (1. - inside)) * glow)
                }),
            );
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
