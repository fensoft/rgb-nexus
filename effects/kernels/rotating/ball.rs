#[derive(Default)]
struct Kernel {
    angle: f64,
    gradient: String,
}

impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        let stops = glow_stops(
            h,
            &[
                (0., 1.),
                (0.5, 0.3),
                (0.65, 0.15),
                (0.755, 0.075),
                (0.8285, 0.037),
                (0.88, 0.019),
                (1., 0.),
            ],
        );
        let refs = stops
            .iter()
            .map(|(pos, color)| (*pos, color.as_str()))
            .collect::<Vec<_>>();
        let y = 100. - h.num("distance");
        self.gradient = radial(160., y, 0., 160., y, h.num("radius"), &refs);
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::TAU;
        c.fill_rect(0., 0., 320., 200., h.text("bg"));
        self.angle = (self.angle + h.num("speed") * 0.001) % TAU;
        let distance = h.num("distance");
        let y = 100. - distance;
        c.save();
        c.translate(160., y + distance);
        c.rotate(self.angle);
        c.translate(-160., -y - distance);
        c.begin();
        c.arc(160., y, h.num("radius"), 0., TAU);
        c.fill(&self.gradient);
        c.restore();
    }
}
