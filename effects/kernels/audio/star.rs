const DENSE: bool = true;

#[derive(Default, Clone)]
struct Kernel {
    last: f64,
    time: f64,
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};

        self.time += h.num("speed") * ((h.time - self.last) / 1000.0);
        self.last = h.time;
        let bins = h.audio().freq.map(|v| (v as i32 as i8 as f64).abs());
        let average = bins.iter().sum::<f64>() / 128.0 / bins.len() as f64;
        let brightness = bins.map(|bin| (bin / 128.0).powf(1.0 / (average + 1.0)).min(1.0));
        let beat = h.flag("edge_beat");
        let edge = hsv_channels(
            h.num("edge_beat_hue") / 360.0,
            h.num("edge_beat_saturation") / 255.0,
            (h.num("edge_beat_sensitivity") / 100.0 * ((bins[0] + bins[1]) / 256.0)).min(1.0),
        );
        for &[x, y] in h.points {
            let angle = (y as f64 - 99.5).atan2(x as f64 - 159.5) + PI;
            let index = (angle / TAU * 199.0) as usize;
            let hue = (angle / PI * 180.0 + self.time) % 360.0;
            let mut color = hsv_channels(hue / 360.0, 1.0, brightness[index]);
            if beat && (x == 0 || x == 319 || y == 0 || y == 199) {
                for (channel, overlay) in color.iter_mut().zip(edge) {
                    *channel = (1.0 - (1.0 - *channel / 255.0) * (1.0 - overlay / 255.0)) * 255.0;
                }
            }
            c.put(x as f64, y as f64, color.map(|v| v.round() as u8));
        }
    }
}
