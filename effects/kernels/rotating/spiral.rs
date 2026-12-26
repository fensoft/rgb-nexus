#[derive(Default)]
struct Kernel {
    time: f64,
    stars: Vec<Star>,
}
struct Star {
    x: f64,
    y: f64,
    color: String,
    life: u8,
}

impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, _: &Host) {
        self.time = 1.;
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::TAU;
        c.fill_rect(0., 0., 320., 200., h.text("bgColor1"));
        let speed = h.num("speed");
        for star in &mut self.stars {
            c.fill_rect(star.x, star.y, 50., 50., &star.color);
            if speed > 0. {
                star.life -= 1;
            }
        }
        self.stars.retain(|s| s.life > 0);
        if self.stars.len() < 50 {
            let x = h.random() * 320.;
            let y = h.random() * 200.;
            let key = match (h.random() * 3.).round() as u8 {
                1 => "bgColor2",
                2 => "bgColor3",
                _ => "bgColor4",
            };
            self.stars.push(Star {
                x,
                y,
                color: format!("{}CC", h.text(key)),
                life: 50,
            });
        }
        self.time += 25. * (speed / 50.);
        c.width = 5.;
        for (lag, key) in [(0., "color1"), (240., "color2"), (480., "color3")] {
            let phase = (self.time - lag) / (-200. + speed / 10.);
            let mut theta = TAU / 60.;
            c.begin();
            c.move_to(160., 100.);
            while theta < 10. * TAU {
                let (s, k) = (theta + phase).sin_cos();
                c.line_to(160. + theta * k * 10., 100. + theta * s * 10.);
                theta += TAU / 60.;
            }
            c.stroke(h.text(key));
        }
    }
}
