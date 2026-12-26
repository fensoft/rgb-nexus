#[derive(Default)]
struct Kernel {
    level: f64,
    hue: f64,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let signal = ((h.audio().level + 100.0) / 100.0).max(0.0);
        let target = (signal.powf(3.0) * h.num("gain") / 25.0).min(1.0);
        self.level = if target > self.level {
            target
        } else {
            self.level * 0.9
        };
        self.hue = self.hue * 0.95 + h.audio().density * 360.0 * 0.05;
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "#000");
        let tone = if h.flag("toneColor") {
            hsl(self.hue, 100.0, 50.0)
        } else {
            h.text("color").to_owned()
        };
        let brush = radial(
            160.0,
            100.0,
            0.0,
            160.0,
            100.0,
            40.0 + self.level * 200.0,
            &[(0.0, &tone), (1.0, "rgba(0,0,0,0)")],
        );
        c.alpha = (0.15 + self.level).min(1.0);
        c.fill_rect(0.0, 0.0, 320.0, 200.0, &brush);
        c.alpha = 1.0;
    }
}
