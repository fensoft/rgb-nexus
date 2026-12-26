#[derive(Default)]
struct Kernel {
    hue: f64,
    orbs: Vec<Orb>,
    background: String,
    solid: String,
}
struct Orb {
    x: f64,
    y: f64,
    radius: f64,
    angle: f64,
    delta: f64,
}

fn bearing(x: f64, y: f64) -> f64 {
    let slope = -((100. - y) / (160. - x));
    if slope.is_nan() {
        return 0.;
    }
    if slope == f64::NEG_INFINITY && y < 100. {
        return 90.;
    }
    if slope == f64::INFINITY && y > 100. {
        return 270.;
    }
    let degrees = (slope.atan() * (180. / std::f64::consts::PI)).floor();
    if x < 160. {
        degrees + 180.
    } else if x > 160. && y > 100. {
        degrees + 360.
    } else {
        degrees
    }
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.hue = 1.;
        self.background = if h.flag("trail") {
            let [r, g, b] = hex(h.text("bgColor"));
            rgba(r, g, b, 0.1)
        } else {
            h.text("bgColor").to_owned()
        };
        let [hue, s, l] = channels(h.text("orbColor"));
        self.solid = hsl(hue.rem_euclid(360.).round(), s.round(), l.round());
        let dx = h.num("scale");
        let direction = if h.flag("clockwise") { 1. } else { -1. };
        for i in (0..h.num("orbCount") as usize).rev() {
            let y = 100. + i as f64 * 2.;
            let dy = 100. - y;
            let radius = (dx * dx + dy * dy).sqrt();
            let angle = dy.atan2(dx) + std::f64::consts::FRAC_PI_2;
            let speed = (h.random() * 6. + 5.).trunc() / 1000. * (radius / 750.) + 0.015;
            self.orbs.push(Orb {
                x: 160.,
                y,
                radius,
                angle,
                delta: direction * speed,
            });
        }
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        self.hue = if self.hue > 360. {
            1.
        } else {
            self.hue + (h.num("colorCycleSpeed") / 4.).ceil()
        };
        c.fill_rect(0., 0., 320., 200., &self.background);
        let mode = h.text("colorMode");
        let cycle = hsl(self.hue, 100., 50.);
        let (cx, cy) = (h.num("xPos"), h.num("yPos"));
        let steps = h.num("speed") as usize;
        c.width = h.num("orbSize");
        for orb in self.orbs.iter_mut().rev() {
            for _ in 0..steps {
                let (x, y) = (orb.x, orb.y);
                orb.x = cx + (-orb.angle).sin() * orb.radius;
                orb.y = cy + (-orb.angle).cos() * orb.radius;
                orb.angle += orb.delta;
                c.begin();
                c.move_to(x, y);
                c.line_to(orb.x, orb.y);
                match mode {
                    "Static" => c.stroke(&self.solid),
                    "Color Cycle" => c.stroke(&cycle),
                    _ => c.stroke(&hsl(bearing(x, y), 100., 50.)),
                }
            }
        }
    }
}
