#[derive(Default)]
struct Kernel {
    peaks: Vec<f64>,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "rgba(0,0,0,0.35)");
        let count = h.num("bars").round().clamp(1.0, 200.0) as usize;
        let width = 320.0 / count as f64;
        let gain = h.num("gain") / 40.0;
        let start = h.num("hueStart");
        let range = h.num("hueEnd") - start;
        let mirror = h.flag("mirror");
        let top = |v: f64| (200.0 - v * 200.0) / if mirror { 2.0 } else { 1.0 };
        self.peaks.resize(self.peaks.len().max(count), 0.0);
        let per = h.audio().freq.len() / count;
        for (i, samples) in h.audio().freq.chunks_exact(per).take(count).enumerate() {
            let fraction = i as f64 / count as f64;
            let max = samples.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
            let v = (max / 127.0 * gain * (1.0 + fraction)).min(1.0);
            self.peaks[i] = v.max(self.peaks[i] - 0.02);
            let color = hsl(start + range * fraction, 100.0, 50.0);
            let x = i as f64 * width;
            c.fill_rect(x, top(v), width - 1.0, v * 200.0, &color);
            c.fill_rect(x, top(self.peaks[i]), width - 1.0, 2.0, "#fff");
        }
    }
}
