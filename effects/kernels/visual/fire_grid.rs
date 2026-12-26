#[derive(Default, Clone)]
struct Kernel {
    heat: Vec<u8>,
    seed: u32,
}
const DENSE: bool = true;
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, _: &Host) {
        self.heat.resize(64000, 0);
        self.seed = 12345;
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let hot = h.num("intensity").clamp(10., 100.) * 2.55;
        let cool = h.num("cooling").clamp(1., 20.);
        let mut random = || {
            self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
            self.seed as f64 / 4294967296.
        };
        let fire = &mut self.heat;
        for v in &mut fire[63680..] {
            *v = if random() < 0.6 { hot } else { hot * 0.3 } as u8;
        }
        for y in 0..199 {
            let b = (y + 1) * 320;
            for x in 0usize..320 {
                let sum = [
                    b + x.saturating_sub(1),
                    b + x,
                    b + (x + 1).min(319),
                    (b + 320).min(63680) + x,
                ]
                .into_iter()
                .map(|i| fire[i] as f64)
                .sum::<f64>();
                fire[y * 320 + x] = (sum / 4. - cool * random()) as u8;
            }
        }
        for &[x, y] in h.points {
            let heat = fire[y as usize * 320 + x as usize];
            let [a, b, d] = [0, 85, 170].map(|v| heat.saturating_sub(v).saturating_mul(3));
            c.put(
                x.into(),
                y.into(),
                match h.text("flame") {
                    "Blue" => [d, b, a],
                    "Green" => [d, a, b],
                    _ => [a, b, d],
                },
            );
        }
    }
}
