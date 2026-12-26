use std::f64::consts::TAU;

#[derive(Default)]
struct Kernel {
    planets: Vec<Planet>,
    stars: Vec<Star>,
    ripples: Vec<Ripple>,
    sun: Tone,
    pulse: f64,
    last: f64,
    cooldown: f64,
    flash: f64,
}

struct Planet {
    distance: f64,
    speed: f64,
    radius: f64,
    color: String,
    angle: f64,
}

struct Star {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    tail: std::collections::VecDeque<(f64, f64)>,
}

struct Ripple {
    x: f64,
    y: f64,
    radius: f64,
    speed: f64,
    limit: f64,
    color: Tone,
    trail: bool,
}

#[derive(Default, Clone, Copy)]
struct Tone(f64, f64, f64);

impl Tone {
    fn parse(color: &str) -> Self {
        let [r, g, b] = hex(color).map(|c| c / 255.0);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let l = (max + min) / 2.0;
        if max == min {
            return Self(0.0, 0.0, (l * 100.0).round());
        }
        let s = delta / if l > 0.5 { 2.0 - max - min } else { max + min };
        let h = if max == r {
            (g - b) / delta + if g < b { 6.0 } else { 0.0 }
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        Self((h * 60.0).round(), (s * 100.0).round(), (l * 100.0).round())
    }

    fn mix(self, other: Self, t: f64) -> Self {
        let mut delta = other.0 - self.0;
        if delta > 180.0 {
            delta -= 360.0;
        } else if delta < -180.0 {
            delta += 360.0;
        }
        Self(
            self.0 + delta * t,
            self.1 + (other.1 - self.1) * t,
            self.2 + (other.2 - self.2) * t,
        )
    }

    fn alpha(self, a: f64) -> String {
        format!("hsla({},{}%,{}%,{a})", self.0, self.1, self.2)
    }
}

impl Star {
    fn spawn(h: &Host) -> Self {
        let (x, y) = if h.random() > 0.5 {
            (
                h.random() * 320.0,
                if h.random() > 0.5 { 0.0 } else { 200.0 },
            )
        } else {
            (
                if h.random() > 0.5 { 0.0 } else { 320.0 },
                h.random() * 200.0,
            )
        };
        let tx = 160.0 + (h.random() - 0.5) * 100.0;
        let ty = 100.0 + (h.random() - 0.5) * 100.0;
        let angle = (ty - y).atan2(tx - x);
        let speed = h.random() * 2.0 + 1.0;
        Self {
            x,
            y,
            dx: angle.cos() * speed,
            dy: angle.sin() * speed,
            tail: Default::default(),
        }
    }
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.sun = Tone(50.0, 95.0, 50.0);
        let count = h.num("numPlanets") as usize;
        let size = h.num("planetSize");
        let colors = [
            (185.0, 55.0),
            (320.0, 60.0),
            (235.0, 60.0),
            (275.0, 58.0),
            (290.0, 60.0),
        ];
        // The first configuration check replaces the initial set of planets.
        for _ in 0..count * 3 {
            h.random();
        }
        for i in 0..count {
            let radius = h.random() * (size / 2.0) + (size - size / 4.0);
            let (hue, light) = colors[(h.random() * colors.len() as f64) as usize];
            self.planets.push(Planet {
                distance: 45.0 + i as f64 * 18.0,
                speed: 0.01 / (i + 1) as f64 * 0.5,
                radius,
                color: hsl(hue, 100.0, light),
                angle: h.random() * TAU,
            });
        }
        self.draw(c, h);
    }

    fn tap(&mut self, _c: &mut Canvas, h: &Host, x: f64, y: f64) {
        if h.flag("keyRippleOn") {
            // The color-change callback is not invoked by the compatibility host.
            self.ripples.push(Ripple {
                x,
                y,
                radius: 0.0,
                speed: h.num("keyRippleSpeed") / 10.0,
                limit: h.num("keyRippleSize"),
                color: Tone::parse("#00ddff"),
                trail: false,
            });
        }
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = if self.last == 0.0 {
            0.0
        } else {
            (h.time - self.last) / 1000.0
        };
        self.last = h.time;
        if self.cooldown > 0.0 {
            self.cooldown -= dt;
        }
        if self.flash > 0.0 {
            self.flash -= dt;
        }
        let active = h.audio().level != 0.0 && h.audio().level > -100.0;
        let level = (h.audio().level + 100.0) / 100.0;
        if active
            && h.flag("shockwaveOn")
            && self.cooldown <= 0.0
            && level >= h.num("shockwaveThreshold") / 100.0
        {
            self.flash = 0.3;
            self.cooldown = h.num("shockwaveCooldown");
            self.ripples.push(Ripple {
                x: 160.0,
                y: 100.0,
                radius: 0.0,
                speed: h.num("shockwaveRippleSpeed") / 10.0,
                limit: 384.0,
                color: Tone::parse(h.text("shockwaveRippleColor")),
                trail: true,
            });
        }
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "#050214");
        if h.random() < h.num("shootingStarFrequency") / 100.0 && self.stars.len() < 5 {
            self.stars.push(Star::spawn(h));
        }
        let star_size = h.num("shootingStarSize");
        for s in self.stars.iter_mut().rev() {
            s.x += s.dx;
            s.y += s.dy;
            s.tail.push_front((s.x, s.y));
            s.tail.truncate(20);
            for (i, &(x, y)) in s.tail.iter().enumerate() {
                c.begin();
                c.arc(x, y, star_size, 0.0, TAU);
                c.fill(&rgba(255.0, 255.0, 255.0, (1.0 - i as f64 / 20.0) * 0.5));
            }
        }
        self.stars
            .retain(|s| (0.0..=320.0).contains(&s.x) && (0.0..=200.0).contains(&s.y));
        let base = h.num("sunSize");
        let quiet = Tone::parse(h.text("minSunColor"));
        let (target, tone, rate) = if active {
            let power = level.powf(50.0);
            let loud = Tone::parse(h.text("maxSunColor"));
            (
                base * (power * h.num("pulseIntensity") / 200.0),
                quiet.mix(loud, power),
                1.0 - h.num("smoothing") / 10.0,
            )
        } else {
            (0.0, quiet, h.num("colorChangeSpeed") / 100.0)
        };
        self.pulse += (target - self.pulse) * rate;
        self.sun = self.sun.mix(tone, rate);
        let radius = base + self.pulse;
        let color = if self.flash > 0.0 {
            Tone::parse(h.text("shockwaveColor"))
        } else {
            self.sun
        };
        let rim = Tone(color.0, color.1, color.2 - 10.0);
        let halo = radial(
            160.0,
            100.0,
            0.0,
            160.0,
            100.0,
            radius * 1.5,
            &[(0.0, &color.alpha(0.8)), (1.0, &rim.alpha(0.0))],
        );
        c.fill_rect(0.0, 0.0, 320.0, 200.0, &halo);
        c.begin();
        c.arc(160.0, 100.0, radius, 0.0, TAU);
        c.fill(&hsl(color.0, color.1, color.2));
        for p in &mut self.planets {
            p.angle += p.speed * h.num("orbitSpeed") * 0.3;
            if h.flag("showOrbits") {
                c.width = 1.0;
                c.begin();
                c.arc(160.0, 100.0, p.distance, 0.0, TAU);
                c.stroke("rgba(255,255,255,0.1)");
            }
            c.begin();
            c.arc(
                160.0 + p.angle.cos() * p.distance,
                100.0 + p.angle.sin() * p.distance,
                p.radius,
                0.0,
                TAU,
            );
            c.fill(&p.color);
        }
        for r in self.ripples.iter_mut().rev() {
            r.radius += r.speed;
            let alpha = 1.0 - r.radius / r.limit;
            c.begin();
            c.arc(r.x, r.y, r.radius, 0.0, TAU);
            if r.trail {
                c.width = (15.0 * alpha).max(1.0);
                c.stroke(&r.color.alpha(alpha * 0.8));
            } else {
                c.fill(&r.color.alpha(alpha));
            }
        }
        self.ripples.retain(|r| r.radius < r.limit);
    }
}
