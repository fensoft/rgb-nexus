#[derive(Default)]
struct Kernel {
    time: f64,
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let boost = if h.flag("audioReact") {
            1.0 + h.audio().freq[..16].iter().sum::<f64>() / (16.0 * 255.0) * 3.0
        } else {
            1.0
        };
        self.time += h.num("speed") / 600.0 * boost;
        let t = self.time;
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "rgba(0,0,0,0.35)");
        let count = h.num("rings").round();
        for i in 0..count as usize {
            let z = (i as f64 / count + t) % 1.0;
            let radius = z.powf(2.4) * 260.0;
            let hue = (h.num("hueShift") + i as f64 * (360.0 / count) + t * 60.0) % 360.0;
            c.width = 2.0 + z * 14.0;
            c.begin();
            c.ellipse(
                160.0 + (t * 2.0).sin() * 20.0 * (1.0 - z),
                100.0 + (t * 1.5).cos() * 10.0 * (1.0 - z),
                radius,
                radius * 0.7,
                0.0,
                0.0,
                std::f64::consts::TAU,
            );
            c.stroke(&hsl(hue, 100.0, 30.0 + z * 35.0));
        }
    }
}
