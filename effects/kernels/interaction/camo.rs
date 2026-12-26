#[derive(Default)]
struct Kernel {
    ripples: Vec<Ripple>,
}
struct Ripple {
    origin: (f64, f64),
    xs: [f64; 5],
    ys: [f64; 5],
    remaining: f64,
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        // The compatibility runtime sets the global tapEffects flag to true.
        self.ripples.push(Ripple {
            origin: (x, y),
            remaining: h.random() * 75. + 75.,
            xs: std::array::from_fn(|_| h.random() * 320.),
            ys: std::array::from_fn(|_| h.random() * 200.),
        });
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let gradient = linear(
            0.,
            0.,
            320.,
            1.,
            &[
                (0.1, h.text("color1")),
                (0.33, h.text("color2")),
                (0.66, h.text("color3")),
                (1., h.text("color4")),
            ],
        );
        c.fill_rect(0., 0., 320., 200., &gradient);
        for ripple in &mut self.ripples {
            c.width = 320.;
            c.begin();
            c.move_to(ripple.origin.0, ripple.origin.1);
            for (x, y) in ripple.xs.into_iter().zip(ripple.ys) {
                c.line_to(x, y);
            }
            c.stroke("black");
            ripple.remaining -= 1.;
        }
        // The source's forward splice skips the next item after each removal.
        let mut skip = false;
        self.ripples.retain(|r| {
            skip = !skip && r.remaining <= 0.;
            !skip
        });
    }
}
