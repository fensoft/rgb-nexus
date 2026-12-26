#[derive(Default)]
struct Kernel {
    angle: f64,
    cycle: f64,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        c.fill_rect(0., 0., 320., 200., "black");
        if h.flag("cycleOn") {
            if self.cycle < 360. {
                self.cycle += h.num("cycleSpeed") / 50.;
            } else {
                self.cycle %= 360.;
            }
        }
        if self.angle < TAU {
            self.angle += PI / 50. * h.num("effectSpeed") / 50.;
        } else {
            self.angle = 0.;
        }
        // As in the original host, oneffectChoiceChanged isn't called during
        // initialization. The active matrix is the JS initializer, not the list.
        let height = h.num("effectHeight");
        for (i, column) in COLUMNS.iter().enumerate() {
            let x = i as f64 * 20.;
            let wave = if h.flag("windOn") {
                (self.angle - x / 3.).sin()
            } else {
                0.
            };
            for (j, &[hue, sat, light]) in column.iter().enumerate() {
                let y = j as f64 * 20. - 3.;
                c.begin();
                c.arc(
                    x + wave * height / 10.,
                    y + wave * height / 4.5,
                    17. - wave * 3.,
                    0.,
                    TAU,
                );
                c.fill(&hsl(
                    hue + self.cycle,
                    sat,
                    light - wave * h.num("effectLight") / 5.,
                ));
            }
        }
    }
}
