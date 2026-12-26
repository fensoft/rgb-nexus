#[derive(Default, Clone)]
struct Scanner {
    phase: f64,
}
impl Scanner {
    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (vertical, width) = if PACK {
            self.phase += dt * 0.6 * factor(h, "fxSpeed");
            (h.flag("fxOption"), 20. * factor(h, "fxSize"))
        } else {
            self.phase = h.time / 1000. * h.num("speed") * 0.06;
            (h.flag("vertical"), h.num("barWidth"))
        };
        let [bg, bar, tail] = ["colorBg", "color1", "color2"].map(|k| hex(h.text(k)));
        background(c, bg);
        let length = if vertical { 200. } else { 320. };
        let m = self.phase % 2.;
        let pos = (m - 1.).abs() * length;
        let forward = if PACK {
            m >= 1.
        } else {
            let previous = (h.time / 1000. - 0.05) * h.num("speed") * 0.06;
            pos >= (previous % 2. - 1.).abs() * length
        };
        let mut band = |start: f64, end: f64, extent: f64, stops: &[(f64, &str)]| {
            let lo = start.min(end);
            if vertical {
                c.fill_rect(0., lo, 320., extent, &linear(0., start, 0., end, stops));
            } else {
                c.fill_rect(lo, 0., extent, 200., &linear(start, 0., end, 0., stops));
            }
        };
        let trail = width * 3.;
        band(
            pos,
            if forward { pos - trail } else { pos + trail },
            trail,
            &[(0., &css(tail, 0.7)), (1., &css(tail, 0.))],
        );
        band(
            pos - width / 2.,
            pos + width / 2.,
            width,
            &[
                (0., &css(bar, 0.)),
                (0.5, &css(bar, 1.)),
                (1., &css(bar, 0.)),
            ],
        );
    }
}
