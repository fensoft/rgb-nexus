const DENSE: bool = true;

#[derive(Default, Clone)]
struct Kernel {
    last: f64,
    preset: String,
    spectrum: Vec<[u8; 3]>,
    bubbles: Vec<Bubble>,
}

#[derive(Clone)]
struct Bubble {
    x: f64,
    y: f64,
    index: usize,
    strength: f64,
    radius: f64,
}

impl Kernel {
    fn gradient(&mut self, preset: &str) {
        self.preset = preset.to_owned();
        let colors: Vec<_> = palette(preset)
            .iter()
            .map(|&[r, g, b]| rgb(r, g, b))
            .collect();
        let step = 1.0 / (colors.len() - 1) as f64;
        let stops: Vec<_> = colors
            .iter()
            .enumerate()
            .map(|(i, color)| (i as f64 * step, color.as_str()))
            .collect();
        let row = Canvas::new(200, 1);
        row.fill_rect(0.0, 0.0, 200.0, 1.0, &linear(0.0, 0.0, 200.0, 0.0, &stops));
        self.spectrum = (0..200).map(|i| row.get(i as f64, 0.0)).collect();
    }

    fn spawn(&mut self, h: &Host) {
        let limit = h.num("max_bubbles") as usize;
        if self.bubbles.len() >= limit {
            return;
        }
        let threshold = h.num("trigger") / 100.0;
        let mut occupied = [false; 200];
        for bubble in &self.bubbles {
            occupied[bubble.index] = true;
        }
        let mut candidates: Vec<_> = h
            .audio()
            .freq
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| {
                let strength = (v as i32 as i8 as f64).abs() / 128.0;
                (strength >= threshold && !occupied[i]).then_some((i, strength))
            })
            .collect();
        candidates.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (index, strength) in candidates.into_iter().take(limit - self.bubbles.len()) {
            let f = index as f64 / 199.0;
            let (x, y) = match h.text("spawnMode") {
                "Random XY" => (h.random(), h.random()),
                "Random X" => (h.random(), 1.0 - f),
                "Random Y" => (f, h.random()),
                _ => (0.5, 0.5),
            };
            self.bubbles.push(Bubble {
                x: x * 320.0,
                y: y * 200.0,
                index,
                strength: strength.clamp(0.2, 0.8),
                radius: 0.0,
            });
        }
    }
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = if self.last == 0.0 {
            0.016
        } else {
            (h.time - self.last) / 1000.0
        };
        self.last = h.time;
        if dt <= 0.0 {
            return;
        }
        if self.preset != h.text("preset") || self.spectrum.is_empty() {
            self.gradient(h.text("preset"));
        }
        let speed = 0.1 * (h.num("speed") / 10.0) * dt * 60.0;
        for bubble in &mut self.bubbles {
            bubble.radius += speed * (1.0 / bubble.strength);
        }
        // Expiring bubbles still occupy a frequency during the spawn pass.
        self.spawn(h);
        let limit = h.num("max_expansion") / 100.0 * (142400.0_f64.sqrt() / 2.0);
        self.bubbles.retain(|b| b.radius < limit * b.strength);
        let thickness = h.num("bubbles_thickness") / 10.0;
        let mut samples = vec![[0u8; 3]; h.points.len()];
        for b in &self.bubbles {
            let width = (thickness * b.strength).max(1.0);
            let fade = (1.0 - (b.radius / (limit * b.strength).max(1.0)).min(1.0)).sqrt();
            let color = self.spectrum[b.index];
            let extent = b.radius + width;
            let start = h
                .points
                .partition_point(|&[_, y]| (y as f64) < (b.y - extent).floor());
            let end = h
                .points
                .partition_point(|&[_, y]| (y as f64) < (b.y + extent).ceil());
            for (&[x, y], sample) in h.points[start..end].iter().zip(&mut samples[start..end]) {
                let dx = b.x - x as f64 - 0.5;
                let dy = b.y - y as f64 - 0.5;
                if dx.abs() > extent {
                    continue;
                }
                let distance = ((dx * dx + dy * dy).sqrt() - b.radius).abs();
                if distance > width {
                    continue;
                }
                let value = (1.0 - distance / width).powf(3.0);
                if value > 0.01 {
                    let light = value * fade * 255.0 / 255.0;
                    for (dst, src) in sample.iter_mut().zip(color) {
                        let channel = (src as f64 * light).round() as u16;
                        *dst = (255 - (((255 - *dst as u16) * (255 - channel)) >> 8)) as u8;
                    }
                }
            }
        }
        for (&[x, y], color) in h.points.iter().zip(samples) {
            c.put(x as f64, y as f64, color);
        }
    }
}
