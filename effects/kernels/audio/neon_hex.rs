#[derive(Default)]
struct Kernel {
    tick: f64,
    lines: Vec<Line>,
}

#[derive(Default)]
struct Line {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    angle: f64,
    age: f64,
    elapsed: f64,
    duration: f64,
    rate: f64,
    hue: f64,
    saturation: f64,
}

impl Line {
    fn turn(&mut self, h: &Host, tick: f64, angle: f64, length: f64, mut reset: bool) {
        let chance = h.num("resetChance") / 100.0;
        loop {
            if reset {
                *self = Self::default();
                let profile = h.text("colorProfile");
                if profile == "Rainbow" {
                    self.hue = tick * (h.num("colorSpeed") / 200.0) % 360.0;
                    self.saturation = 100.0;
                } else {
                    let colors = palette(profile);
                    [self.hue, self.saturation] =
                        colors[(h.random() * colors.len() as f64) as usize];
                }
                self.rate = 0.01 + 0.02 * h.random();
            }
            self.x += self.dx;
            self.y += self.dy;
            self.elapsed = 0.0;
            self.duration = (10.0 + 10.0 * h.random()).floor();
            self.angle += if h.random() < 0.5 { angle } else { -angle };
            (self.dy, self.dx) = self.angle.sin_cos();
            reset = h.random() < chance
                || self.x.abs() > 160.0 / length
                || self.y.abs() > 100.0 / length;
            if !reset {
                break;
            }
        }
    }
}

impl Light for Kernel {
    fn supports(&self, values: &Value) -> bool {
        // The script recursively resets forever at 100%; do not enter its loop.
        values["resetChance"]
            .as_f64()
            .is_some_and(|chance| chance < 100.0)
    }

    fn init(&mut self, c: &mut Canvas, h: &Host) {
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let sides = match h.text("shape") {
            "Triangle" => 3.0,
            "Square" => 4.0,
            _ => 6.0,
        };
        let angle = TAU / sides;
        let length = h.num("lineLength");
        let mut brightness = h.num("brightness");
        if h.flag("soundResponsive") {
            let bass = (h.audio().freq[2] as i32 as i8 as f64).abs()
                + (h.audio().freq[3] as i32 as i8 as f64).abs();
            brightness += bass / 2.0 / 128.0 * h.num("soundResponsiveness");
        }
        self.tick += 1.0;
        // The entire buffer persists between frames, including off-grid trails.
        let fade = 50 - (h.num("trailAmount") / 99.0 * 49.0).floor() as u8;
        for y in 0..200 {
            for x in 0..320 {
                let color = c.get(x as f64, y as f64).map(|v| v.saturating_sub(fade));
                c.put(x as f64, y as f64, color);
            }
        }
        let count = h.num("lineCount") as usize;
        if self.lines.len() < count {
            let mut line = Line::default();
            line.turn(h, self.tick, angle, length, true);
            self.lines.push(line);
        } else {
            self.lines.truncate(count);
        }
        let size = h.num("particleSize");
        let spark = h.num("sparkSize");
        let probability = h.num("sparkChance") / 100.0;
        let pulse = h.num("pulseAmount");
        for line in &mut self.lines {
            line.elapsed += 1.0;
            line.age += 1.0;
            if line.elapsed >= line.duration {
                line.turn(h, self.tick, angle, length, false);
            }
            let progress = (line.elapsed / line.duration * PI / 2.0).sin();
            let x = 160.0 + (line.x + line.dx * progress) * length;
            let y = 100.0 + (line.y + line.dy * progress) * length;
            let light = brightness + pulse * (line.age * line.rate).sin();
            let color = hsl(line.hue, line.saturation, light);
            c.fill_rect(x, y, size, size, &color);
            if h.random() < probability {
                let jitter = || h.random() * 10.0 * if h.random() < 0.5 { 1.0 } else { -1.0 };
                c.fill_rect(
                    x + jitter() - spark / 2.0,
                    y + jitter() - spark / 2.0,
                    spark,
                    spark,
                    &color,
                );
            }
        }
    }
}
