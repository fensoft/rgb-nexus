#[derive(Default, Clone)]
struct Kernel {
    heat: Vec<f32>,
}
const DENSE: bool = true;
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.heat.resize(4000, 0.);
        self.draw(c, h);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let fire = &mut self.heat;
        for v in &mut fire[3920..] {
            *v = if h.random() < h.num("intensity") / 100. {
                1.
            } else {
                (h.random() * 0.4) as f32
            };
        }
        // Each update only reads lower rows, so no second heat buffer is needed.
        for y in 0..49 {
            let b = (y + 1) * 80;
            for x in 0..80 {
                let sum = [
                    b + x,
                    b + (x + 79) % 80,
                    b + (x + 1) % 80,
                    ((y + 2).min(49)) * 80 + x,
                ]
                .iter()
                .map(|&i| fire[i] as f64)
                .sum::<f64>();
                fire[y * 80 + x] = (sum / 4.15) as f32;
            }
        }
        let palette = palette(h.text("palette"));
        for &[x, y] in h.points {
            let v = (fire[y as usize / 4 * 80 + x as usize / 4] as f64).clamp(0., 0.999) * 4.;
            let i = v as usize;
            c.put(
                x.into(),
                y.into(),
                [0, 1, 2].map(|k| {
                    let a = palette[i][k] as f64;
                    (a + (palette[i + 1][k] as f64 - a) * (v - i as f64)) as u8
                }),
            );
        }
    }
}
