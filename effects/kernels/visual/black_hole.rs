#[derive(Default)]
struct Kernel {
    hue: f64,
    trail: Vec<Particle>,
}
struct Particle {
    x: f64,
    y: f64,
    alpha: f64,
    color: String,
    inner: bool,
}
fn beat(now: f64, bpm: f64, lo: f64, hi: f64, phase: f64) -> f64 {
    let bpm = if bpm < 256. {
        ((bpm as i32) << 8) as f64
    } else {
        bpm
    };
    let beat = (((now * bpm * 280.) as i64 as i32) >> 24) as f64;
    let wave = ((beat + phase) / 128. * std::f64::consts::PI).sin() * 128. + 128.;
    lo + wave * (hi - lo) / 256.
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let size = h.num("pixelSize");
        c.fill_rect(0., 0., 320., 200., h.text("backgroundColor"));
        self.trail.retain_mut(|p| {
            if p.alpha <= 0. {
                return false;
            }
            p.alpha = (p.alpha - 0.02 * h.num("fadeRate")).max(0.);
            true
        });
        let t = h.now / 2f64.powf(10. - h.num("speed"));
        for inner in [false, true] {
            let (density, fx, fy, custom) = if inner {
                (
                    "innerDensity",
                    "innerXFrequency",
                    "innerYFrequency",
                    "innerColor",
                )
            } else {
                (
                    "outerDensity",
                    "outerXFrequency",
                    "outerYFrequency",
                    "outerColor",
                )
            };
            let (u, v) = if inner { (8., 5.) } else { (0., 0.) };
            for i in 0..h.num(density).ceil() as usize {
                let theta = if i % 2 == 1 { 128. } else { 0. };
                let x = beat(h.now, h.num(fx), u, 31. - u, theta + t * i as f64) * size;
                let y = beat(h.now, h.num(fy), v, 19. - v, theta + 64. + t * i as f64) * size;
                let color = match h.text("colorMode") {
                    "Vertical Rainbow" => hsl(x / 320. * 360. + self.hue, 100., 50.),
                    "Horizontal Rainbow" => hsl(y / 200. * 360. + self.hue, 100., 50.),
                    _ => h.text(custom).into(),
                };
                self.trail.push(Particle {
                    x,
                    y,
                    alpha: 1.,
                    color,
                    inner,
                });
            }
        }
        let mut paint = |p: &Particle| {
            c.save();
            c.translate(p.x, p.y);
            c.alpha = p.alpha;
            c.fill_rect(0., 0., size, size, &p.color);
            c.restore();
        };
        let order = h.text("drawOrder");
        if order == "By Age (Mixed)" {
            self.trail.iter().for_each(paint);
        } else {
            let top = order == "Inner Ring On Top";
            for inner in [!top, top] {
                self.trail
                    .iter()
                    .filter(|p| p.inner == inner)
                    .for_each(&mut paint);
            }
        }
        if h.flag("drawCenter") {
            c.fill_rect(
                (320. - size) / 2.,
                (200. - size) / 2.,
                size,
                size,
                h.text("centerColor"),
            );
        }
        self.hue = (self.hue + h.num("rainbowCycleSpeed") / 20.) % 360.;
    }
}
