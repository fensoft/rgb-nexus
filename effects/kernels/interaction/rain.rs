#[derive(Default, Clone)]
struct Rain {
    drops: Vec<Drop>,
    ripples: Vec<Splash>,
}
#[derive(Clone)]
struct Drop {
    x: f64,
    y: f64,
    speed: f64,
    hue: f64,
    hit: bool,
}
#[derive(Clone)]
struct Splash {
    x: f64,
    y: f64,
    radius: f64,
    color: Color,
}
impl Drop {
    fn new(h: &Host, reverse: bool, initial: bool) -> Self {
        let initial_y = initial.then(|| h.random() * 200.);
        let x = h.random() * 320.;
        let y = initial_y.unwrap_or_else(|| {
            if reverse {
                200. + h.random() * 60.
            } else {
                -h.random() * 60.
            }
        });
        Self {
            x,
            y,
            speed: 0.6 + h.random() * 0.9,
            hue: h.random(),
            hit: false,
        }
    }
}
impl Rain {
    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let count = (25. * factor(h, "fxAmount")).round().max(1.) as usize;
        let size = 50. * factor(h, "fxSize");
        let speed = factor(h, "fxSpeed");
        let reverse = h.flag("fxOption");
        let dir = if reverse { -1. } else { 1. };
        let [bg, a, b] = ["colorBg", "color1", "color2"].map(|k| hex(h.text(k)));
        background(c, bg);
        self.drops
            .resize_with(count, || Drop::new(h, reverse, true));
        for drop in &mut self.drops {
            let len = size * drop.speed;
            drop.y += dir * (160. * speed) * drop.speed * dt;
            if (!reverse && drop.y - len > 200.) || (reverse && drop.y + len < 0.) {
                *drop = Drop::new(h, reverse, false);
                continue;
            }
            let color = mix(a, b, drop.hue);
            for j in 0..10 {
                let j = f64::from(j);
                let alpha = (1. - j / 10.).powf(1.5);
                let y = drop.y - dir * len * j / 10.;
                let height = len / 10.;
                c.fill_rect(
                    drop.x - 2.5,
                    if reverse { y } else { y - height },
                    5.,
                    height + 1.,
                    &css(color, alpha),
                );
            }
            let g = radial(
                drop.x,
                drop.y,
                0.,
                drop.x,
                drop.y,
                9.,
                &[
                    (0., &css(mix(color, WHITE, 0.5), 1.)),
                    (1., &css(color, 0.)),
                ],
            );
            c.begin();
            c.arc(drop.x, drop.y, 9., 0., TURN);
            c.fill(&g);
            if !drop.hit && ((!reverse && drop.y >= 196.) || (reverse && drop.y <= 4.)) {
                drop.hit = true;
                push_bounded(
                    &mut self.ripples,
                    Splash {
                        x: drop.x,
                        y: if reverse { 3. } else { 197. },
                        radius: 0.,
                        color,
                    },
                    40,
                );
            }
        }
        for splash in self.ripples.iter_mut().rev() {
            splash.radius += 60. * speed * dt;
            let alpha = 1. - splash.radius / 26.;
            if alpha <= 0. {
                continue;
            }
            c.width = 2.5;
            c.begin();
            c.ellipse(
                splash.x,
                splash.y,
                splash.radius,
                splash.radius * 0.5,
                0.,
                0.,
                TURN,
            );
            c.stroke(&css(splash.color, alpha));
        }
        self.ripples.retain(|s| s.radius < 26.);
    }
}
