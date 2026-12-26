#[derive(Default)]
struct Kernel {
    last: Option<f64>,
    offset: f64,
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let previous = self.last.replace(h.time).unwrap_or(h.time);
        let dt = ((h.time - previous) / 1000.).clamp(0., 0.1);
        let span = h.num("fadeSize").clamp(20., 320.);
        let direction = if h.flag("reverse") { -1. } else { 1. };
        self.offset = (self.offset + h.num("speed").clamp(1., 200.) * dt * direction) % span;
        c.clear_rect(0., 0., 320., 200.);
        for (y, offset, first, second) in [
            (0., self.offset, h.text("topColor1"), h.text("topColor2")),
            (
                100.,
                -self.offset,
                h.text("bottomColor1"),
                h.text("bottomColor2"),
            ),
        ] {
            let mut x = (offset + span) % span - span;
            while x < 320. + span {
                let band = linear(
                    x,
                    y,
                    x + span,
                    y,
                    &[(0., first), (0.5, second), (1., first)],
                );
                c.fill_rect(x, y, span + 1., 100., &band);
                x += span;
            }
        }
    }
}
