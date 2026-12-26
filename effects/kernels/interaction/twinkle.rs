#[derive(Default, Clone)]
struct Twinkle {
    stars: Vec<Star>,
}
#[derive(Clone)]
struct Star {
    x: f64,
    y: f64,
    age: f64,
    color: usize,
    lifetime: f64,
}
impl Star {
    fn new(h: &Host, initial: bool) -> Self {
        let x = h.random() * 320.;
        let y = h.random() * 200.;
        // The standalone draws its initial phase before the color, including
        // on respawn when the phase is immediately overwritten with zero.
        let mut age = if PACK { 0. } else { h.random() };
        let color = (h.random() * 3.) as usize;
        let lifetime = 0.6 + h.random() * 0.8;
        if PACK && initial {
            age = h.random();
        }
        Self {
            x,
            y,
            age: if initial { age } else { 0. },
            color,
            lifetime,
        }
    }
}
impl Twinkle {
    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (count, size, step) = if PACK {
            (
                (30. * factor(h, "fxAmount")).round().max(3.),
                14. * factor(h, "fxSize"),
                dt * 0.96 * factor(h, "fxSpeed"),
            )
        } else {
            (
                h.num("density").round(),
                h.num("starSize"),
                dt * h.num("speed") * 0.12,
            )
        };
        background(c, hex(h.text("colorBg")));
        self.stars
            .resize_with(count as usize, || Star::new(h, true));
        let colors = ["color1", "color2", "color3"].map(|k| hex(h.text(k)));
        for star in &mut self.stars {
            star.age += step / star.lifetime;
            if star.age >= 1. {
                *star = Star::new(h, false);
                continue;
            }
            let intensity = (star.age * std::f64::consts::PI).sin();
            let a = intensity * intensity;
            let mut radius = size * (0.4 + 0.6 * intensity);
            if PACK {
                radius = radius.max(1.);
            }
            let col = colors[star.color];
            let g = radial(
                star.x,
                star.y,
                0.,
                star.x,
                star.y,
                radius,
                &[
                    (0., &css(col, a)),
                    (0.3, &css(col, a * 0.4)),
                    (1., &css(col, 0.)),
                ],
            );
            c.begin();
            c.arc(star.x, star.y, radius, 0., TURN);
            c.fill(&g);
        }
    }
}
