#[derive(Default, Clone)]
struct Gradient {
    phase: f64,
}
impl Gradient {
    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let colors = ["color1", "color2", "color3"].map(|k| hex(h.text(k)));
        let (angle, scale) = if PACK {
            self.phase += dt * 0.18 * factor(h, "fxSpeed");
            (h.num("fxAngle"), 2. * factor(h, "fxSize"))
        } else {
            self.phase = h.time / 1000. * h.num("speed") * 0.03;
            (h.num("angle"), h.num("scale"))
        };
        let (sin, cos) = (angle * std::f64::consts::PI / 180.).sin_cos();
        pixels(c, h, |x, y| {
            let t = (x * 1.6 * cos + y * sin) / scale - self.phase;
            let position = (t - t.floor()) * 3.;
            let i = (position as usize).min(2);
            mix(colors[i], colors[(i + 1) % 3], position - i as f64)
        });
    }
}
