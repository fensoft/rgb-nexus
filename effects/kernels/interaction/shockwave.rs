#[derive(Default)]
struct Shockwave {
    waves: Vec<(f64, f64, f64)>,
}

impl Shockwave {
    fn tap(&mut self, _: &Host, x: f64, y: f64) {
        push_bounded(&mut self.waves, (x, y, 0.), 60);
    }

    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (step, limit, width, center, inner, outer) = if PACK {
            let orange = hex(h.text("color2"));
            (
                150. * factor(h, "fxSpeed") * dt,
                45. * factor(h, "fxSize"),
                6. * factor(h, "fxThickness"),
                orange,
                orange,
                hex(h.text("color1")),
            )
        } else {
            (
                h.num("waveSpeed") * 0.25,
                h.num("waveSize"),
                h.num("waveThickness"),
                [255., 140., 0.],
                [255., 120., 0.],
                [0., 110., 255.],
            )
        };
        for (x, y, r) in self.waves.iter_mut().rev() {
            *r += step;
            if *r >= limit {
                continue;
            }
            let a = (1. - *r / limit).powf(1.5);
            glow(c, *x, *y, (*r * 0.8).max(1.), center, a, TURN);
            for (radius, line, color) in
                [(*r, width, inner), (*r + width * 0.8, width * 0.9, outer)]
            {
                c.width = line;
                c.begin();
                c.arc(*x, *y, radius, 0., TURN);
                c.stroke(&css(color, a));
            }
        }
        self.waves.retain(|w| w.2 < limit);
    }
}
