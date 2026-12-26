#[derive(Default)]
struct Kernel {
    heights: Vec<f64>,
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "#000");
        let count = h.num("bars").clamp(4.0, 50.0).round() as usize;
        let width = 320.0 / count as f64;
        let gain = h.num("sensitivity") / 100.0;
        let per = h.audio().freq.len() / count;
        self.heights.resize(self.heights.len().max(count), 0.0);
        for (i, samples) in h.audio().freq.chunks_exact(per).take(count).enumerate() {
            let sum: f64 = samples.iter().map(|x| x.abs()).sum();
            let target = (sum / per as f64 / 127.0 * gain).min(1.0);
            self.heights[i] = target.max(self.heights[i] - 0.03);
            let height = (self.heights[i] * 200.0).max(2.0);
            let color = if h.text("colourMode") == "Single" {
                h.text("barColor").to_owned()
            } else {
                hsl((i as f64 / count as f64 * 300.0).round(), 100.0, 50.0)
            };
            c.fill_rect(
                (i as f64 * width).floor() + 1.0,
                200.0 - height,
                width.ceil() - 2.0,
                height,
                &color,
            );
        }
    }
}
