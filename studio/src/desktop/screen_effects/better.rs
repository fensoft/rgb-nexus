//! Single-display port of the picture, SVG glow and contour passes. Studio
//! supplies the composited source directly instead of the companion's JPEG
//! transport. Work at capture resolution; only resample at actual LED sites.
use super::*;

pub(in crate::desktop) struct Picture {
    settings: Value,
    level: f32,
    energy: f32,
    last_beat: f64,
    last_draw: f64,
    picture: Vec<Color>,
    glow: Vec<Color>,
}

fn luminance([r, g, b]: Color) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
fn saturate(c: Color, amount: f32) -> Color {
    blend([luminance(c); 3], c, amount).map(|v| v.clamp(0., 255.))
}
fn scale(c: Color, amount: f32) -> Color {
    c.map(|v| (v * amount).clamp(0., 255.))
}

// CSS hue-rotate matrix followed by brightness, saturation and the mode preset.
fn tone(settings: &Value, pulse: f32) -> impl Fn(Color) -> Color + '_ {
    let (sin, cos) = number(settings, "boost").to_radians().sin_cos();
    let gain = 1. + (number(settings, "brightness") + pulse) / 100.;
    let saturation = 1. + number(settings, "saturation") / 100.;
    let mode = settings["picture_mode"].as_str().unwrap();
    let (contrast, boost, bright) = match mode {
        "Cinema" => (1.1, 1., 0.9),
        "Vivid" => (1.3, 1.4, 1.1),
        "Dominant" => (1.1, 1.2, 1.),
        "HD" => (1.05, 1.1, 1.02),
        _ => (1., 1., 1.),
    };
    move |c: Color| {
        let [r, g, b] = c;
        let y = 0.213 * r + 0.715 * g + 0.072 * b;
        let axis = [b - y, 0.143 * r + 0.140 * g - 0.283 * b, y - r];
        let rotated =
            std::array::from_fn(|i| (y + cos * (c[i] - y) + sin * axis[i]).clamp(0., 255.));
        let mut out = saturate(scale(rotated, gain), saturation);
        if mode == "Mono" {
            return [luminance(out); 3];
        }
        if mode == "Cinema" {
            let [r, g, b] = out;
            out = blend(
                out,
                [
                    0.393 * r + 0.769 * g + 0.189 * b,
                    0.349 * r + 0.686 * g + 0.168 * b,
                    0.272 * r + 0.534 * g + 0.131 * b,
                ],
                0.2,
            );
        }
        let contrasted = out.map(|x| ((x - 127.5) * contrast + 127.5).clamp(0., 255.));
        scale(saturate(contrasted, boost), bright)
    }
}

impl Picture {
    pub(super) fn new(settings: Value) -> Self {
        Self {
            settings,
            level: 0.,
            energy: 0.,
            last_beat: 0.,
            last_draw: f64::NEG_INFINITY,
            picture: Vec::new(),
            glow: Vec::new(),
        }
    }
    pub(super) fn beat_pulse(&self) -> bool {
        self.settings["beatPulse"] == true
    }
    fn pulse(&mut self, now: f64, audio: &Value) -> f32 {
        if !self.beat_pulse() {
            return 0.;
        }
        let mut raw = if let Some(beat) = audio["beat"].as_f64() {
            beat as f32
        } else {
            let level = 10f32.powf(audio["level"].as_f64().unwrap_or(-100.) as f32 / 20.);
            let rise = (level - self.level).max(0.) * 4.;
            self.level = (self.level + level) / 2.;
            rise
        };
        raw *= 1. + number(&self.settings, "beatSens") / 100.;
        let frames = (now - self.last_beat).clamp(0., 1000.) as f32 * 0.060;
        self.energy = raw.max(self.energy * 0.9f32.powf(frames));
        self.last_beat = now;
        (self.energy * number(&self.settings, "pulseStrength")).min(300.)
    }

    pub(super) fn render(
        &mut self,
        now: f64,
        audio: &Value,
        image: &[[u8; 4]],
        points: &[[u16; 2]],
    ) -> models::Preview {
        let pulse = self.pulse(now, audio);
        let s = &self.settings;
        let n = |key| number(s, key);
        let (left, top, w, h) = (n("screenX"), n("screenY"), n("screenW"), n("screenH"));
        let smooth = s["interpolation"] != "pixelated";
        let halo = s["ambilightToggle"] == true;
        let full = halo && s["ambilightFull"] == true;
        let visible = !(full && s["hideSourcesInFullscreen"] == true);
        let contours = halo && s["ambilightStyle"] == "Contours";
        let saturation = n("ambilightSaturation");
        let intensity = n("ambilightIntensity") / 100.;
        let cutoff = n("ambilightCutoff") * 2.55;
        let weight = |c| {
            if cutoff > 0. {
                ((luminance(c) - cutoff) / 51.).clamp(0., 1.)
            } else {
                1.
            }
        };
        let filter = tone(s, pulse);
        if now - self.last_draw + 0.001 >= 1000. / n("frameRate") as f64 {
            self.last_draw = now;
            self.picture.clear();
            self.picture.extend(
                image
                    .iter()
                    .map(|&[b, g, r, _]| filter([r as f32, g as f32, b as f32])),
            );
            if s["BlurToggle"] == true {
                box_pass(&mut self.picture, 1, false);
            }
            if contours {
                // Contours apply the picture filter after edge integration.
                // Hold the same source revision as the rate-limited picture.
                self.glow.clear();
                self.glow.extend(
                    image
                        .iter()
                        .map(|&[b, g, r, _]| [r as f32, g as f32, b as f32]),
                );
            } else if halo {
                // Both SVG branches operate on premultiplied light, with
                // transparency beyond the placed picture, not edge clamping.
                self.glow.clear();
                for i in 0..WIDTH * HEIGHT {
                    let (x, y) = ((i % WIDTH) as f32 * 2. + 1., (i / WIDTH) as f32 * 2. + 1.);
                    let c = if full {
                        self.picture[i]
                    } else if x >= left && x < left + w && y >= top && y < top + h {
                        sample(
                            (x - left) * WIDTH as f32 / w - 0.5,
                            (y - top) * HEIGHT as f32 / h - 0.5,
                            smooth,
                            |j| self.picture[j],
                        )
                    } else {
                        [0.; 3]
                    };
                    self.glow.push(scale(c, weight(c)));
                }
                let spread = n("ambilightSpread") / 2.;
                let blur = n("ambilightBlur") / 2.;
                let soft = s["ambilightStyle"] == "Soft";
                if !soft {
                    box_pass(&mut self.glow, spread.round() as usize, true);
                }
                for c in &mut self.glow {
                    *c = saturate(*c, saturation);
                }
                if soft {
                    let mut far = self.glow.clone();
                    gaussian(&mut self.glow, blur * 0.35 + spread * 0.15);
                    gaussian(&mut far, blur + spread * 0.5);
                    for (near, far) in self.glow.iter_mut().zip(far) {
                        *near = blend(*near, far, 0.35);
                    }
                } else {
                    gaussian(&mut self.glow, blur);
                }
            }
        }
        let size = w.min(h);
        let lateral = size * n("ambilightEdgeMix") / 100.;
        let depth = (size * n("ambilightEdgeDepth") / 100.).max(0.5);
        let reach = if full {
            320f32.hypot(200.)
        } else {
            n("ambilightEdgeReach")
        };
        let fade = n("ambilightEdgeFade") / 25.;
        let local = |x: f32, y: f32| {
            (
                (x + 0.5) * WIDTH as f32 / w - 0.5,
                (y + 0.5) * HEIGHT as f32 / h - 0.5,
            )
        };
        points
            .iter()
            .map(|&[px, py]| {
                let (x, y) = (px as f32 - left, py as f32 - top);
                let inside = x >= 0. && y >= 0. && x < w && y < h;
                if inside && visible {
                    let (u, v) = local(x, y);
                    return bytes(sample(u, v, smooth, |i| self.picture[i]));
                }
                if !halo {
                    return [0; 3];
                }
                if !contours {
                    return bytes(scale(
                        sample(px as f32 / 2. - 0.25, py as f32 / 2. - 0.25, true, |i| {
                            self.glow[i]
                        }),
                        intensity,
                    ));
                }
                // For a single opaque display the nearest-boundary transform
                // simplifies to projection onto its rectangle.
                let (qx, qy) = (x.clamp(0., w - 1.), y.clamp(0., h - 1.));
                let distance = (qx - x).hypot(qy - y);
                if inside || distance >= reach {
                    return [0; 3];
                }
                let (dx, dy) = ((qx - x) / distance, (qy - y) / distance);
                let mut sum = [0.; 3];
                let mut alpha = 0.;
                let mut count = 0.;
                for side in [-1., 0., 1.] {
                    if side != 0. && lateral == 0. {
                        continue;
                    }
                    for band in 0..4 {
                        let a = qx - dy * side * lateral + dx * band as f32 * depth / 3.;
                        let b = qy + dx * side * lateral + dy * band as f32 * depth / 3.;
                        if a < 0. || b < 0. || a >= w || b >= h {
                            break;
                        }
                        let (u, v) = local(a, b);
                        let c = sample(u, v, true, |i| self.glow[i]);
                        let k = weight(c);
                        for i in 0..3 {
                            sum[i] += c[i] * k;
                        }
                        alpha += k;
                        count += 1.;
                    }
                }
                if alpha == 0. {
                    return [0; 3];
                }
                let c = scale(saturate(sum.map(|v| v / alpha), saturation), intensity);
                bytes(scale(
                    filter(c),
                    alpha / count * (1. - distance / reach).powf(fade),
                ))
            })
            .collect()
    }
}

// Three box passes approximate a Gaussian at constant cost per pixel. A
// monotonic queue implements the rectangular dilation for Classic mode.
fn gaussian(image: &mut [Color], sigma: f32) {
    let r = ((1. + 4. * sigma * sigma).sqrt() - 1.) / 2.;
    for i in 0..3 {
        box_pass(image, (r + i as f32 / 3.).floor() as usize, false);
    }
}

fn box_pass(image: &mut [Color], radius: usize, maximum: bool) {
    if radius == 0 {
        return;
    }
    let mut line = [[0.; 3]; WIDTH];
    let mut queue = std::collections::VecDeque::with_capacity(WIDTH);
    for (length, lines, stride, step) in [(WIDTH, HEIGHT, 1, WIDTH), (HEIGHT, WIDTH, WIDTH, 1)] {
        for row in 0..lines {
            let base = row * step;
            for i in 0..length {
                line[i] = image[base + i * stride];
            }
            for channel in 0..3 {
                queue.clear();
                let mut sum = 0.;
                for i in 0..length + radius {
                    if i > 2 * radius {
                        let leave = i - 2 * radius - 1;
                        if maximum {
                            if queue.front() == Some(&leave) {
                                queue.pop_front();
                            }
                        } else {
                            sum -= line[leave][channel];
                        }
                    }
                    if i < length {
                        if maximum {
                            while queue
                                .back()
                                .is_some_and(|&j: &usize| line[j][channel] <= line[i][channel])
                            {
                                queue.pop_back();
                            }
                            queue.push_back(i);
                        } else {
                            sum += line[i][channel];
                        }
                    }
                    if i >= radius {
                        image[base + (i - radius) * stride][channel] = if maximum {
                            line[queue[0]][channel]
                        } else {
                            sum / (2 * radius + 1) as f32
                        };
                    }
                }
            }
        }
    }
}
