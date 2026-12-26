// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Crafterchen2
// Git repository: https://github.com/Crafterchen2/SignalRGB-PerlinHue
// Git commit: d97eb44ff3cfa1c472e0a24a4048908ee190dbe1
// Source: https://github.com/Crafterchen2/SignalRGB-PerlinHue/blob/d97eb44ff3cfa1c472e0a24a4048908ee190dbe1/perlinHue.html
// Source SHA-256: 050d0ccfa9d747a6be63411da1af12abf0fe8393a515327f705072767f7d40b4
// Kernel SHA-256: 3c7ba7bbb240712e5e5296e142c6f9e4c40d6c1d9e759f7d877a4cb0e37b07f3  visual/noise.rs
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
    key: "050d0ccfa9d747a6be63411da1af12abf0fe8393a515327f705072767f7d40b4",
    title: "Perlin Hue",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/noise.rs");
const HUE: bool = true;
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

        let size = n("scale").floor().max(1.);
        for &[x, y] in h.points {
            let u = (x as f64 / size).floor() / 10.;
            let v = (y as f64 / size).floor() / 10.;
            let sample = |s| noise(s, u, v, t / 10.);
            let style = if HUE {
                let a = sample(20);
                hsl(
                    (a * (a * 360.) + n("hueOffset")) % 360.,
                    n("saturation"),
                    n("brightness"),
                )
            } else {
                rgb(
                    sample(20).powi(2) * n("rMultiply"),
                    sample(80).powi(2) * n("gMultiply"),
                    sample(60).powi(2) * n("bMultiply"),
                )
            };
            c.fill_rect(x.into(), y.into(), 1., 1., &style);
        }
        self.phase += n("speed") / if HUE { 10. } else { 5. };
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
