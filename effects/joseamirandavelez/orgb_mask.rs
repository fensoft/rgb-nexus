// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Mask.html
// Source SHA-256: 1f9810b0add2b6a6f953fe1a65154622deeb418ed37d3c25cb99d788620e8290
// Kernel SHA-256: e3164c96e8166a7f812cea4e114a5ea7e7513133deeebe90b32cd935def82e13  orgb/math.rs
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
    key: "1f9810b0add2b6a6f953fe1a65154622deeb418ed37d3c25cb99d788620e8290",
    title: "ORGB: Mask",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

const DENSE: bool = true;

light_kernel!("orgb/math.rs");

#[derive(Default, Clone)]
struct Kernel {
    last: f64,
    phase: f64,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let now = h.time;
        let dt = (now - self.last) / 1000.0;
        self.last = now;
        let n = |key: &str| h.num(key);
        let random = h.flag("random_colors");
        let speed = n("speed");
        {
            let (left, top) = (n("x_pos"), n("y_pos"));
            let xr = left..left + n("width");
            let yr = top..top + n("height");
            let a = hex(h.text("color_inside")).map(byte);
            let b = hex(h.text("color_outside")).map(byte);
            let invert = h.flag("invert_colors");
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let inside = xr.contains(&(x / 320.0)) && yr.contains(&(y / 200.0));
                c.put(x, y, if inside != invert { a } else { b });
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
