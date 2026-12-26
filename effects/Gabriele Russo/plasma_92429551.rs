// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1
// Source: https://github.com/MrMoraleDev/Lightloom/blob/dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1/effects/plasma.html
// Source SHA-256: 9242955114171ecb09b6139d66cef546f34b42f28085adb0cd42c92f2744bbc1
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
    key: "9242955114171ecb09b6139d66cef546f34b42f28085adb0cd42c92f2744bbc1",
    title: "Plasma",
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

        let t = self.phase;

        self.phase += dt * n("speed") / 15.;
        let k = 0.06 * 60. / n("scale").max(10.);
        let mut lut = [[0; 3]; 256];
        for (i, p) in lut.iter_mut().enumerate() {
            let a = i as f64 / 256. * PI * 2.;
            *p = match h.text("palette") {
                "Ocean" => [0., 128. + 127. * a.sin(), 160. + 95. * a.cos()],
                "Lava" => [200. + 55. * a.sin(), 80. + 80. * (a * 2.).sin(), 0.],
                _ => [
                    128. + 127. * a.sin(),
                    128. + 127. * (a + 2.094).sin(),
                    128. + 127. * (a + 4.189).sin(),
                ],
            }
            .map(|v| v as u8);
        }
        // The shim sparsifies x/y, but the original write cursor advances
        // linearly. Preserve its packed indexing at the sampling boundary.
        for &[x, y] in h.points {
            let color = h
                .points
                .get(y as usize * 320 + x as usize)
                .map(|&[u, v]| {
                    let (u, v) = (u as f64, v as f64);
                    let t = self.phase;
                    let r = ((u - 160.).powi(2) + (v - 100.).powi(2)).sqrt();
                    let value = (u * k + t).sin()
                        + ((v * k + t) * 0.7).sin()
                        + ((u + v) * k * 0.5 + t * 1.3).sin()
                        + (r * k - t).sin();
                    lut[((value + 4.) * 32.) as usize & 255]
                })
                .unwrap_or_default();
            c.put(x.into(), y.into(), color);
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
