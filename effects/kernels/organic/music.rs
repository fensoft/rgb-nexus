use std::f64::consts::{PI, TAU};
type Palette<'a> = [&'a str; 3];
struct Track {
    name: &'static str,
    colors: Palette<'static>,
    rate: f64,
    release: f64,
    threshold: f64,
}
#[derive(Default)]
struct Kernel {
    time: f64,
    last: Option<f64>,
    spectrum: [f64; 24],
    average: f64,
    lock: f64,
    kick: f64,
    disarmed: bool,
    phase: usize,
    taps: Vec<(f64, f64, f64)>,
    bloom: Canvas,
    matrix: Canvas,
}
struct Bands {
    low: f64,
    mid: f64,
    high: f64,
    hit: f64,
}
impl Kernel {
    fn analyse(&mut self, h: &Host, dt: f64, track: &Track) -> Bands {
        let bins = &h.audio().freq;
        let n = if h.flag("audioOn") { bins.len() } else { 0 };
        let gain = h.num("audioSens") / 50. / 220.;
        let release = track.release * h.num("audioDecay") / 50.;
        let (mut low, mut mid, mut high, mut raw) = (0., 0., 0., 0.);
        for (i, s) in self.spectrum.iter_mut().enumerate() {
            let samples = &bins[n * i / 24..n * (i + 1) / 24];
            let energy = samples
                .iter()
                .map(|v| v.abs().min(255.).powi(2))
                .sum::<f64>();
            let target = ((energy / samples.len().max(1) as f64).sqrt() * gain).clamp(0., 1.);
            let tau = if target > *s { 0.025 } else { release };
            *s = f64::from((*s + (target - *s) * (1. - (-dt / tau).exp())) as f32);
            match i {
                0..=2 => {
                    raw += target / 3.;
                    low += *s / 3.;
                }
                3..=10 => mid += *s / 8.,
                _ => high += *s / 13.,
            }
        }
        self.average += (raw - self.average) * (1. - (-dt / 0.22).exp());
        self.lock -= dt;
        self.kick *= (-dt / (0.07 + release * 0.24)).exp();
        if raw < self.average * 0.88 || raw < 0.04 {
            self.disarmed = false;
        }
        if !self.disarmed && raw - self.average > track.threshold && self.lock <= 0. {
            self.kick = ((raw - self.average) * 2.).min(1.);
            if h.flag("beatStrength") {
                self.phase = (self.phase + 1) % 24;
            }
            self.disarmed = true;
            self.lock = 0.12;
        }
        self.time += dt * 10.8 * h.num("engineSpeed") / 50. * (1. + 0.18 * low) * track.rate;
        Bands {
            low,
            mid,
            high,
            hit: self.kick * h.num("beatStrength") / 100.,
        }
    }
}
fn paint(c: &mut Canvas, color: &str, alpha: f64, width: f64) {
    c.alpha = alpha.clamp(0., 1.);
    if width > 0. {
        c.width = width.max(2.5);
        c.stroke(color);
    } else {
        c.fill(color);
    }
}
fn path(c: &mut Canvas, color: &str, alpha: f64, width: f64, points: &[(f64, f64)]) {
    c.begin();
    c.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        c.line_to(x, y);
    }
    paint(c, color, alpha, width);
}
fn oval(
    c: &mut Canvas,
    x: f64,
    y: f64,
    rx: f64,
    ry: f64,
    angle: f64,
    color: &str,
    alpha: f64,
    width: f64,
) {
    c.begin();
    c.ellipse(x, y, rx.max(2.5), ry.max(2.5), angle, 0., TAU);
    paint(c, color, alpha, width);
}
fn rect(c: &mut Canvas, x: f64, y: f64, w: f64, h: f64, color: &str, alpha: f64) {
    c.alpha = alpha.clamp(0., 1.);
    c.fill_rect(x, y, w, h, color);
}
fn glow(c: &mut Canvas, x: f64, y: f64, r: f64, color: &str, alpha: f64) {
    let g = radial(
        x,
        y,
        0.,
        x,
        y,
        r,
        &[(0., color), (1., &format!("{color}00"))],
    );
    rect(c, x - r, y - r, 2. * r, 2. * r, &g, alpha);
}
fn dot(c: &mut Canvas, x: f64, y: f64, r: f64, color: &str, alpha: f64) {
    glow(c, x, y, r + 16., color, alpha * 0.65);
    oval(c, x, y, r, r, 0., color, alpha, 0.);
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        if h.flag("tapEnable") {
            if self.taps.len() >= 12 {
                self.taps.remove(0);
            }
            self.taps.push((x, y, 0.));
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = self
            .last
            .replace(h.time)
            .map_or(1. / 60., |t| ((h.time - t) / 1000.).clamp(0., 0.05));
        let index = TRACKS
            .iter()
            .position(|track| track.name == h.text("scene"))
            .unwrap_or(0);
        let track = &TRACKS[index];
        let bands = self.analyse(h, dt, track);
        let keyboard = h.text("outputProfile") != "PC Original";
        let blend = if keyboard { "source-over" } else { "lighter" };
        let colors = match h.text("palette") {
            "Custom" => [h.text("color0"), h.text("color1"), h.text("color2")],
            "Reverse" => {
                let [a, b, d] = track.colors;
                [d, b, a]
            }
            name => palette(name).unwrap_or(track.colors),
        };
        let [a, _, d] = colors;
        c.op = "source-over".into();
        rect(c, 0., 0., 320., 200., "#000000", 1.);
        c.op = blend.into();
        self.scene(c, index, colors, &bands);
        let Bands {
            low,
            mid,
            high,
            hit,
        } = bands;
        if hit > 0.005 && index != 23 {
            glow(c, 160., 100., 85. + 95. * hit, a, hit * 0.42);
        }
        for (x, y, age) in self.taps.iter_mut().rev() {
            *age += dt;
            if *age >= 1. {
                continue;
            }
            let r = 6. + *age * 115.;
            oval(c, *x, *y, r, r, 0., d, 1. - *age, 7.);
            glow(c, *x, *y, 60., a, 1. - *age);
        }
        self.taps.retain(|t| t.2 < 1.);
        let fit = h.text("keyboardFit");
        c.alpha = 1.;
        if h.flag("glow") {
            self.bloom.draw_image(c, 0., 0., 24., 15.);
            c.op = "lighter".into();
            c.alpha = h.num("glow") / 100. * if keyboard { 0.22 } else { 1. };
            c.draw_image(&self.bloom, 0., 0., 320., 200.);
        }
        c.op = "source-over".into();
        if fit.contains("Center") {
            let g = linear(
                0.,
                0.,
                0.,
                200.,
                &[(0., "#000000ee"), (0.5, "#00000000"), (1., "#000000ee")],
            );
            rect(c, 0., 0., 320., 200., &g, 1.);
        }
        let touch = self.taps.last().map_or(0., |v| 1. - v.2);
        let activity = (1.7 * low.max(mid).max(high).max(hit).max(touch)).clamp(0., 1.);
        let idle = h.num("idleLight") / 100.;
        let gain = h.num("masterBrightness") / 100. * (idle + (1. - idle) * activity);
        if !keyboard {
            rect(c, 0., 0., 320., 200., "#000000", 1. - gain);
        }
        if fit.contains("Intense") {
            c.alpha = 0.42;
            c.draw_image(&c.clone(), 0., 0., 320., 200.);
        }
        if h.num("pixelRes") < 100. {
            self.matrix.draw_image(c, 0., 0., 22., 6.);
            c.save();
            c.alpha = (100. - h.num("pixelRes")) / 90.;
            c.draw_image(&self.matrix, 0., 0., 320., 200.);
            c.restore();
        }
        if keyboard {
            let ceiling = (h.num("keyLevel") / 100.).clamp(0., 1.)
                * if h.text("outputProfile") == "Keyboard Night" {
                    0.48
                } else {
                    1.
                };
            rect(c, 0., 0., 320., 200., "#000000", 1. - gain * ceiling);
        }
    }
}
