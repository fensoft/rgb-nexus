#[derive(Default)]
struct Kernel {
    bands: Vec<Band>,
    drops: [Drop; 6],
    next_color: usize,
    cooldown: u8,
}

#[derive(Clone, Copy)]
struct Band {
    reference: f64,
    display: f64,
}

#[derive(Default)]
struct Drop {
    radius: f64,
    age: u8,
    color: usize,
}

impl Kernel {
    fn update_bands(&mut self, h: &Host, count: usize) {
        if self.bands.len() != count {
            self.bands = vec![
                Band {
                    reference: 10.0,
                    display: 0.0
                };
                count
            ];
        }
        let playing = h.audio().level > h.num("silenceThreshold");
        let decay = h.num("decay");
        let logarithmic = h.flag("logBands");
        let ratio = 200.0_f64.powf(1.0 / count as f64);
        let mut edge = 1.0_f64;
        for (i, band) in self.bands.iter_mut().enumerate() {
            let mut value = 0.0;
            if playing {
                let (lo, hi) = if logarithmic {
                    let lo = edge.round() as usize - 1;
                    edge *= ratio;
                    (lo, (edge.round() as usize - 1).clamp(lo + 1, 200))
                } else {
                    let step = 200 / count;
                    (i * step, (i + 1) * step)
                };
                let sum: f64 = h.audio().freq[lo..hi]
                    .iter()
                    .map(|&v| (v as i32 as i8).max(0) as f64)
                    .sum();
                let raw = sum / (hi - lo) as f64;
                band.reference = (band.reference * 0.995).max(raw).max(10.0);
                value = raw / band.reference * 255.0 * 0.85;
            }
            band.display = (band.display - decay).max(value);
        }
    }

    fn waterdrop(&mut self, c: &mut Canvas, h: &Host, colors: &[[f64; 3]]) {
        self.cooldown = self.cooldown.saturating_sub(1);
        let bass = self.bands[..3]
            .iter()
            .map(|band| band.display)
            .fold(0.0, f64::max);
        if bass > h.num("bassThreshold") && self.cooldown == 0 {
            if let Some(drop) = self.drops.iter_mut().find(|d| d.age == 0) {
                drop.age = 255;
                drop.radius = 0.0;
                drop.color = self.next_color % colors.len();
                self.next_color = (self.next_color + 1) % colors.len();
                self.cooldown = 3;
            }
        }
        for x in [80.0, 240.0] {
            for drop in self.drops.iter().filter(|d| d.age > 0) {
                let [r, g, b] = colors[drop.color % colors.len()];
                c.begin();
                c.arc(x, 100.0, drop.radius, 0.0, std::f64::consts::TAU);
                c.width = 6.0;
                c.stroke(&rgba(r, g, b, drop.age as f64 / 255.0));
            }
        }
        for drop in self.drops.iter_mut().filter(|d| d.age > 0) {
            drop.radius += 6.0;
            drop.age = drop.age.saturating_sub(8);
        }
    }
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let count = h.num("bandCount").clamp(8.0, 80.0) as usize;
        let levels = h.num("colorLevels").clamp(1.0, 40.0) as usize;
        c.fill_rect(0.0, 0.0, 320.0, 200.0, h.text("BgColor"));
        self.update_bands(h, count);
        let stops = palette(h.text("paletteName"));
        let cap = h.num("brightnessCap");
        let colors: Vec<[f64; 3]> = (0..levels)
            .map(|row| {
                let pos = row as f64 / (levels - 1).max(1) as f64 * (stops.len() - 1) as f64;
                let a = stops[pos as usize];
                let b = stops[(pos as usize + 1).min(stops.len() - 1)];
                std::array::from_fn(|i| {
                    let linear = (a[i] + (b[i] - a[i]) * pos.fract()).round();
                    (linear * cap / 100.0).round()
                })
            })
            .collect();
        let mode = h.text("effectMode");
        if mode == "Waterdrop" {
            self.waterdrop(c, h, &colors);
            return;
        }
        let brushes: Vec<_> = colors.into_iter().map(|[r, g, b]| rgb(r, g, b)).collect();
        let row_height = 200.0 / levels as f64;
        let height = (row_height - 1.0).max(1.0);
        if matches!(mode, "Bars" | "Dots") {
            let col = 320.0 / count as f64;
            for (i, band) in self.bands.iter().enumerate() {
                let lit = (band.display * (levels + 1) as f64 / 256.0) as usize;
                for (j, brush) in brushes.iter().enumerate().take(lit) {
                    if mode == "Bars" || j + 1 == lit {
                        c.fill_rect(
                            i as f64 * col,
                            200.0 - (j + 1) as f64 * row_height,
                            (col - 1.0).max(1.0),
                            height,
                            brush,
                        );
                    }
                }
            }
        } else {
            for (row, brush) in brushes.iter().enumerate() {
                let value = self.bands[(row * 2).min(count - 1)].display;
                if value <= 0.0 {
                    continue;
                }
                let width = (value * 160.0 / 210.0).min(160.0);
                let y = row as f64 * row_height;
                if mode == "Kitt" {
                    c.fill_rect(160.0 - width, y, width * 2.0, height, brush);
                } else {
                    let dx = width / levels as f64;
                    for (i, color) in brushes.iter().enumerate() {
                        c.fill_rect(160.0 + i as f64 * dx, y, dx + 1.0, height, color);
                        c.fill_rect(160.0 - (i + 1) as f64 * dx, y, dx + 1.0, height, color);
                    }
                }
            }
        }
    }
}
