#[derive(Default)]
struct Kernel {
    stars: Vec<Star>,
    particles: Vec<Particle>,
}

struct Star {
    x: f64,
    y: f64,
    radius: f64,
    color: String,
}

struct Particle {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    size: f64,
    life: f64,
    color: String,
    triangle: bool,
}

impl Particle {
    fn spawn(h: &Host) -> Self {
        let size = h.num("shapeSize") * (0.5 + h.random());
        let speed = h.num("shapeSpeed") / 100.0 * (0.8 + h.random() * 0.4);
        let edge = (h.random() * 4.0) as usize;
        let at = h.random();
        let drift = (h.random() - 0.5) * speed;
        let (x, y, dx, dy) = match edge {
            0 => (at * 320.0, -size, drift, speed),
            1 => (320.0 + size, at * 200.0, -speed, drift),
            2 => (at * 320.0, 200.0 + size, drift, -speed),
            _ => (-size, at * 200.0, speed, drift),
        };
        let color = if h.text("palette") == "Custom" {
            let key = ["color1", "color2", "color3"][(h.random() * 3.0) as usize];
            h.text(key).to_owned()
        } else {
            let colors = palette(h.text("palette"));
            let [r, g, b] = colors[(h.random() * colors.len() as f64) as usize];
            rgb(r, g, b)
        };
        let triangle = match h.text("shapeType") {
            "Mixed" => h.random() <= 0.5,
            "Triangles" => true,
            _ => false,
        };
        Self {
            x,
            y,
            dx,
            dy,
            size,
            life: 1.0,
            color,
            triangle,
        }
    }
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        // The initial 100 stars are replaced on the first enabled frame.
        for _ in 0..400 {
            h.random();
        }
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let mut rate = h.num("fireRate");
        if h.flag("soundReactive") {
            let sum = h.audio().freq[50..150]
                .iter()
                .map(|&x| x as i32 as u8 as f64)
                .sum::<f64>();
            rate += sum / 100.0 / 255.0 * h.num("soundResponsiveness");
        }
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "rgba(0,0,0,0.2)");
        if h.flag("enableStarfield") {
            let count = h.num("starCount") as usize;
            if self.stars.len() != count {
                self.stars = (0..count)
                    .map(|_| Star {
                        x: h.random() * 320.0,
                        y: h.random() * 200.0,
                        radius: h.random() * 1.5,
                        color: rgba(255.0, 255.0, 255.0, h.random() * 0.5 + 0.2),
                    })
                    .collect();
            }
            for star in &self.stars {
                c.begin();
                c.arc(star.x, star.y, star.radius, 0.0, std::f64::consts::TAU);
                c.fill(&star.color);
            }
        }
        if h.random() < rate / 100.0 {
            self.particles.push(Particle::spawn(h));
        }
        for p in self.particles.iter_mut().rev() {
            p.x += p.dx;
            p.y += p.dy;
            p.life -= 0.005;
            let half = p.size * 0.5;
            c.save();
            c.alpha = p.life;
            c.width = 2.0;
            c.begin();
            if p.triangle {
                c.translate(p.x, p.y);
                c.rotate(p.dy.atan2(p.dx));
                c.move_to(p.size, 0.0);
                c.line_to(-half, half);
                c.line_to(-half, -half);
                c.close();
            } else {
                c.move_to(p.x - p.dx * half, p.y - p.dy * half);
                c.line_to(p.x + p.dx * half, p.y + p.dy * half);
            }
            c.stroke(&p.color);
            c.restore();
        }
        self.particles.retain(|p| p.life > 0.0);
    }
}
