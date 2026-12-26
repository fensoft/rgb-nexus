#[derive(Default)]
struct Kernel {
    starts: Vec<f64>,
    last: f64,
    elapsed: f64,
    progress: f64,
}

impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, _: &Host) {
        self.starts.push(0.);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        const TRAVEL: f64 = 25_000.;
        let interval = 35_000. * 100. / h.num("lineFrequency");
        let speed = h.num("lineSpeed") / 100.;
        let dt = h.time - self.last;
        self.last = h.time;
        self.progress += dt / interval;
        self.elapsed += dt * speed;
        if self.progress >= 1. {
            let due = self.progress.floor();
            self.progress -= due;
            let spacing = interval * speed;
            let latest = self.elapsed - self.progress * spacing;
            // Reconstruct only pairs still on screen after a large time jump.
            let oldest = (due - 1.).min((TRAVEL / spacing).floor()) as usize;
            for i in (0..=oldest).rev() {
                self.starts.push(latest - i as f64 * spacing);
            }
        }
        c.fill_rect(0., 0., 320., 200., "black");
        self.starts.retain(|start| self.elapsed - start < TRAVEL);
        for &start in &self.starts {
            let distance = 600. * (self.elapsed - start) / TRAVEL;
            for (x, color) in [
                (distance - 49., "rightwardLineColor"),
                (551. - distance, "leftwardLineColor"),
            ] {
                c.save();
                c.translate(x, 20.);
                c.rotate(3. * std::f64::consts::PI / 4.);
                c.translate(-500., -20.);
                c.fill_rect(0., 0., 1000., 40., h.text(color));
                c.restore();
            }
        }
    }
}
