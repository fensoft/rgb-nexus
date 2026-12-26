#[derive(Default)]
struct Sonar {
    angle: f64,
    pings: Vec<Ping>,
}
struct Ping {
    x: f64,
    y: f64,
    angle: f64,
    energy: f64,
    passes: usize,
}

impl Sonar {
    fn tap(&mut self, _: &Host, x: f64, y: f64) {
        let angle = (y - 100.).atan2(x - 160.).rem_euclid(TURN);
        push_bounded(
            &mut self.pings,
            Ping {
                x,
                y,
                angle,
                energy: 0.35,
                passes: 0,
            },
            80,
        );
    }

    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (rate, width, size, fade) = if PACK {
            (
                1.2 * factor(h, "fxSpeed"),
                2. * factor(h, "fxThickness"),
                16. * factor(h, "fxSize"),
                dt * 0.45 / factor(h, "fxDuration"),
            )
        } else {
            (h.num("sweepSpeed") * 0.15, 2., h.num("pingSize"), dt * 0.45)
        };
        let (beam, echo) = (hex(h.text("color1")), hex(h.text("color2")));
        let old = self.angle;
        self.angle = (old + rate * dt).rem_euclid(TURN);
        c.width = 1.;
        for r in (40..=200).step_by(40) {
            c.begin();
            c.arc(160., 100., f64::from(r), 0., TURN);
            c.stroke(&css(beam, 0.12));
        }
        for i in 0..28 {
            let j = f64::from(i);
            c.begin();
            c.move_to(160., 100.);
            c.arc(
                160.,
                100.,
                400.,
                self.angle - 0.9 * (j + 1.) / 28.,
                self.angle - 0.9 * j / 28.,
            );
            c.close();
            c.fill(&css(beam, 0.5 * (1. - j / 28.).powi(2)));
        }
        c.width = width;
        c.begin();
        c.move_to(160., 100.);
        c.line_to(
            160. + self.angle.cos() * 400.,
            100. + self.angle.sin() * 400.,
        );
        c.stroke(&css(beam, 0.9));
        let swept = (self.angle - old).rem_euclid(TURN);
        for p in self.pings.iter_mut().rev() {
            if (p.angle - old).rem_euclid(TURN) <= swept {
                p.passes += 1;
                p.energy = 1.;
            }
            p.energy = (p.energy - fade).max(0.);
            if p.energy < 0.01 || (p.passes >= 2 && p.energy < 0.02) {
                continue;
            }
            glow(
                c,
                p.x,
                p.y,
                size * (0.6 + p.energy * 0.6),
                echo,
                p.energy,
                TURN,
            );
        }
        self.pings.retain(|p| p.passes < 2 || p.energy >= 0.02);
    }
}
