const DENSE: bool = true;

#[derive(Default, Clone)]
struct Kernel {
    last: f64,
    x: f64,
    oscillation: f64,
    color: f64,
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.last) / 1000.0;
        self.last = h.time;
        let rate = h.num("oscillation");
        self.x += h.num("speed") * dt;
        self.oscillation += rate * dt;
        self.color += h.num("color_change_speed") / 100.0 * dt;
        let gain = if rate > 0.0 {
            0.5 + 0.5 * (self.oscillation * 0.1).sin()
        } else {
            1.0
        };
        let wave = if h.text("color_mode") == "Spectrum Cycle" {
            hsv_channels(self.color * 360.0 % 360.0 / 360.0, 1.0, 1.0).map(f64::round)
        } else {
            hex(h.text("wave_color"))
        };
        let background = hex(h.text("background_color"));
        let thickness = 0.01 * h.num("thickness") * 200.0;
        let glow = 0.01 * h.num("glow");
        let repeat = h.num("repeat");
        let amplitudes: [f64; 50] = std::array::from_fn(|i| {
            gain * ((h.audio().freq[i * 4] as i32 as i8 as f64).abs() / 128.0)
        });
        let mut peaks = [None; 320];
        for &[x, y] in h.points {
            let peak = *peaks[x as usize].get_or_insert_with(|| {
                let phase = (x as f64 + self.x) / 320.0 * 0.25 * repeat;
                let value: f64 = amplitudes
                    .iter()
                    .enumerate()
                    .map(|(i, amplitude)| {
                        amplitude * (phase * i as f64 * std::f64::consts::PI).sin()
                    })
                    .sum();
                // Preserve the original Float32Array rounding between the two passes.
                100.0 + value as f32 as f64 * 100.0
            });
            let delta = (peak - y as f64).abs();
            let shade = if delta > thickness {
                (delta / 200.0).powf(glow).min(1.0)
            } else {
                0.0
            };
            let mix = 1.0 - shade;
            let color = std::array::from_fn(|i| {
                (background[i] * (1.0 - mix) + wave[i] * mix).round() as u8
            });
            c.put(x as f64, y as f64, color);
        }
    }
}
