#[derive(Default)]
struct Kernel {
    last: Option<f64>,
    phase: f64,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::TAU;
        let dt = (h.time - self.last.replace(h.time).unwrap_or(h.time)).min(50.) / 1000.;
        let direction = if h.text("flowDirection") == "向左" {
            -1.
        } else {
            1.
        };
        self.phase += dt * direction * h.num("flowSpeed").clamp(0., 100.) * 0.024;
        let t = self.phase;
        let color = h.text("tideColor");
        let bg = linear(
            35.,
            0.,
            220.,
            200.,
            &[(0., "#19234f"), (0.52, "#081427"), (1., "#030819")],
        );
        c.fill_rect(0., 0., 320., 200., &bg);
        let plume = radial(
            174.,
            102.,
            0.,
            174.,
            102.,
            175.,
            &[
                (0., &format!("{color}48")),
                (0.44, &format!("{color}19")),
                (1., &format!("{color}00")),
            ],
        );
        c.fill_rect(0., 0., 320., 200., &plume);
        let brush = linear(
            0.,
            0.,
            320.,
            0.,
            &[
                (0., "#4b62de"),
                (0.34, color),
                (0.57, "#adfff3"),
                (0.82, color),
                (1., "#4168d2"),
            ],
        );
        c.save();
        c.op = "screen".into();
        for [offset, scale, width, alpha] in RIBBONS {
            c.begin();
            for i in 0..=80 {
                let x = i as f64 * 4.;
                let p = x / 320.;
                let y = 135. - p * 71.
                    + offset
                    + scale * (p * 9.5 - t + 0.65).sin() * 24.
                    + (p * 15.5 - t * 0.64 + offset * 0.042).sin() * 8.;
                if i == 0 {
                    c.move_to(x, y);
                } else {
                    c.line_to(x, y);
                }
            }
            for (w, a) in [(16., 0.1), (5., 0.21), (width, 1.)] {
                c.width = w;
                c.alpha = alpha * a;
                c.stroke(&brush);
            }
        }
        if h.flag("showSparks") {
            for i in 0..75 {
                let size = if i % 13 == 0 {
                    1.15
                } else {
                    0.32 + (i % 7) as f64 * 0.09
                };
                let i = i as f64;
                let angle = i * 2.39996 % TAU;
                let x = ((i * 43.71 % 320. + t * (6. + size * 3.)) % 320. + 320.) % 320.;
                let y = 13. + i * 31.13 % 173. + (angle - t * 0.6).sin() * 4.;
                c.alpha = 0.21 + 0.31 * (0.5 + (angle + t * 1.6).sin() * 0.5);
                c.begin();
                c.arc(x, y, size, 0., TAU);
                c.fill(if size > 1. { "#d5fffa" } else { color });
            }
        }
        c.restore();
    }
}
