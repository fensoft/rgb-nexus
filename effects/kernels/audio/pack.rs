use std::f64::consts::TAU;

#[derive(Default)]
struct Kernel {
    previous: f64,
    reference: f64,
    bars: Vec<f64>,
    peaks: Vec<f64>,
    rotation: f64,
    rays: Vec<f64>,
    level: f64,
    rings: Vec<Ring>,
    average: f64,
    cooldown: f64,
    glow: f64,
}

struct Ring {
    x: f64,
    y: f64,
    radius: f64,
    limit: f64,
    power: f64,
}

struct Palette {
    low: [f64; 3],
    high: [f64; 3],
}

impl Palette {
    fn color(&self, t: f64, alpha: f64) -> String {
        let channel =
            |i: usize| (self.low[i] + (self.high[i] - self.low[i]) * t.clamp(0.0, 1.0)).round();
        rgba(channel(0), channel(1), channel(2), alpha)
    }

    fn halo(&self, c: &mut Canvas, radius: f64, alpha: f64) {
        let brush = radial(
            160.0,
            100.0,
            0.0,
            160.0,
            100.0,
            radius,
            &[(0.0, &self.color(1.0, alpha)), (1.0, &self.color(1.0, 0.0))],
        );
        c.begin();
        c.arc(160.0, 100.0, radius, 0.0, TAU);
        c.fill(&brush);
    }
}

impl Kernel {
    fn ring(&mut self, x: f64, y: f64, limit: f64, power: f64) {
        if self.rings.len() == 60 {
            self.rings.remove(0);
        }
        self.rings.push(Ring {
            x,
            y,
            radius: 0.0,
            limit,
            power,
        });
    }

    fn render(&mut self, c: &mut Canvas, h: &Host) {
        let pack = MODE == "Pack";
        let mode = if pack { h.text("audioMode") } else { MODE };
        let scale = |key| (h.num(key) / 50.0).max(0.02);
        let speed = if pack { scale("fxSpeed") } else { 1.0 };
        let size = if pack { scale("fxSize") } else { 1.0 };
        let sensitivity = if pack {
            12.0 * scale("fxSensitivity")
        } else {
            h.num("sensitivity")
        };
        let palette = Palette {
            low: hex(h.text("color1")),
            high: hex(h.text("color2")),
        };
        let mut dt = (h.time - self.previous) / 1000.0;
        self.previous = h.time;
        if pack {
            dt = dt.min(0.05);
        }

        // JS first reinterprets each byte as signed, including 128 -> -128.
        let mut bins = h.audio().freq.map(|v| (v as i32 as i8 as f64).abs());
        self.reference = bins
            .iter()
            .copied()
            .fold((self.reference * 0.995).max(8.0), f64::max);
        for bin in &mut bins {
            *bin /= self.reference;
        }
        let band = |from: usize, to: usize| {
            let samples = &bins[from..to.max(from + 1)];
            (samples.iter().sum::<f64>() / samples.len() as f64 * sensitivity / 6.0).min(1.0)
        };

        c.op = "source-over".into();
        let bg = if pack {
            let [r, g, b] = hex(h.text("colorBg"));
            rgb(r, g, b)
        } else {
            let value = (h.num("bgBrightness") * 2.55).round();
            rgb(value, value, value)
        };
        c.fill_rect(0.0, 0.0, 320.0, 200.0, &bg);
        c.op = "lighter".into();
        match mode {
            "Shockwave" => {
                let bass = band(0, 10);
                self.average = self.average * 0.92 + bass * 0.08;
                self.cooldown -= dt;
                if bass > self.average * 1.3 && bass > 0.25 && self.cooldown <= 0.0 {
                    self.ring(160.0, 100.0, 260.0, bass);
                    self.cooldown = 0.16;
                }
                self.glow = bass.max(self.glow - dt * 2.0);
                palette.halo(c, 40.0 + self.glow * 90.0, self.glow * 0.8);
                let rate = if pack {
                    12.0 * speed
                } else {
                    h.num("ringSpeed")
                };
                let thickness = if pack { 7.0 * size } else { h.num("thickness") };
                for ring in self.rings.iter_mut().rev() {
                    ring.radius += rate * dt * 14.0;
                    let age = ring.radius / ring.limit;
                    if age >= 1.0 {
                        continue;
                    }
                    let alpha = (1.0 - age).powf(1.4) * (0.4 + 0.6 * ring.power);
                    let width = thickness * (0.5 + ring.power);
                    for (offset, line, tone) in [(0.0, width, 1.0), (width * 0.8, width * 0.9, 0.0)]
                    {
                        c.width = line;
                        c.begin();
                        c.arc(ring.x, ring.y, ring.radius + offset, 0.0, TAU);
                        c.stroke(&palette.color(tone, alpha));
                    }
                }
                self.rings.retain(|ring| ring.radius < ring.limit);
            }
            "Circle" => {
                let count = if pack {
                    (48.0 * scale("fxAmount")).round().clamp(12.0, 96.0)
                } else {
                    h.num("rays").round()
                };
                let rotation = if pack { 4.0 * speed } else { h.num("rotation") };
                self.rotation += rotation * 0.05 * dt;
                self.level = ((h.audio().level + 60.0) / 60.0)
                    .clamp(0.0, 1.0)
                    .max(self.level - dt * 1.5);
                let half = count / 2.0;
                let start = 22.0 * size + self.level * 14.0;
                let index = |k: f64| ((k / half).powf(1.5) * 90.0) as usize;
                self.rays.resize(self.rays.len().max(count as usize), 0.0);
                for i in 0..count as usize {
                    let k = (i as f64).min(count - 1.0 - i as f64);
                    let value = band(index(k), index(k + 1.0)).max(self.rays[i] - 0.03);
                    self.rays[i] = value;
                    let angle = self.rotation * TAU + i as f64 / count * TAU;
                    let end = start + 8.0 + value * 120.0;
                    c.width = (2.0 + value * 4.0) * size;
                    c.begin();
                    c.move_to(
                        160.0 + angle.cos() * start,
                        100.0 + angle.sin() * start * 0.8,
                    );
                    c.line_to(160.0 + angle.cos() * end, 100.0 + angle.sin() * end * 0.8);
                    c.stroke(&palette.color(value * 1.4, 0.4 + value * 0.6));
                }
                palette.halo(c, 30.0 + self.level * 40.0, 0.3 + self.level * 0.7);
            }
            _ => {
                let count = if pack {
                    (32.0 * scale("fxAmount")).round().clamp(8.0, 80.0)
                } else {
                    h.num("bars").round()
                };
                let fall = if pack {
                    10.0 * speed
                } else {
                    h.num("fallSpeed")
                };
                let width = 320.0 / count;
                let index = |i: usize| ((i as f64 / count).powf(1.6) * 100.0) as usize;
                self.bars.resize(self.bars.len().max(count as usize), 0.0);
                self.peaks.resize(self.peaks.len().max(count as usize), 0.0);
                let base = palette.color(0.0, 0.95);
                for i in 0..count as usize {
                    let value = band(index(i), index(i + 1)).max(self.bars[i] - fall / 300.0);
                    self.bars[i] = value;
                    self.peaks[i] = value.max(self.peaks[i] - 0.004);
                    let height = value * 200.0;
                    let brush = linear(
                        0.0,
                        200.0,
                        0.0,
                        200.0 - height.max(1.0),
                        &[(0.0, &base), (1.0, &palette.color(value * 1.3, 1.0))],
                    );
                    let x = i as f64 * width + 1.0;
                    c.fill_rect(x, 200.0 - height, width - 2.0, height, &brush);
                    c.fill_rect(
                        x,
                        200.0 - self.peaks[i] * 200.0 - 2.0,
                        width - 2.0,
                        2.0,
                        "rgba(255,255,255,0.9)",
                    );
                }
            }
        }
    }
}
