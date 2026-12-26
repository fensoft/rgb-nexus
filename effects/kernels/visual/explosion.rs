#[derive(Default, Clone)]
struct Kernel {
    hue: f64,
}
const DENSE: bool = true;

fn turbulence(mut t: f64, layers: usize) -> f64 {
    let sample = |p: f64| {
        let v = p.sin() * 45673.1234;
        v - v.floor()
    };
    let smooth = |p: f64| sample(p) / 2. + sample(p - 1.) / 4. + sample(p + 1.) / 4.;
    let mut total = 0.;
    let mut weight = 0.5;
    for _ in 0..layers {
        let f = t - t.floor();
        let u = t - f;
        total += weight * (smooth(u) * (1. - f) + smooth(u + 1.) * f);
        t *= 2.;
        weight *= 0.5;
    }
    total - 0.05 * layers as f64
}
fn wheel(h: f64) -> [f64; 3] {
    let q = h % 360. / 60.;
    let x = 1. - (q % 2. - 1.).abs();
    match q as u8 {
        0 => [1., x, 0.],
        1 => [x, 1., 0.],
        2 => [0., 1., x],
        3 => [0., x, 1.],
        4 => [x, 0., 1.],
        _ => [1., 0., x],
    }
    .map(|v| (v * 255.).floor())
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::PI;
        self.hue = (self.hue + h.num("colorCycleSpeed") / 2.) % 360.;
        let t = h.time / 1000. * (h.num("speed") / 4.);
        let scale = h.num("scale").max(1.);
        let bg = hex(h.text("backgroundColor"));
        let solid = hex(h.text("color"));
        for &[x, y] in h.points {
            let u = (-1. + 2. * ((x as f64 / scale).floor() * scale / 320.)) * 1.6;
            let v = -1. + 2. * ((y as f64 / scale).floor() * scale / 200.);
            let angle = v.atan2(u);
            let radius = t % (7. - h.num("frequency")) * 1.25
                - turbulence(angle * 20., h.num("noiseLevel") as usize);
            let d = (((u * u + v * v).sqrt() - radius).abs() * 2.).min(1.);
            let brightness = 1. - d * (d * (3. - 2. * d));
            let rainbow = h.flag("rainbow");
            let cycle = h.flag("colorCycle");
            let hue = if rainbow {
                360. * ((angle % PI) / PI).abs()
            } else {
                0.
            } + if cycle { self.hue } else { 0. };
            let mut color =
                if rainbow || cycle { wheel(hue) } else { solid }.map(|v| v * brightness);
            let [r, g, b] = color.map(|v| v / 255.);
            if (r.max(g).max(b) + r.min(g).min(b)) / 2. * 100. < h.num("lightnessFilter") {
                color = bg;
            }
            let [r, g, b] = color;
            c.fill_rect(x.into(), y.into(), 1., 1., &rgb(r, g, b));
        }
    }
}
