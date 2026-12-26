#[derive(Default)]
struct Kernel {
    angle: f64,
    started: bool,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let count = h.num("spiralCount").max(1.);
        let colors = ["color1", "color2", "color3", "color4", "color5"].map(|k| hex(h.text(k)));
        let distinct = (h.num("numColors").min(count) as usize).clamp(1, 5);
        let width = (count / distinct as f64).round().max(1.);
        c.width = -0.0412 * count + 7.12;
        let step = PI * 0.00625 * h.num("speed");
        let sign = if h.flag("mirror") { 1. } else { -1. };
        // Both the global ready callback and a second scheduled callback
        // register a RAF chain. The second starts one frame later.
        for _ in 0..if self.started { 2 } else { 1 } {
            self.angle += if h.flag("reverse") { -step } else { step };
            for i in 0..count.ceil() as usize {
                let mut angle = self.angle + sign * (TAU / count) * i as f64;
                c.begin();
                c.move_to(160., 100.);
                for j in 0..100 {
                    let radius = j as f64 * 2.;
                    c.line_to(160. + radius * angle.cos(), 100. + radius * angle.sin());
                    angle += sign * (TAU / 100. * (4. - h.num("zoom")));
                }
                let index = (i as f64 / width).floor() as usize % distinct;
                let (a, b) = (colors[index], colors[(index + 1) % distinct]);
                let f = (i as f64 % width) / width;
                let [r, g, b] = [0, 1, 2].map(|k| (a[k] + (b[k] - a[k]) * f).round());
                c.stroke(&rgb(r, g, b));
            }
        }
        self.started = true;
    }
}
