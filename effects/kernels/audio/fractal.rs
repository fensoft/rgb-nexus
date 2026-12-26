const DENSE: bool = true;

#[derive(Default, Clone)]
struct Kernel {
    frame: f64,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{LN_2, TAU};
        let percent = |name| h.num(name) / 100.0;
        let mut zoom = percent("zoom");
        let mut pan_x = percent("panX");
        let mut pan_y = percent("panY");
        let mut offset = self.frame * (h.num("colorSpeed") / 1000.0);
        let mut real = percent("julia_c_real");
        let mut imag = percent("julia_c_imag");
        if h.flag("enableMotion") {
            let phase = self.frame * (h.num("motionSpeed") / 1000.0);
            pan_x += 0.3 * (phase * 0.5).cos() / zoom;
            pan_y += 0.3 * (phase * 0.5).sin() / zoom;
            zoom += 0.5 * (phase * 0.3).sin();
        }
        if h.flag("soundResponsive") {
            let band = |indices: [usize; 3]| {
                indices
                    .map(|i| h.audio().freq[i] as i32 as u8 as f64)
                    .iter()
                    .sum::<f64>()
                    / 765.0
            };
            zoom += band([1, 2, 3]) * percent("bassReact") * 3.0;
            offset += band([100, 120, 140]) * percent("trebleReact") * 5.0;
            let shift = (band([30, 40, 50]) - 0.5) * percent("midsReact");
            real += shift;
            imag += shift;
        }
        let limit = h.num("maxIterations") as usize;
        let mandelbrot = h.text("fractalType") == "Mandelbrot Set";
        let inside = h.flag("paintInside");
        let invert = h.flag("invertColors");
        let ramp = Ramp::new(h, "color1", "color2");
        for &[x, y] in h.points {
            let u = (x as f64 / 320.0 * 3.5 * 1.6 - 1.75 * 1.6) / zoom + pan_x;
            let v = (y as f64 / 200.0 * 3.5 - 1.75) / zoom + pan_y;
            let (mut a, mut b, cx, cy) = if mandelbrot {
                (0.0, 0.0, u, v)
            } else {
                (u, v, real, imag)
            };
            let mut steps = 0;
            while a * a + b * b < 4.0 && steps < limit {
                (a, b) = (a * a - b * b + cx, 2.0 * a * b + cy);
                steps += 1;
            }
            let color = if (steps == limit) != inside {
                [0; 3]
            } else {
                let norm = a * a + b * b;
                let value = if inside {
                    b.atan2(a) / TAU + norm.sqrt() * 0.5
                } else {
                    let smooth = (norm.ln() / 2.0 / LN_2).ln() / LN_2;
                    (steps as f64 + 1.0 - smooth) / limit as f64
                };
                let t = ((value + offset) * 20.0).floor() / 20.0 % 1.0;
                ramp.at(if invert { 1.0 - t } else { t }).map(byte)
            };
            c.put(x as f64, y as f64, color);
        }
        self.frame += 1.0;
    }
}
