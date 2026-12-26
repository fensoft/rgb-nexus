#[derive(Default)]
struct Kernel {
    pulse: f64,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        // engine.sensors lacks cpu and gpu, so metrics normalize to zero.
        self.pulse += 0.05;
        let t = 0.5 + 0.5 * self.pulse.sin();
        let col = hex(h.text("coolColor"));
        let [r, g, b] = col.map(|v| (v * 0.12 + (v * 0.35 - v * 0.12) * t).round());
        c.fill_rect(0., 0., 320., 200., &rgb(r, g, b));
        c.fill_rect(0., 194., 320., 6., h.text("coolColor"));
        if h.flag("showText") {
            let label = match h.text("metric") {
                "GPU temp" | "GPU load" => "GPU",
                _ => "CPU",
            };
            c.text("—", 160., 106., "#fff", "54px", "center");
            c.text(label, 160., 134., "#fff", "20px", "center");
        }
    }
}
