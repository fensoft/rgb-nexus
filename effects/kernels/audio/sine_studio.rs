use std::f64::consts::{PI, TAU};

#[derive(Default)]
struct Kernel {
    last: f64,
    kick: f64,
    phase: f64,
    bass: f64,
    mid: f64,
    background_hue: f64,
    wave_hue: f64,
    ripples: [Option<Ripple>; 16],
    matrix: Option<Canvas>,
}

struct Ripple {
    x: f64,
    y: f64,
    radius: f64,
    age: f64,
}

fn tone(color: &str) -> (f64, f64, f64) {
    let [r, g, b] = hex(color).map(|v| v / 255.0);
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let delta = hi - lo;
    let light = (hi + lo) / 2.0;
    if delta == 0.0 {
        return (0.0, 0.0, light * 100.0);
    }
    let sat = delta / (1.0 - (2.0 * light - 1.0).abs());
    let hue = if hi == r {
        ((g - b) / delta) % 6.0
    } else if hi == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    ((hue * 60.0).rem_euclid(360.0), sat * 100.0, light * 100.0)
}

impl Ripple {
    fn draw(&mut self, c: &mut Canvas, h: &Host, dt: f64) -> bool {
        self.age += dt * 60.0;
        self.radius += h.num("tapSpeed") / 16.0 * dt * 60.0;
        let duration = (h.num("tapDuration") * 0.9).round().max(15.0);
        let alpha = 1.0 - self.age / duration;
        if alpha <= 0.01 {
            return false;
        }
        let (x, y, r) = (self.x, self.y, self.radius);
        let color = h.text("tapColor");
        c.save();
        c.alpha = alpha * 0.85;
        c.width = 2.5;
        match h.text("tapStyle") {
            "Concussive Shockwave" => {
                c.width = (3.5 * alpha).max(2.5);
                c.begin();
                c.arc(x, y, r, 0.0, TAU);
                c.stroke(color);
            }
            "Laser Crossbeams" => {
                c.begin();
                c.move_to(x - r * 2.0, y);
                c.line_to(x + r * 2.0, y);
                c.move_to(x, y - r * 2.0);
                c.line_to(x, y + r * 2.0);
                c.stroke(color);
            }
            "Bio-Electric Sparks" => {
                for i in 0..6 {
                    let angle = i as f64 / 6.0 * TAU;
                    c.begin();
                    c.arc(
                        x + angle.cos() * r,
                        y + angle.sin() * r,
                        2.5 * alpha,
                        0.0,
                        TAU,
                    );
                    c.fill(color);
                }
            }
            "Spider Web Blast" => {
                for i in 0..8 {
                    let angle = i as f64 / 8.0 * TAU;
                    c.begin();
                    c.move_to(x, y);
                    c.line_to(x + angle.cos() * r, y + angle.sin() * r);
                    c.stroke(color);
                }
            }
            _ => {
                for radius in [r, r - 10.0] {
                    if radius > 0.0 {
                        c.begin();
                        c.arc(x, y, radius, 0.0, TAU);
                        c.stroke(color);
                    }
                }
            }
        }
        c.restore();
        true
    }
}

impl Kernel {
    fn analyze(&mut self, c: &mut Canvas, h: &Host) {
        let gain = h.num("audioSens") / 45.0 * (h.num("volumeBoost") / 5.0);
        let sum = |lo: usize, hi: usize| {
            h.audio().freq[lo..hi]
                .iter()
                .map(|&v| v as i32 as u8 as f64)
                .sum::<f64>()
        };
        let low = sum(0, 10);
        let middle = sum(10, 45);
        let mut bass = low / 10.0 / 255.0 * gain;
        let mut mid = middle / 35.0 / 255.0 * gain;
        let mut signal = low + middle > 4.0 || h.audio().level > 1.0;
        let level = h.audio().level / 100.0 * gain;
        if h.audio().level > 0.0 && level > bass * 0.4 {
            bass = bass.max(level * 1.2);
            mid = mid.max(level * 0.9);
            signal = true;
        }
        if signal && h.flag("audioReact") {
            self.bass += (bass - self.bass) * 0.38;
            self.mid += (mid - self.mid) * 0.30;
            if h.flag("bassRipple")
                && (bass > 0.42 || bass - self.bass > 0.14)
                && h.now - self.kick > 220.0
            {
                self.kick = h.now;
                self.tap(
                    c,
                    h,
                    160.0 + (h.random() - 0.5) * 80.0,
                    100.0 + (h.random() - 0.5) * 40.0,
                );
            }
        } else {
            self.bass -= self.bass * 0.15;
            self.mid -= self.mid * 0.15;
        }
    }

    fn wave(&self, c: &mut Canvas, h: &Host) {
        let amplitude = h.num("amplitude") + (self.bass * 40.0 + self.mid * 25.0);
        let period = 101.0 - h.num("frequency");
        let rainbow = h.flag("rainbow");
        let step = 51.0 - h.num("rainbowGranularity");
        let spectrum = |x: f64| hsl((x / 320.0 * 360.0 + self.wave_hue) % 360.0, 100.0, 50.0);
        c.width = (h.num("waveThickness") + self.bass * 14.0).max(2.5);
        c.begin();
        for x in (0..=320).step_by(2) {
            let x = x as f64;
            let y = amplitude * ((x + self.phase) / period).sin() + 100.0;
            if x == 0.0 {
                c.move_to(x, y);
            } else {
                c.line_to(x, y);
            }
            if rainbow && x % step == 0.0 {
                c.stroke(&spectrum(x - step));
                c.begin();
                c.move_to(x, y);
            }
        }
        if rainbow {
            c.stroke(&spectrum(320.0 - 320.0 % step));
        } else {
            let (hue, sat, light) = tone(h.text("waveColor"));
            let sat = (sat * (h.num("colorSaturation") / 100.0)).clamp(0.0, 100.0);
            c.stroke(&hsl((hue + self.wave_hue) % 360.0, sat, light));
        }
    }
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.last = h.now;
        let (hue, sat, light) = tone(h.text("backgroundColor"));
        c.fill_rect(0.0, 0.0, 320.0, 200.0, &hsl(hue, sat, light));
    }

    fn tap(&mut self, _c: &mut Canvas, h: &Host, x: f64, y: f64) {
        if h.flag("tapEnable") {
            let index = self.ripples.iter().position(Option::is_none).unwrap_or(0);
            self.ripples[index] = Some(Ripple {
                x,
                y,
                radius: 2.0,
                age: 0.0,
            });
        }
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        const FADE: [f64; 10] = [0.025, 0.033, 0.05, 0.075, 0.1, 0.16, 0.25, 0.38, 0.55, 1.0];
        let dt = ((h.now - self.last) * 0.001).min(0.1);
        self.last = h.now;
        self.analyze(c, h);
        let (hue, sat, light) = tone(h.text("backgroundColor"));
        c.alpha = FADE[h.num("fadeRate").clamp(1.0, 10.0) as usize - 1];
        c.fill_rect(
            0.0,
            0.0,
            320.0,
            200.0,
            &hsl((hue + self.background_hue) % 360.0, sat, light),
        );
        c.alpha = 1.0;
        c.save();
        c.translate(160.0 + h.num("screenPosX"), 100.0 + h.num("screenPosY"));
        let angle = h.num("screenRotation") * PI / 180.0;
        if angle != 0.0 {
            c.rotate(angle);
        }
        let scale = |key, flip| {
            h.num("screenZoom") / 100.0
                * (h.num(key) / 100.0)
                * if h.flag(flip) { -1.0 } else { 1.0 }
        };
        c.scale(
            scale("screenStretchX", "screenMirrorH"),
            scale("screenStretchY", "screenMirrorV"),
        );
        c.translate(-160.0, -100.0);
        self.wave(c, h);
        for slot in &mut self.ripples {
            if let Some(ripple) = slot {
                if !ripple.draw(c, h, dt) {
                    *slot = None;
                }
            }
        }
        c.restore();
        if h.flag("scanlines") {
            for y in (0..200).step_by(3) {
                c.fill_rect(0.0, y as f64, 320.0, 1.2, "rgba(0,0,0,0.22)");
            }
        }
        let speed = h.num("speed") * (1.0 + self.bass.min(1.0) * 0.18);
        let direction = if h.flag("reverse") { -1.0 } else { 1.0 };
        self.phase += direction * (speed * 0.75) * dt % 320.0;
        self.background_hue =
            (self.background_hue + h.num("colorCycleSpeedBackground") / 20.0 * dt * 60.0) % 360.0;
        self.wave_hue = (self.wave_hue + h.num("colorCycleSpeedWave") / 20.0 * dt * 60.0) % 360.0;
        let resolution = h.num("pixelRes");
        if resolution < 100.0 {
            let matrix = self.matrix.get_or_insert_with(|| Canvas::new(22, 6));
            matrix.draw_image(c, 0.0, 0.0, 22.0, 6.0);
            c.save();
            c.alpha = ((100.0 - resolution) / 90.0).min(1.0);
            c.draw_image(matrix, 0.0, 0.0, 320.0, 200.0);
            c.restore();
        }
        let brightness = h.num("masterBrightness") / 100.0;
        if brightness < 0.98 {
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &format!("rgba(0,0,0,{:.3})", 1.0 - brightness),
            );
        }
    }
}
