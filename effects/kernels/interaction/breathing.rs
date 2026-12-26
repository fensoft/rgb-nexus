#[derive(Default, Clone)]
struct Breathing {
    phase: f64,
}
impl Breathing {
    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (dark, center) = if PACK {
            self.phase += dt * 1.5 * factor(h, "fxSpeed");
            (h.flag("fxOption"), 0.)
        } else {
            self.phase = h.time / 1000. * h.num("speed") * 0.25;
            (h.flag("dark"), h.num("centerGlow") / 100.)
        };
        let [a, b] = ["color1", "color2"].map(|k| hex(h.text(k)));
        let t = 0.5 - 0.5 * self.phase.cos();
        let col = if !dark {
            mix(a, b, t)
        } else if t < 0.5 {
            mix(a, [0.; 3], t * 2.)
        } else {
            mix(b, [0.; 3], (1. - t) * 2.)
        };
        c.op = "source-over".into();
        c.fill_rect(0., 0., 320., 200., &css(col, 1.));
        if center > 0. {
            let g = radial(
                160.,
                100.,
                0.,
                160.,
                100.,
                160.,
                &[(0., &css(WHITE, center * 0.6 * t)), (1., &css(WHITE, 0.))],
            );
            c.fill_rect(0., 0., 320., 200., &g);
        }
    }
}
