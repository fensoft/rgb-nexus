// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: AleB-Roni
// Git repository: https://github.com/AleB-Roni/AleRGB
// Git commit: 6ef34d20f64077f530b84c136801b6303f43061b
// Source: https://github.com/AleB-Roni/AleRGB/blob/6ef34d20f64077f530b84c136801b6303f43061b/assets/effects/komet.html
// Source SHA-256: 7245f689f920ae486fe6cd8be99824d51c9e9df75c4c589dd756f8ce7aeb64df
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
    key: "7245f689f920ae486fe6cd8be99824d51c9e9df75c4c589dd756f8ce7aeb64df",
    title: "Kometen",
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
    comets: Vec<[f64; 5]>,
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

        let mode = h.text("mode");
        let spawn = || {
            let a = h.random() * PI * 2.;
            let hue = match mode {
                "Eis" => 180. + h.random() * 50.,
                "Feuer" => h.random() * 45.,
                _ => h.random() * 360.,
            };
            [
                160. - a.cos() * 200.,
                100. - a.sin() * 140.,
                a.cos(),
                a.sin(),
                hue,
            ]
        };
        self.comets.resize_with(n("count").round() as usize, spawn);
        c.fill_rect(
            0.,
            0.,
            320.,
            200.,
            &rgba(0., 0., 0., 0.32 - n("trail") * 0.028),
        );
        for comet in &mut self.comets {
            comet[0] += comet[2] * n("speed") * 0.4;
            comet[1] += comet[3] * n("speed") * 0.4;
            let [x, y, _, _, hue] = *comet;
            if !(-60. ..=380.).contains(&x) || !(-60. ..=260.).contains(&y) {
                *comet = spawn();
                continue;
            }
            let (a, b) = if mode == "Weiß" {
                ("white".into(), "rgba(255,255,255,0)".into())
            } else {
                (hsl(hue, 100., 70.), format!("hsla({hue},100%,50%,0)"))
            };
            c.begin();
            c.arc(x, y, 22., 0., TAU);
            c.fill(&radial(x, y, 0., x, y, 22., &[(0., &a), (1., &b)]));
        }
    }
}
impl Snapshot for Kernel {}
