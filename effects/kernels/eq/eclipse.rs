use std::f64::consts::{PI, TAU};
use tiny_skia::ColorU8;
const DENSE: bool = true;

#[derive(Default, Clone)]
struct Kernel {
    stars: Vec<Star>,
    comets: Vec<Comet>,
    previous: f64,
    frame: f64,
    rotation: f64,
    speed: f64,
    direction: f64,
    star_angle: f64,
    last_spawn: f64,
}
#[derive(Clone)]
struct Star {
    x: f64,
    y: f64,
    size: f64,
    alpha: f64,
    phase: f64,
}
#[derive(Clone)]
struct Comet {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    length: f64,
    front: bool,
    size: f64,
}

impl Comet {
    fn spawn(h: &Host) -> Self {
        let r = || h.random();
        let (x, y, angle) = match (r() * 4.) as usize {
            0 => (-32., r() * 200., 0.),
            1 => (320. * 1.1, r() * 200., PI),
            2 => (r() * 320., -20., PI * 0.5),
            _ => (r() * 320., 200. * 1.1, PI * 1.5),
        };
        let angle = angle + (r() - 0.5) * 0.5;
        let multiplier = r() * 0.5 + 0.5;
        let speed = h.num("cometSpeed") / 100. * (r() * 150. + 50.) * 0.8 * multiplier;
        Self {
            x,
            y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed,
            length: r() * 0.5 + 0.5,
            front: r() > 0.5,
            size: r() * 2. + 1.,
        }
    }
    fn draw(&mut self, c: &mut Canvas, cx: f64, cy: f64, dt: f64) {
        let dx = cx - self.x;
        let dy = cy - self.y;
        let d2 = dx * dx + dy * dy;
        let inv = 1. / d2.sqrt();
        let acc = 400000. / (d2 + 10000.);
        self.vx += dx * inv * acc * dt;
        self.vy += dy * inv * acc * dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        let (x, y, vx, vy) = (self.x, self.y, self.vx, self.vy);
        let speed = (vx * vx + vy * vy).sqrt();
        let trail = speed * 0.008 * self.length;
        c.op = "lighter".into();
        if speed > 20. && trail > 0.001 {
            let grad = linear(
                x,
                y,
                x - vx * trail * 1.5,
                y - vy * trail * 1.5,
                &[
                    (0., "rgba(255,255,255,0.8)"),
                    (0.5, "rgba(255,255,255,0.2)"),
                    (1., "rgba(255,255,255,0)"),
                ],
            );
            let segment = |p: f64, v: f64, u: f64| {
                let a = p - v * (0.0001 * speed);
                a + (p - v * (trail * 2.) - a) * u
            };
            for j in 1..=5 {
                let u = j as f64 / 5.;
                let prev = (j - 1) as f64 / 5.;
                c.width = (self.size * 3.5 * 0.5 * (1. - u)).max(0.1);
                c.begin();
                c.move_to(segment(x, vx, prev), segment(y, vy, prev));
                c.line_to(segment(x, vx, u), segment(y, vy, u));
                c.stroke(&grad);
            }
        }
        c.begin();
        c.arc(x, y, self.size * 0.75, 0., TAU);
        c.fill("white");
    }
}
impl Kernel {
    fn stars(&mut self, h: &Host) {
        if h.num("starSizeMagnitude") > 0. {
            self.stars = (0..300)
                .map(|_| Star {
                    x: -80. + h.random() * 480.,
                    y: -50. + h.random() * 300.,
                    size: h.random(),
                    alpha: h.random() * 0.5 + 0.5,
                    phase: h.random() * 2. * PI,
                })
                .collect();
        }
    }
    fn comets(&mut self, c: &mut Canvas, x: f64, y: f64, dt: f64, front: bool) {
        for i in (0..self.comets.len()).rev() {
            let p = &mut self.comets[i];
            if p.front != front {
                continue;
            }
            p.draw(c, x, y, dt);
            if p.x < -80. || p.x > 400. || p.y < -50. || p.y > 250. {
                self.comets.remove(i);
            }
        }
        c.op = "source-over".into();
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.direction = 1.;
        self.stars(h);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.previous) / 1000.;
        self.previous = h.time;
        let t = self.frame;
        let magnitude = h.num("sunMotionMagnitude") / 100.;
        let cx = 160. + (t * 0.005).sin() * 15. * magnitude;
        let cy = 100. + (t * 0.007).sin() * 20. * magnitude;
        let mut freq = h.audio().freq.map(|f| f.trunc().rem_euclid(256.).max(20.));
        let max = freq[..100].iter().copied().fold(0., f64::max);
        if max >= 25. && h.flag("enableNormalization") {
            for f in &mut freq[..100] {
                *f = (*f / max * 255.).trunc();
            }
        }
        if max / 255. > 0.95 && h.random() < 0.5 {
            self.direction *= -1.;
        }
        self.speed += (2. * self.direction - self.speed) * dt;
        self.speed *= 0.98;
        self.rotation += self.speed * dt;
        self.star_angle += h.num("starRotationSpeed") / 100. * dt;
        let rate = h.num("cometRate");
        if rate > 0. && h.num("cometSpeed") > 0. && h.time > self.last_spawn + 1000. / rate {
            if self.comets.len() < 5 {
                self.comets.push(Comet::spawn(h));
            }
            self.last_spawn = h.time;
        }
        c.alpha = 1. - h.num("trailAmount") / 100.;
        c.fill_rect(0., 0., 320., 200., "black");
        c.alpha = 1.;
        let void = h.num("voidSize");
        let scale = h.num("starSizeMagnitude") / 100. * 1.5;
        c.op = "lighter".into();
        let (sin, cos) = self.star_angle.sin_cos();
        for star in &self.stars {
            let dx = star.x - cx;
            let dy = star.y - cy;
            if dx * dx + dy * dy > void * void {
                let twinkle = ((star.phase + t * 0.05).sin() + 1.) / 2.;
                c.alpha = star.alpha * (0.6 + twinkle * 0.4);
                c.begin();
                c.arc(
                    cx + dx * cos - dy * sin,
                    cy + dx * sin + dy * cos,
                    star.size * scale * 0.5 + 0.1,
                    0.,
                    TAU,
                );
                c.fill("white");
            }
        }
        c.alpha = 1.;
        c.op = "source-over".into();
        self.comets(c, cx, cy, dt, false);
        // The first allocation of image data also resets the star field.
        if self.frame == 0. {
            self.stars(h);
        }
        let smooth = h.num("spectrumSmoothing") as usize;
        let contrast = 1. - h.num("beamContrast") / 101.;
        let level = h.num("soundLevelMultiplier") / 100.;
        let amps: [f64; 100] = std::array::from_fn(|i| {
            let sum = (0..=2 * smooth)
                .map(|j| freq[(100 + i + j - smooth) % 100])
                .sum::<f64>();
            let amp = (sum / (2 * smooth + 1) as f64 / 255.) as f32;
            (amp as f64 * level).min(0.8).powf(contrast)
        });
        let cycles = h.num("symmetryCycles");
        let period = if cycles == 0. { TAU } else { PI / cycles };
        let distortion = 0.8 * h.num("coronaDistortionMagnitude") / 100.;
        let inner = h.num("innerBeamLength");
        let inner_power = 1. + (101. - inner) / 25.;
        let outer = 1. + (101. - h.num("outerBeamLength")) / 25.;
        let thickness = h.num("ringThickness");
        let corona = h.num("ringCorona");
        let master = h.num("masterBrightness") / 100.;
        let hue = h.text("coloringMode") == "Amplitude Hue";
        let ramp = Ramp::new(h, "color1", "color2");
        {
            // The host round-trips unpremultiplied RGBA, retaining the trail's alpha.
            let mut surface = c.surface.borrow_mut();
            let pixels = surface[0].pixels_mut();
            for &[x, y] in h.points {
                if x >= 320 || y >= 200 {
                    continue;
                }
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                let mut angle = dy.atan2(dx) - self.rotation;
                if distortion > 0. {
                    let f = d * 0.003;
                    let phase = t * 0.04;
                    angle += ((f + phase).sin()
                        + (f * 0.5 + phase * 2.).sin() * 0.5
                        + (f * 2. + phase * 0.5).sin() * 0.2)
                        * distortion;
                }
                let q = (angle % period + period) % period / period;
                let amp = amps[(q * 99.) as usize];
                let mut color = if hue {
                    hsv_channels(amp % 1., 1., 1.)
                } else {
                    ramp.at(q)
                };
                let brightness = if d >= void && d <= void + thickness {
                    let factor = (1. - (d - void) / thickness).powi(2);
                    let white = (factor * amp * (corona / 100.) * 1.5).min(1.);
                    color = color.map(|v| v + (255. - v) * white);
                    amp * (1. + factor * (corona / 25.))
                } else if d > void + thickness {
                    amp * ((void + thickness) / d).powf(outer - amp * (outer - 1.))
                } else if inner > 0. {
                    amp * (d / void).powf(inner_power)
                } else {
                    0.
                };
                if brightness > 0.001 {
                    let pixel = &mut pixels[y as usize * 320 + x as usize];
                    let p = pixel.demultiply();
                    let add = |v: u8, i: usize| byte(v as f64 + color[i] * brightness * master);
                    *pixel = ColorU8::from_rgba(
                        add(p.red(), 0),
                        add(p.green(), 1),
                        add(p.blue(), 2),
                        p.alpha(),
                    )
                    .premultiply();
                }
            }
        }
        self.comets(c, cx, cy, dt, true);
        self.frame += 1.;
    }
}
