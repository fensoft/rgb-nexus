#[derive(Default)]
struct Kernel {
    bands: Vec<Band>,
    last: f64,
    time: f64,
    bass: f64,
}

// Each state update in this revision writes to a Float32Array.
#[derive(Clone, Copy, Default)]
struct Band {
    value: f32,
    peak: f32,
    speed: f32,
}

impl Band {
    fn update(&mut self, target: f64, fall: f64, dt: f64) {
        let current = self.value as f64;
        self.value = if target >= current {
            current + (target - current) * 0.45
        } else {
            (current - fall).max(0.0)
        } as f32;
        if self.value >= self.peak {
            self.peak = self.value;
            self.speed = 0.0;
        } else {
            self.speed = (self.speed as f64 + 0.0025 * (dt * 60.0)) as f32;
            self.peak = (self.peak as f64 - self.speed as f64).max(0.0) as f32;
        }
    }
}

impl Light for Kernel {
    fn init(&mut self, _c: &mut Canvas, h: &Host) {
        self.last = h.now;
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{FRAC_PI_2, TAU};
        let dt = ((h.now - self.last) / 1000.0).min(0.1);
        self.last = h.now;
        self.time += dt;
        let count = h.num("barCount").clamp(12.0, 48.0);
        let boost = h.num("volumeBoost").clamp(1.0, 25.0) / 5.0;
        let gain = h.num("barSens").clamp(5.0, 100.0) / 30.0 * boost;
        let bins = h.audio().freq.map(|v| v as i32 as u8 as f64);
        let bass = bins[..10].iter().sum::<f64>() / 2550.0 * boost;
        self.bass += ((bass - 0.45).max(0.0) * 2.0 - self.bass) * 0.25;
        let fall = (0.015 + h.num("decay").clamp(1.0, 10.0) / 10.0 * 0.06) * (dt * 60.0);
        self.bands.resize(64, Band::default());
        let index = |i: usize| ((i as f64 / count).powf(1.55) * 200.0) as usize;
        for (i, band) in self
            .bands
            .iter_mut()
            .take(count.ceil() as usize)
            .enumerate()
        {
            let lo = index(i);
            let hi = index(i + 1).clamp(lo + 1, 200);
            let max = bins[lo..hi].iter().copied().fold(0.0, f64::max);
            band.update((max / 255.0 * gain).min(1.0), fall, dt);
        }

        let first = hex(h.text("color1"));
        let last = hex(h.text("color2"));
        let tint = |alpha| rgba(first[0], first[1], first[2], alpha);
        let hue = self.time * h.num("rainbowSpeed").clamp(1.0, 100.0) * 1.5;
        let mode = h.text("colorMode");
        let brush = |pos: f64, v: f64| match mode {
            "Neon Flame" if v < 0.4 => rgb(
                (180.0 + v / 0.4 * 75.0).round(),
                (v / 0.4 * 70.0).round(),
                0.0,
            ),
            "Neon Flame" if v < 0.8 => rgb(255.0, (70.0 + (v - 0.4) / 0.4 * 160.0).round(), 0.0),
            "Neon Flame" => rgb(255.0, 255.0, ((v - 0.8) / 0.2 * 220.0).round()),
            "Matrix" => rgb(
                (v * 100.0).round(),
                (110.0 + v * 145.0).round(),
                (v * 100.0).round(),
            ),
            "Rainbow" => hsl(((hue + pos * 360.0) % 360.0).floor(), 100.0, 55.0),
            "Custom Gradient" => {
                let channel = |i: usize| (first[i] + (last[i] - first[i]) * v).round();
                rgb(channel(0), channel(1), channel(2))
            }
            "Solid" => rgb(first[0], first[1], first[2]),
            _ => rgb((v * 255.0).round(), ((1.0 - v) * 230.0).round(), 255.0),
        };
        c.fill_rect(0.0, 0.0, 320.0, 200.0, h.text("bgColor"));
        if h.flag("bassPulse") && self.bass > 0.05 {
            c.fill_rect(0.0, 0.0, 320.0, 200.0, &tint((self.bass * 0.35).min(0.28)));
        }
        let style = h.text("styleMode");
        let caps = h.flag("showToppers");
        let top = h.text("topperColor");
        if style == "Pulse Rings" {
            let core = 18.0 + self.bass * 15.0;
            let spokes = count.min(36.0);
            c.begin();
            c.arc(160.0, 100.0, core, 0.0, TAU);
            c.fill(&brush(0.2, 0.7));
            c.width = (TAU * core / (spokes * 1.5)).max(2.5);
            for s in 0..spokes.ceil() as usize {
                let angle = s as f64 * (TAU / spokes) - FRAC_PI_2;
                let pos = s as f64 / spokes;
                let band = self.bands[(pos * count) as usize];
                let end = core + band.value as f64 * (90.0 - core);
                let peak = band.peak as f64 * (90.0 - core);
                let x = |radius| 160.0 + angle.cos() * radius;
                let y = |radius| 100.0 + angle.sin() * radius;
                c.begin();
                c.move_to(x(core), y(core));
                c.line_to(x(end), y(end));
                c.stroke(&brush(pos, band.value as f64));
                if caps && peak > 3.0 {
                    let radius = core + peak + 3.0;
                    c.begin();
                    c.arc(x(radius), y(radius), 2.0, 0.0, TAU);
                    c.fill(top);
                }
            }
            return;
        }
        let dual = style == "Dual Mirror";
        let gap = h.num("barGap").clamp(0.0, 8.0);
        let width = ((320.0 - (count - 1.0) * gap) / count).max(1.0);
        let half = count / 2.0;
        let scale = if dual { 92.0 } else { 184.0 };
        for i in 0..count.ceil() as usize {
            let i = i as f64;
            let source = if style == "Left to Right" {
                i
            } else if i < half {
                ((1.0 - i / half) * (count - 1.0)).floor()
            } else {
                ((i - half) / half * (count - 1.0)).floor()
            };
            let band = self.bands[source as usize];
            let height = band.value as f64 * scale;
            let peak = band.peak as f64 * scale;
            let x = i * (width + gap);
            let color = brush(source / count, band.value as f64);
            if dual {
                c.fill_rect(x, 0.0, width, height, &color);
                c.fill_rect(x, 200.0 - height, width, height, &color);
                if caps && peak > 2.0 {
                    c.fill_rect(x, peak + 2.0, width, 2.0, top);
                    c.fill_rect(x, 200.0 - peak - 4.0, width, 2.0, top);
                }
            } else {
                c.fill_rect(x, 200.0 - height - 2.0, width, height, &color);
                if caps && peak > 2.0 {
                    c.fill_rect(x, 200.0 - peak - 5.0, width, 2.0, top);
                }
            }
        }
        if dual {
            c.fill_rect(0.0, 99.0, 320.0, 2.0, "rgba(255,255,255,0.4)");
        } else {
            c.fill_rect(0.0, 198.0, 320.0, 2.0, &tint(0.35));
        }
    }
}
