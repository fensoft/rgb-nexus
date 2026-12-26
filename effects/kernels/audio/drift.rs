type Color = [f64; 3];

fn colors(name: &str) -> [Color; 7] {
    let stops = match name {
        "Goa Neon" => [
            "#08000a", "#b000ff", "#ff0090", "#ffe600", "#00ff9c", "#ff5500", "#00b3ff",
        ],
        "Toxic Forest" => [
            "#000805", "#3c00ff", "#7fff00", "#00ff66", "#d4ff00", "#00ffd0", "#a000ff",
        ],
        "Acid Pop" => [
            "#060006", "#ff00c8", "#ffff00", "#00ffff", "#ff3300", "#66ff00", "#ff00ff",
        ],
        _ => [
            "#05000c", "#6a00ff", "#39ff14", "#ff00e6", "#00f0ff", "#fff200", "#ff6a00",
        ],
    };
    stops.map(hex)
}

fn tint([r, g, b]: Color, alpha: f64) -> String {
    rgba(r.trunc(), g.trunc(), b.trunc(), alpha.clamp(0.0, 1.0))
}

fn glow(c: &mut Canvas, x: f64, y: f64, r: f64, color: Color, alpha: f64) {
    if alpha <= 0.004 || r <= 0.0 {
        return;
    }
    let brush = radial(
        x,
        y,
        0.0,
        x,
        y,
        r,
        &[
            (0.0, &tint(color, alpha)),
            (0.5, &tint(color, alpha * 0.75)),
            (1.0, &tint(color, 0.0)),
        ],
    );
    c.fill_rect(x - r, y - r, r * 2.0, r * 2.0, &brush);
}

fn ease(v: &mut f64, target: f64, rate: f64, dt: f64) {
    *v += (target - *v) * (dt * rate).min(1.0);
}

#[derive(Default)]
struct Detector {
    history: [f64; 3],
    last: f64,
}

impl Detector {
    fn onset(&mut self, time: f64, value: f64, jump: f64, floor: f64, gap: f64) -> bool {
        let minimum = self.history.into_iter().fold(f64::INFINITY, f64::min);
        self.history.rotate_left(1);
        self.history[2] = value;
        if value - minimum > jump && value > floor && time - self.last > gap {
            self.last = time;
            return true;
        }
        false
    }
}

#[derive(Default, Clone, Copy)]
enum Mood {
    #[default]
    Groove,
    Breakdown,
    Buildup,
    Drop,
}

#[derive(Default)]
struct Journey {
    state: Mood,
    since: f64,
    build: f64,
    rising: f64,
    fast: f64,
    slow: f64,
    high_fast: f64,
    high_slow: f64,
}

impl Journey {
    fn advance(&mut self, t: f64, dt: f64, energy: f64, high: f64, quiet: bool) -> f64 {
        use Mood::*;
        ease(&mut self.fast, energy, 3.0, dt);
        ease(&mut self.slow, energy, 0.15, dt);
        ease(&mut self.high_fast, high, 2.0, dt);
        ease(&mut self.high_slow, high, 0.2, dt);
        if self.high_fast > self.high_slow * 1.15 + 0.03 || self.fast > self.slow * 1.2 + 0.03 {
            self.rising += dt;
        } else {
            self.rising = (self.rising - dt * 0.5).max(0.0);
        }
        let age = t - self.since;
        let next = match self.state {
            Groove | Drop if quiet => Some(Breakdown),
            Drop if age > 16.0 => Some(Groove),
            Breakdown if !quiet => Some(if age > 3.0 { Drop } else { Groove }),
            Breakdown if self.rising > 1.2 => Some(Buildup),
            Buildup if !quiet => Some(Drop),
            Buildup if age > 25.0 => Some(Breakdown),
            Buildup => {
                self.build = (self.build + dt / 8.0 * (0.5 + high)).min(1.0);
                None
            }
            _ => None,
        };
        if let Some(state) = next {
            self.state = state;
            self.since = t;
            match state {
                Breakdown => self.rising = 0.0,
                Buildup => self.build = 0.0,
                _ => {}
            }
        }
        match self.state {
            Groove => 0.6,
            Breakdown => 0.15,
            Buildup => 0.2 + 0.4 * self.build,
            Drop => 0.9,
        }
    }
}

struct Mote {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    color: Color,
    age: f64,
    life: f64,
    radius: f64,
}

#[derive(Default)]
struct Kernel {
    last: f64,
    peaks: [f64; 9],
    kick: Detector,
    hat: Detector,
    journey: Journey,
    peak: f64,
    average: f64,
    average_peak: f64,
    phase: f64,
    energy: f64,
    mood: f64,
    bands: [f64; 5],
    breath: f64,
    quiet: f64,
    loud: f64,
    last_mote: f64,
    motes: Vec<Mote>,
    ripples: Vec<(f64, f64)>,
}

impl Kernel {
    fn analyze(&mut self, h: &Host, colors: &[Color], t: f64, dt: f64, react: f64) {
        use std::f64::consts::TAU;
        let sensitivity = h.num("sensitivity");
        let gain = 0.6 + sensitivity * 0.08;
        let bins = h.audio().freq.map(|v| v as i32 as u8 as f64);
        let bands = [
            (0, 6),
            (3, 16),
            (16, 90),
            (90, 200),
            (0, 4),
            (4, 16),
            (16, 45),
            (45, 100),
            (100, 200),
        ];
        let decay = (-dt * 0.12).exp();
        let levels: [f64; 9] = std::array::from_fn(|i| {
            let (lo, hi) = bands[i];
            let raw = bins[lo..hi].iter().sum::<f64>() / (hi - lo) as f64 / 255.0;
            self.peaks[i] = raw.max(self.peaks[i] * decay).max(0.03);
            (raw / self.peaks[i] * gain).min(1.0)
        });
        let average = bins.iter().sum::<f64>() / 200.0;
        let decay = (-dt * 0.05).exp();
        self.peak = average.max(self.peak * decay).max(2.0);
        let level = average / self.peak;
        if self
            .kick
            .onset(t, levels[0], 0.34 - sensitivity * 0.02, 0.45, 0.25)
            && h.num("beatPulse") > 0.0
            && self.ripples.len() < 4
        {
            self.ripples.push((10.0, 1.0));
        }
        let rate = h.num("fireflies") / 10.0;
        if self
            .hat
            .onset(t, levels[3], 0.22 - sensitivity * 0.012, 0.35, 0.08)
            && rate > 0.0
            && self.motes.len() < 12
            && t - self.last_mote >= 0.6
            && h.random() <= rate * 0.35
        {
            self.last_mote = t;
            let angle = h.random() * TAU;
            self.motes.push(Mote {
                x: 20.0 + h.random() * 280.0,
                y: 20.0 + h.random() * 160.0,
                dx: angle.cos() * 6.0,
                dy: angle.sin() * 6.0,
                color: colors[(h.random() * 5.0) as usize],
                age: 0.0,
                life: 2.5 + h.random() * 2.0,
                radius: 7.0 + h.random() * 6.0,
            });
        }
        let energy = levels[..4].iter().sum::<f64>() / 4.0;
        let target = self
            .journey
            .advance(t, dt, energy, levels[3], t - self.kick.last > 1.3);
        ease(&mut self.energy, level * react, 0.5, dt);
        for (band, &value) in self.bands.iter_mut().zip(&levels[4..]) {
            let rate = if value > *band { 6.0 } else { 1.8 };
            ease(band, value, rate, dt);
        }
        ease(&mut self.breath, levels[1], 3.3, dt);
        ease(&mut self.average, level, 2.0, dt);
        self.average_peak = self.average.max(self.average_peak * decay).max(0.1);
        self.quiet = if level < 0.05 { self.quiet + dt } else { 0.0 };
        let loud = if self.quiet > 3.0 {
            1.0
        } else {
            self.average / self.average_peak
        };
        ease(&mut self.loud, loud, 1.2, dt);
        let target = if h.flag("journey") && level >= 0.05 {
            target
        } else {
            0.6
        };
        ease(
            &mut self.mood,
            0.5 + (target - 0.5) * (0.4 + 0.6 * react),
            1.0 / 3.0,
            dt,
        );
    }
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, _h: &Host) {
        self.peaks = [0.05; 9];
        self.peak = 2.0;
        self.kick.last = -99.0;
        self.hat.last = -99.0;
        self.mood = 0.6;
        self.loud = 1.0;
        c.fill_rect(0.0, 0.0, 320.0, 200.0, "#000");
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let t = h.time / 1000.0;
        let dt = (t - self.last).min(0.1);
        self.last = t;
        let react = h.num("reactivity") / 10.0;
        let palette = colors(h.text("palette"));
        let neon = &palette[2..];
        self.analyze(h, neon, t, dt, react);
        c.op = "source-over".into();
        c.alpha = 1.0;
        c.fill_rect(0.0, 0.0, 320.0, 200.0, &tint(palette[0], 1.0));
        c.op = "lighter".into();
        c.alpha = h.num("brightness") / 100.0 * (1.0 - 0.5 * react * (1.0 - self.loud));
        self.phase +=
            dt * (0.015 + h.num("speed") * 0.012) * (0.7 + 0.5 * self.mood + 0.4 * self.energy);
        let phase = self.phase;
        glow(
            c,
            160.0 + (phase * 0.7).sin() * 60.0,
            100.0 + (phase * 0.5).cos() * 30.0,
            240.0,
            palette[1],
            0.3 + 0.15 * (1.0 - self.mood) + 0.1 * self.energy,
        );
        let breathe = 1.0 + 0.2 * react * self.breath;
        for (i, &color) in neon.iter().enumerate() {
            let strength = self.bands[i] * react;
            let i = i as f64;
            let x = 160.0 + (phase * (0.53 + i * 0.11) + i * 1.9).sin() * 320.0 * 0.45;
            let y = 100.0 + (phase * (0.41 + i * 0.13) + i * 2.7).cos() * 200.0 * 0.45;
            let r = (55.0 + 20.0 * (phase * 0.9 + i * 1.3).sin() + 50.0 * strength) * breathe;
            let a = (0.3 + 0.35 * self.mood + 0.8 * strength)
                * (0.8 + 0.2 * (phase * 0.8 + i * 2.1).sin());
            glow(c, x, y, r, color, a);
        }
        let pulse = h.num("beatPulse") / 10.0;
        let color = palette[1].map(|v| v + (255.0 - v) * 0.15);
        let edge = tint(color, 0.0);
        for (r, life) in self.ripples.iter_mut().rev() {
            *r += dt * 130.0;
            *life -= dt / 1.2;
            if *life <= 0.0 {
                continue;
            }
            let center = tint(color, *life * *life * pulse * 0.45);
            let brush = radial(
                160.0,
                100.0,
                (*r - 30.0).max(0.0),
                160.0,
                100.0,
                *r + 30.0,
                &[(0.0, &edge), (0.5, &center), (1.0, &edge)],
            );
            c.fill_rect(0.0, 0.0, 320.0, 200.0, &brush);
        }
        self.ripples.retain(|&(_, life)| life > 0.0);
        for f in self.motes.iter_mut().rev() {
            f.age += dt;
            f.x += f.dx * dt;
            f.y += f.dy * dt;
            let k = (std::f64::consts::PI * (f.age / f.life).clamp(0.0, 1.0)).sin();
            glow(c, f.x, f.y, f.radius * 2.2, f.color, k * k * 0.25);
            glow(c, f.x, f.y, f.radius * 0.7, f.color, k * k * 0.55);
        }
        self.motes.retain(|f| f.age < f.life);
    }
}
