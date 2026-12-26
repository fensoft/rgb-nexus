#[derive(Default)]
struct Kernel {
    plane: Option<Plane>,
    bombs: Vec<Bomb>,
}
struct Plane {
    x: f64,
    y: f64,
    target: Option<f64>,
}
struct Bomb {
    x: f64,
    y: f64,
    hue: f64,
    alpha: f64,
    life: i32,
}
impl Bomb {
    fn new(h: &Host, x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            hue: if h.flag("rgbomb") {
                0.
            } else {
                h.num("bombColor1")
            },
            alpha: 1.,
            life: 100,
        }
    }
}
impl Light for Kernel {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        if h.flag("rippleTap") {
            self.bombs.push(Bomb::new(h, x, y));
        }
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let bg = h.text("bgColor");
        let speed = h.num("speed");
        c.fill_rect(0., 0., 320., 200., bg);
        let plane = self.plane.get_or_insert_with(|| Plane {
            x: -100.,
            y: h.random() * 20. + 30.,
            target: Some(h.random() * 320.),
        });
        let mut skip = false;
        self.bombs.retain_mut(|bomb| {
            if skip {
                skip = false;
                return true;
            }
            c.begin();
            c.arc(bomb.x, bomb.y, h.num("radius"), 0., std::f64::consts::TAU);
            c.fill(&format!("hsla({},100%,50%,{})", bomb.hue, bomb.alpha));
            if speed > 0. {
                bomb.life -= 1;
                bomb.hue += if h.flag("rgbomb") { 5. } else { 0.75 };
            }
            if bomb.life < 50 {
                bomb.alpha -= 0.1;
            }
            skip = bomb.life <= 0;
            !skip
        });
        // Canvas.js Path2D has no SVG path parser, so the plane's path is empty.
        c.fill_rect(plane.x, plane.y, 1., 1., bg);
        if plane.target.is_some_and(|x| plane.x > x) {
            plane.target = None;
            self.bombs.push(Bomb::new(h, plane.x, plane.y + 50.));
        }
        plane.x += speed / 10.;
        if plane.x > 500. {
            self.plane = None;
        }
    }
}
