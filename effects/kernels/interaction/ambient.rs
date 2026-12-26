#[derive(Default)]
struct Kernel {
    frames: u64,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, _: &Host) {
        c.fill_rect(0., 0., 320., 200., "black");
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        // With the host's empty sensors array there is no capture stream.
        // Screen Copy holds each diagnostic swatch; Scaled Average averages
        // black with black, overwriting even the diagnostic swatch.
        self.frames += 1;
        if h.text("mode") == "Scaled Average" {
            c.fill_rect(0., 0., 320., 200., "black");
        } else if self.frames % 60 == 0 {
            let v = (self.frames as f64 * 0.01).sin() * 127. + 128.;
            c.fill_rect(0., 0., 320., 200., &rgb(v, v * 0.5, v * 0.3));
        }
    }
}
