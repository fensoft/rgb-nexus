#[derive(Default, Clone)]
struct Wave {
    phase: f64,
}
impl Wave {
    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let [bg, body, crest] = ["colorBg", "color1", "color2"].map(|k| hex(h.text(k)));
        let (frequency, turbulence) = if PACK {
            self.phase += dt * 0.96 * factor(h, "fxSpeed");
            (3. * factor(h, "fxAmount"), 3. * 0.15 * factor(h, "fxSize"))
        } else {
            self.phase = h.time / 1000. * h.num("speed") * 0.12;
            (h.num("frequency"), h.num("turbulence") * 0.15)
        };
        let t = self.phase;
        pixels(c, h, |x, y| {
            let offset = (y * TURN * 1.2 + t * 0.7).sin() * turbulence * 4.;
            let power = (0.5 + 0.5 * (x * frequency * TURN * 0.6 + offset + t).sin()).powf(1.6);
            if power < 0.6 {
                mix(bg, body, power / 0.6)
            } else {
                mix(body, crest, (power - 0.6) / 0.4)
            }
        });
    }
}
