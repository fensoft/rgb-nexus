#[derive(Default)]
struct Kernel {
    hue: f64,
    trail: Vec<(f64, f64, String, f64)>,
}
impl Light for Kernel {
    fn supports(&self, values: &Value) -> bool {
        values["fadeRate"].as_f64().is_some_and(|v| v > 0.)
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        c.save();
        c.fill_rect(0., 0., 320., 200., h.text("backgroundColor"));
        let size = h.num("pixelSize");
        let time = h.now / ((32. - h.num("speed")) * (20. / size));
        for i in 4..64 {
            let i = i as f64 / 4.;
            let a = (time * (16. - i)) * (std::f64::consts::PI / 180.);
            let x = (16. + a.sin() * i) * size - size / 2.;
            let y = (10. + a.cos() * i) * size - size / 2.;
            let style = match h.text("colorMode") {
                "Vertical Rainbow" => hsl(x / 320. * 360. + self.hue, 100., 50.),
                "Horizontal Rainbow" => hsl(y / 200. * 360. + self.hue, 100., 50.),
                "Color Cycle" => hsl(self.hue, 100., 50.),
                _ => h.text("customColor").into(),
            };
            self.trail.push((x, y, style, 1.));
        }
        self.trail.retain_mut(|(x, y, color, a)| {
            if *a <= 0. {
                return false;
            }
            *a = (*a - 0.02 * h.num("fadeRate")).max(0.);
            c.save();
            c.translate(*x, *y);
            c.alpha = *a;
            c.fill_rect(0., 0., size, size, color);
            c.restore();
            true
        });
        self.hue = (self.hue + h.num("colorCycleSpeed") / 20.) % 360.;
        c.restore();
    }
}
