// Rust port of https://github.com/LedFx/LedFx at db4b144a5b833207e5330e427ea190d9918b0ab4.
// LedFx contributors, GPL-3.0; see LICENSE.upstream.
// ledfx/effects/texter2d.py and utils/{pose,words}.py. The six word motion
// modes use native 3x6 glyph masks in place of Pillow/TrueType on the 22x6 grid.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "ledfx:texter2d",
    name: "Texter2D",
    source: "LedFx",
    sha256: Some("82c00baa1ffcee8e15ed6a37b2aead5e08da5b849a27fe8a5639e2bbd4eb42b3"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new(
            "mode",
            "0 Scroll · 1 Spokes · 2 Carousel · 3 Wave · 4 Pulse · 5 Fade",
            "number",
            0,
            5,
            0,
        ),
        Parameter::new("speed", "Scroll speed (%)", "number", 0, 300, 100),
        Parameter::new("right", "Scroll to right", "boolean", 0, 1, 0),
        Parameter::new("duration", "Time per word (×0.1 s)", "number", 0, 50, 25),
        Parameter::new("scale", "Text height (%)", "number", 10, 150, 100),
        Parameter::new(
            "option",
            "Bass speed / alternating spokes",
            "boolean",
            0,
            1,
            0,
        ),
        Parameter::new("alpha", "Dim with sound", "boolean", 0, 1, 0),
        Parameter::new("multiplier", "Reactivity (%)", "number", 0, 1000, 100),
        Parameter::new("decay", "Impulse decay (%)", "number", 1, 30, 10),
        Parameter::new("red", "Red", "number", 0, 255, 255),
        Parameter::new("green", "Green", "number", 0, 255, 255),
        Parameter::new("blue", "Blue", "number", 0, 255, 255),
        Parameter::new("text", "Message", "text", 0, 0, 0),
    ],
    create: || Box::<Texter>::default(),
};
use crate::compiled::text::{ascii, dot};

struct Word {
    text: Vec<u8>,
    width: f64,
    x: f64,
    y: f64,
    angle: f64,
    size: f64,
    alpha: f64,
    life: f64,
    velocity: f64,
    place: f64,
    depth: f64,
}
impl Word {
    fn fit(&self) -> f64 {
        (2. / self.width).min(1.)
    }

    fn sample(&self, x: f64, y: f64) -> f64 {
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let (sx, sy) = (x.fract().rem_euclid(1.), y.fract().rem_euclid(1.));
        let row = |k| {
            f64::from(dot(&self.text, i, k)) * (1. - sx) + f64::from(dot(&self.text, i + 1, k)) * sx
        };
        row(j) * (1. - sy) + row(j + 1) * sy
    }

    fn draw(&self, image: &mut [Color; 132], color: Color, scale: f64) {
        if self.alpha <= 0. || self.life <= 0. {
            return;
        }
        let width = (self.text.len() * 4 - 1) as f64;
        let (sin, cos) = (TAU * self.angle).sin_cos();
        let w = width * cos.abs() + 6. * sin.abs();
        let h = width * sin.abs() + 6. * cos.abs();
        let dst_w = (w * self.size * scale).round_ties_even().max(1.);
        let dst_h = (h * self.size * scale).round_ties_even().max(1.);
        let left = ((self.x + 1.) * 11. - dst_w / 2.).round();
        let top = ((self.y + 1.) * 3. - dst_h / 2.).round();
        for row in (top as i32).max(0)..((top + dst_h) as i32).min(6) {
            for col in (left as i32).max(0)..((left + dst_w) as i32).min(22) {
                let x = ((col as f64 - left + 0.5) / dst_w - 0.5) * w;
                let y = ((row as f64 - top + 0.5) / dst_h - 0.5) * h;
                let a = self.sample(
                    cos * x - sin * y + (width - 1.) / 2.,
                    sin * x + cos * y + 2.5,
                );
                let alpha = (a * self.alpha * 255.) as u32;
                let pixel = &mut image[(row * 22 + col) as usize];
                for (v, c) in pixel.iter_mut().zip(color) {
                    *v = ((u32::from(c) * alpha + u32::from(*v) * (255 - alpha) + 127) / 255) as u8;
                }
            }
        }
    }
}

struct Texter {
    words: Vec<Word>,
    message: String,
    image: [Color; 132],
    last: Option<f64>,
    mode: usize,
    speed: f64,
    right: bool,
    duration: f64,
    scale: f64,
    option: bool,
    alpha: bool,
    multiplier: f64,
    decay: f64,
    color: Color,
    seed: u32,
    audio: State,
    impulse: [f64; 3],
    focus: f64,
    index: usize,
    spin: f64,
    radius: f64,
    peak: f64,
    since: f64,
    scroll: f64,
    total: f64,
    order: Vec<usize>,
}
impl Default for Texter {
    fn default() -> Self {
        Self {
            words: Vec::new(),
            message: String::new(),
            image: [[0; 3]; 132],
            last: None,
            mode: 0,
            speed: 1.,
            right: false,
            duration: 2.5,
            scale: 1.,
            option: false,
            alpha: false,
            multiplier: 1.,
            decay: 0.1,
            color: [255; 3],
            seed: 1,
            audio: State::default(),
            impulse: [0.; 3],
            focus: 0.,
            index: 0,
            spin: 0.,
            radius: 0.5,
            peak: 0.,
            since: 0.,
            scroll: 0.,
            total: 0.,
            order: Vec::new(),
        }
    }
}
impl Texter {
    fn init(&mut self) {
        let message = if self.message.trim().is_empty() {
            "Your text here"
        } else {
            &self.message
        };
        let space = 4. * self.scale / 11.;
        self.words = message
            .split_whitespace()
            .enumerate()
            .map(|(i, part)| {
                let text: Vec<_> = part.chars().map(ascii).collect();
                let width = (text.len() * 4 - 1) as f64 * self.scale / 11.;
                Word {
                    text,
                    width,
                    x: 0.,
                    y: 0.,
                    angle: if self.mode == 1 {
                        rand(self.seed as f64 + i as f64)
                    } else {
                        0.
                    },
                    size: 1.,
                    alpha: 1.,
                    life: 10.,
                    velocity: 0.2,
                    place: 0.,
                    depth: 0.,
                }
            })
            .collect();
        let n = self.words.len();
        self.order = (0..n).collect();
        self.total = self.words.iter().map(|w| w.width + space).sum::<f64>() - space;
        let mut around = 0.;
        for (i, w) in self.words.iter_mut().enumerate() {
            let room = w.width * w.fit() + space;
            w.place = around + room / 2.;
            around += room;
            if self.mode == 3 {
                w.x = -1. + (i + 3) as f64 * 2. / (n + 5) as f64;
                w.y = w.x;
            }
        }
        let first = self.words[0].place;
        for w in &mut self.words {
            w.place = (w.place - first) / around * TAU;
        }
        self.radius = (around / TAU).max(0.5);
        self.focus = 0.;
        self.index = 0;
        self.scroll = 0.;
        self.last = None;
    }
    fn swell(&mut self, loud: f64, dt: f64) -> f64 {
        self.since += dt;
        let left = self.peak * (1. - (self.since / 0.6).min(1.).powi(2));
        if loud < left {
            return left;
        }
        self.peak = loud;
        self.since = 0.;
        loud
    }

    fn move_words(&mut self, dt: f64) {
        let n = self.words.len();
        let bass = self.impulse[0] * self.multiplier;
        let alpha = self.alpha;
        let brightness = |v: f64| if alpha { (0.1 + v).min(1.) } else { 1. };
        let boost = if self.option { 1. + bass } else { 1. };
        let changed = ((self.focus - 0.6) / 0.4).max(0.);
        let mut turn = (self.duration / boost).max(0.5);
        let mut left = 0.;
        let mut rotation = 0.;
        let mut swell = 0.;
        match self.mode {
            0 => {
                if self.scroll > self.total + 2. {
                    self.scroll = 0.;
                }
                self.scroll += self.speed * dt * boost;
                left = if self.speed == 0. {
                    -self.total / 2.
                } else if self.right {
                    -1. - self.total + self.scroll
                } else {
                    1. - self.scroll
                };
            }
            1 => {
                self.spin = (self.spin + bass * 0.01 * dt * 62.) % TAU;
                turn = self.duration.max(0.05);
            }
            2 => {
                turn = turn.max(1.);
                let here = self.words[self.index].place;
                let there = self.words.get(self.index + 1).map_or(TAU, |w| w.place);
                rotation = here + (there - here) * changed * changed * (3. - 2. * changed);
            }
            4 => swell = self.swell(bass.min(1.), dt),
            _ => {}
        }
        for (i, w) in self.words.iter_mut().enumerate() {
            let split = (n - 1) / 2;
            let (a, b, t) = if i < split {
                (0, 1, i as f64 / split as f64)
            } else {
                (1, 2, (i - split) as f64 / (n - 1 - split).max(1) as f64)
            };
            let power =
                (self.impulse[a] + (self.impulse[b] - self.impulse[a]) * t) * self.multiplier;
            match self.mode {
                0 => {
                    w.x = left + w.width / 2.;
                    left += w.width + 4. * self.scale / 11.;
                    w.alpha = brightness(bass);
                }
                1 => {
                    let sign = if self.option && i % 2 == 0 { -1. } else { 1. };
                    let loud = self.impulse[i % 3] * self.multiplier;
                    let angle = TAU * i as f64 / n as f64 + sign * self.spin;
                    w.x = angle.cos() * (loud + 0.3);
                    w.y = angle.sin() * (loud + 0.3);
                    w.size = loud + 0.3;
                    w.alpha = brightness(loud);
                    let t = if i == self.index {
                        (5. * self.focus.min(1. - self.focus)).min(1.)
                    } else {
                        0.
                    };
                    w.x *= 1. - t;
                    w.y *= 1. - t;
                    w.size += (0.8 + bass / 2. - w.size) * t;
                    w.alpha += (1. - w.alpha) * t;
                    w.angle = (w.angle + sign * loud * dt) * (1. - t);
                }
                2 => {
                    let angle = w.place - rotation;
                    w.depth = (1. + angle.cos()) / 2.;
                    w.x = self.radius * angle.sin();
                    w.y = (w.depth - 1.) / 2.;
                    w.size = w.fit() * (0.3 + 0.7 * w.depth);
                    w.alpha = w.depth + (1. - w.depth) * 0.2 * brightness(power);
                }
                3 => {
                    if w.life <= 0. {
                        w.life = 10.;
                        w.velocity *= -1.;
                    }
                    w.life -= dt;
                    if w.life <= 0. {
                        continue;
                    }
                    let direction = -TAU * i as f64 / n as f64;
                    w.x += w.velocity * direction.cos() * dt;
                    w.y += w.velocity * direction.sin() * dt;
                    w.angle += if i % 2 == 0 { power * dt } else { -power * dt };
                    w.size = 0.3 + power;
                    w.alpha = brightness(power);
                }
                4 => {
                    w.life = f64::from(i == self.index);
                    w.size = w.fit() * (0.5 + 0.5 * swell);
                    w.alpha = brightness(swell);
                }
                _ => {
                    w.size = w.fit();
                    w.alpha = brightness(bass)
                        * if n == 1 {
                            (1. - 2. * changed).abs()
                        } else if i == self.index {
                            1. - changed
                        } else if i == (self.index + 1) % n {
                            changed
                        } else {
                            0.
                        };
                }
            }
            w.angle = (w.angle + 1.).rem_euclid(2.) - 1.;
        }
        if matches!(self.mode, 1 | 2 | 4 | 5) {
            self.focus += dt / turn;
            if self.focus >= 1. {
                self.focus %= 1.;
                self.index = (self.index + 1) % n;
            }
            if self.mode == 2 {
                self.order
                    .sort_by(|&a, &b| self.words[a].depth.total_cmp(&self.words[b].depth));
            } else {
                self.order.clear();
                self.order.extend((0..n).filter(|&i| i != self.index));
                self.order.push(self.index);
            }
        }
    }
}
impl Effect for Texter {
    fn set_text(&mut self, text: &str) {
        self.message = text.to_owned();
        self.words.clear();
    }
    fn configure_pattern(&mut self, p: &[f64], seed: Option<u32>) {
        self.mode = p[0] as usize;
        self.speed = p[1] / 100.;
        self.right = p[2] != 0.;
        self.duration = p[3] / 10.;
        self.scale = (6. * p[4] / 100.).round_ties_even().max(1.) / 6.;
        self.option = p[5] != 0.;
        self.alpha = p[6] != 0.;
        self.multiplier = p[7] / 100.;
        self.decay = p[8] / 100.;
        self.color = [p[9] as u8, p[10] as u8, p[11] as u8];
        self.seed = seed.unwrap_or(1);
        self.words.clear();
    }
    fn update(&mut self, ctx: &Context) {
        if self.words.is_empty() {
            self.init();
        }
        let dt = self
            .last
            .replace(ctx.now_ms)
            .map_or(0., |last| ((ctx.now_ms - last) * 0.001).clamp(0., 0.2));
        self.audio.update(ctx, true);
        for (v, input) in
            self.impulse
                .iter_mut()
                .zip([self.audio.bass, self.audio.mid, self.audio.high])
        {
            *v += (input - *v) * if input > *v { 0.99 } else { self.decay };
        }
        self.move_words(dt);
        self.image.fill([0; 3]);
        for &idx in &self.order {
            self.words[idx].draw(&mut self.image, self.color, self.scale);
        }
    }
    fn render(&self, point: Point) -> Color {
        self.image[point.i as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn step(fx: &mut Texter, ms: f64) {
        fx.update(&Context {
            now_ms: ms,
            clock: [0; 2],
            audio: &serde_json::Value::Null,
        });
    }
    #[test]
    fn side_scroll_travels_half_a_screen_per_second() {
        let mut fx = Texter::default();
        fx.set_text("AA BB");
        step(&mut fx, 0.);
        assert!(fx.image.iter().all(|&rgb| rgb == [0; 3]));
        for i in 1..=5 {
            step(&mut fx, i as f64 * 200.);
        }
        assert_ne!(fx.image[12], [0; 3]);
        assert_eq!(fx.image[11], [0; 3]);
    }
    #[test]
    fn zero_speed_places_the_sentence_at_center() {
        let mut fx = Texter::default();
        fx.speed = 0.;
        fx.set_text("T");
        step(&mut fx, 0.);
        assert_ne!(fx.image[11], [0; 3]);
        assert_eq!(fx.image[13], [0; 3]);
    }
    #[test]
    fn pulse_holds_a_peak_then_shrinks_quadratically() {
        let mut fx = Texter::default();
        assert_eq!(fx.swell(1., 0.), 1.);
        assert_eq!(fx.swell(0., 0.3), 0.75);
        assert_eq!(fx.swell(0., 0.3), 0.);
    }
    #[test]
    fn single_word_fade_goes_dark_at_mid_transition() {
        let mut fx = Texter::default();
        fx.mode = 5;
        fx.set_text("HI");
        step(&mut fx, 0.);
        assert!(fx.image.iter().any(|&rgb| rgb != [0; 3]));
        fx.focus = 0.8;
        step(&mut fx, 10.);
        assert!(fx.image.iter().all(|&rgb| rgb == [0; 3]));
    }
}
