#[derive(Default)]
struct Kernel {
    playing: bool,
    paused: Option<f64>,
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        const FADE: [f64; 10] = [0.025, 0.033, 0.05, 0.075, 0.1, 0.2, 0.3, 0.4, 0.5, 1.0];
        c.alpha = FADE[h.num("fadeRate").clamp(1.0, 10.0) as usize - 1];
        c.fill_rect(0.0, 0.0, 320.0, 200.0, h.text("backgroundColor"));
        c.alpha = 1.0;

        let centered = h.flag("centered");
        let count = h.num("numColors").clamp(1.0, 6.0) as usize;
        let brush = if count == 1 {
            h.text("color1").to_owned()
        } else {
            let mut stops = Vec::with_capacity(count * 2);
            let step = (if centered { 0.5 } else { 1.0 }) / (count - 1) as f64;
            for i in 0..count {
                let col = h.text(&format!("color{}", i + 1));
                let at = i as f64 * step;
                if centered {
                    stops.push((0.5 + at, col));
                    stops.push((0.5 - at, col));
                } else {
                    stops.push((at, col));
                }
            }
            if h.flag("verticalGradient") {
                linear(0.0, 200.0, 0.0, 0.0, &stops)
            } else {
                linear(0.0, 0.0, 320.0, 0.0, &stops)
            }
        };
        let bins = h.audio().freq.map(|v| v as i32 as u8);
        let playing = bins.iter().any(|&v| v != 0);
        if playing {
            self.paused = None;
        } else if self.playing {
            self.paused = Some(h.time);
        }
        self.playing = playing;
        let idle = !playing
            && self
                .paused
                .is_none_or(|t| h.time - t > 1000.0 * h.num("secondsUntilIdle"));
        let width = h.num("barWidth");
        let threshold = 50.0 - h.num("soundSensitivity");
        let vertical = h.flag("verticalMovement");
        for (i, value) in bins.into_iter().enumerate() {
            if !idle && value as f64 <= threshold {
                continue;
            }
            let i = i as f64;
            match (vertical, centered) {
                (true, true) => {
                    c.fill_rect(0.0, 100.0 - i, 320.0, width, &brush);
                    c.fill_rect(0.0, 100.0 + i - width, 320.0, width, &brush);
                }
                (true, false) => c.fill_rect(0.0, 200.0 - i * 2.0, 320.0, width, &brush),
                (false, true) => {
                    c.fill_rect(160.0 - i * 2.0, 0.0, width, 200.0, &brush);
                    c.fill_rect(160.0 + i * 2.0 - width, 0.0, width, 200.0, &brush);
                }
                (false, false) => c.fill_rect(i * 4.0 - width, 0.0, width, 200.0, &brush),
            }
        }
    }
}
