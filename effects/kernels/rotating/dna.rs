#[derive(Default)]
struct Kernel {
    hue: f64,
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        c.fill_rect(0., 0., 320., 200., h.text("backgroundColor"));
        let time = h.now / (100. * (11. - h.num("speed")));
        let direction = if h.flag("reverse") { -1. } else { 1. };
        let cycle = h.flag("colorCycleEnabled");
        let rainbow = h.flag("rainbow");
        let spread = h.num("verticalSpread");
        let gap = 1. / (h.num("horizontalSpread") + 4.);
        let points: [[f64; 3]; 26] = std::array::from_fn(|i| {
            let link = (i / 2) as f64;
            let angle = time + direction * (gap * link * PI) + if i % 2 == 0 { 0. } else { PI };
            [
                -20. + link * 30.,
                100. + angle.sin() * spread,
                10. + angle.cos() * 5.,
            ]
        });
        let colors: [String; 13] = std::array::from_fn(|i| {
            if !cycle && !rainbow {
                return h.text("helixColor").to_owned();
            }
            let hue = if rainbow {
                360. / 13. * (i as f64 - 1.) + if cycle { direction * self.hue } else { 0. }
            } else {
                self.hue
            };
            hsl(hue, 100., 50.)
        });
        c.width = h.num("linkSize");
        let mut link = |i: usize, j: usize| {
            c.begin();
            c.move_to(points[i][0], points[i][1]);
            c.line_to(points[j][0], points[j][1]);
            c.stroke(&colors[j / 2]);
        };
        if h.flag("innerLinks") {
            for i in 0..13 {
                link(2 * i, 2 * i + 1);
            }
        }
        if h.flag("outerLinks") {
            for i in 0..24 {
                link(i, i + 2);
            }
        }
        for (i, [x, y, r]) in points.into_iter().enumerate() {
            c.begin();
            c.arc(x, y, r, 0., TAU);
            c.close();
            c.fill(&colors[i / 2]);
        }
        self.hue = (self.hue + h.num("colorCycleSpeed") / 40.) % 360.;
    }
}
