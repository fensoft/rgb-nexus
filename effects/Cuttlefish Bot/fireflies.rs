// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Fireflies.html
// Source SHA-256: f34482bd5903e6b55ed4623f7ecfb1914857099343d66364ec88f6629cd9ea23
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
    key: "f34482bd5903e6b55ed4623f7ecfb1914857099343d66364ec88f6629cd9ea23",
    title: "Fireflies",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

#[derive(Default)]
struct Kernel {
    phase: f64,
    last: f64,
    flies: Vec<[f64; 5]>,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
    }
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

        self.flies.resize_with(n("count").round() as usize, || {
            [
                h.random() * 320.,
                h.random() * 200.,
                h.random() * 6.28,
                h.random() * 6.28,
                h.random() * 360.,
            ]
        });
        c.fill_rect(0., 0., 320., 200., "rgba(0,0,0,0.18)");
        for [x, y, a, p, hue] in &mut self.flies {
            *a += (h.random() - 0.5) * 0.3;
            *p += n("speed") / 600.;
            *x = (*x + a.cos() * n("speed") / 40. + 320.) % 320.;
            *y = (*y + a.sin() * n("speed") / 40. + 200.) % 200.;
            let b = 0.5 + 0.5 * (*p * 3.).sin();
            let color = if h.flag("rainbow") {
                format!("hsla({hue},100%,60%,{b})")
            } else {
                h.text("color").into()
            };
            let g = radial(
                *x,
                *y,
                0.,
                *x,
                *y,
                18.,
                &[(0., &color), (1., "transparent")],
            );
            c.alpha = b;
            c.fill_rect(*x - 18., *y - 18., 36., 36., &g);
            c.alpha = 1.;
        }
    }
}
impl Snapshot for Kernel {}
