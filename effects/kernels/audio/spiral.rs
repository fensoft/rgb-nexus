#[derive(Default)]
struct Kernel {
    frame: f64,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::PI;
        let rotation = self.frame * (h.num("speed") / 10.0) * 0.01;
        let arms = h.num("spiralArms");
        let zoom = h.num("zoom");
        let ramp = Ramp::new(h, "color1", "color2");
        let mut wave = h.num("waveAmount") / 100.0;
        if h.flag("soundResponsive") {
            wave += h.audio().freq[4] as i32 as u8 as f64 / 255.0
                * (h.num("soundResponsiveness") / 5.0);
        }
        c.fill_rect(
            0.0,
            0.0,
            320.0,
            200.0,
            &rgba(0.0, 0.0, 0.0, 1.0 - h.num("trailAmount") / 100.0),
        );
        c.width = h.num("lineWidth") / 2.0;
        // The script's shimmer toggle isn't exposed in this revision. Precompute
        // the radius and brush shared by every arm for each stroke.
        let mut steps = Vec::with_capacity(499);
        for i in 1..500 {
            let fraction = i as f64 / 500.0;
            let angle = fraction * PI * 4.0;
            let mut radius = fraction * 35600.0_f64.sqrt() * zoom;
            radius += (angle * 10.0 + rotation).sin() * (radius * 0.2 * wave);
            let [r, g, b] = ramp.at(((angle * 2.0 + rotation).sin() + 1.0) / 2.0);
            steps.push((angle + rotation, radius, rgb(r, g, b)));
        }
        for arm in 0..arms as usize {
            let offset = arm as f64 / arms * PI * 2.0;
            let (mut x, mut y) = (160.0, 100.0);
            for (phase, radius, brush) in &steps {
                c.begin();
                c.move_to(x, y);
                x = 160.0 + (phase + offset).cos() * radius;
                y = 100.0 + (phase + offset).sin() * radius;
                c.line_to(x, y);
                c.stroke(brush);
            }
        }
        self.frame += 1.0;
    }
}
