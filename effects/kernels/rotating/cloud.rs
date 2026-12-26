#[derive(Default)]
struct Kernel {
    offset: f64,
    stars: Vec<Star>,
}
struct Star {
    radius: f64,
    angle: f64,
    color: String,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        let palette = [[255., 215., 0.], [0., 255., 255.], [128., 0., 128.]];
        for _ in 0..50 {
            let radius = h.random() * 110. + 50.;
            let angle = h.random() * std::f64::consts::TAU;
            let position = (radius - 50.) / 110. * 2.;
            let index = position as usize;
            let [r, g, b] = std::array::from_fn(|i| {
                let a = palette[index][i];
                (a + (palette[index + 1][i] - a) * (position - index as f64)).round()
            });
            self.stars.push(Star {
                radius,
                angle,
                color: rgb(r, g, b),
            });
        }
        self.draw(c, h);
    }
    fn draw(&mut self, c: &mut Canvas, _: &Host) {
        use std::f64::consts::TAU;
        self.offset += 0.003;
        if self.offset >= 0.5 {
            self.offset = 0.;
        }
        c.fill_rect(0., 0., 320., 200., "rgba(0,0,0,0.1)");
        c.begin();
        c.arc(160., 100., 15., 0., TAU);
        c.fill("black");
        let ring = radial(
            160.,
            100.,
            15.,
            160.,
            100.,
            30.,
            &[
                (0., "rgba(0,0,0,0)"),
                (0.5 + self.offset, "rgba(55,79,135,0.8)"),
                (1., "rgba(0,0,0,0)"),
            ],
        );
        c.begin();
        c.arc(160., 100., 35., 0., TAU);
        c.fill(&ring);
        for star in &mut self.stars {
            star.angle += 0.003;
            let (s, k) = star.angle.sin_cos();
            c.save();
            c.translate(160. + k * star.radius, 100. + s * star.radius);
            c.begin();
            c.arc(0., 0., 10., 0., TAU);
            c.fill(&star.color);
            c.restore();
        }
    }
}
