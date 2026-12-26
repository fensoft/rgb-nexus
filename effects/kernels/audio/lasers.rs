#[derive(Default)]
struct Kernel {
    frame: f64,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::PI;
        let origins: &[(f64, f64)] = match h.text("originMode") {
            "Top" => &[(160.0, 0.0)],
            "Bottom" => &[(160.0, 200.0)],
            "Corners" => &[(0.0, 0.0), (320.0, 0.0), (0.0, 200.0), (320.0, 200.0)],
            _ => &[(160.0, 100.0)],
        };
        let band = |indices: [usize; 3]| {
            if h.flag("soundResponsive") {
                indices
                    .map(|i| h.audio().freq[i] as i32 as u8 as f64)
                    .iter()
                    .sum::<f64>()
                    / 3.0
                    / 255.0
            } else {
                0.0
            }
        };
        let bass = band([2, 3, 4]) * (h.num("bassSensitivity") / 100.0);
        let treble = band([100, 120, 150]);
        let sensitivity = h.num("trebleSensitivity") / 100.0;
        let count = h.num("laserCount");
        let per_origin = count / origins.len() as f64;
        let phase = self.frame * (h.num("sweepSpeed") / 1000.0);
        let range = h.num("sweepRange") * (PI / 180.0) / 2.0;
        let rotation = self.frame * (h.num("rotationSpeed") / 1000.0);
        let shift = self.frame * (h.num("colorSpeed") / 1000.0);
        let ramp = Ramp::new(h, "customColor1", "customColor2");

        c.op = "source-over".into();
        c.fill_rect(
            0.0,
            0.0,
            320.0,
            200.0,
            &rgba(0.0, 0.0, 0.0, 1.0 - h.num("trailAmount") / 100.0),
        );
        c.op = "lighter".into();
        c.width = 1.0 + 4.0 * bass;
        for &(x, y) in origins {
            for i in 0..per_origin.ceil() as usize {
                let i = i as f64;
                let sweep = (phase + i).sin() * range;
                let jitter = (h.random() - 0.5) * treble * sensitivity;
                let angle = i / per_origin * PI * 2.0 + rotation + sweep + jitter;
                let [r, g, b] = ramp.at((shift + i / count) % 1.0);
                c.begin();
                c.move_to(x, y);
                c.line_to(x + angle.cos() * 480.0, y + angle.sin() * 480.0);
                c.stroke(&rgba(r, g, b, 0.5 + 0.5 * bass));
            }
        }
        self.frame += 1.0;
    }
}
