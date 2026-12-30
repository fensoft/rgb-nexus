//! PandaFlow Weather. The unavailable remote splash is omitted; local presets
//! are applied at load (Studio replaces an instance when its controls change).
//! The script's spacing and gradient controls are not used by its drop painter.
use super::*;
use std::f64::consts::{FRAC_PI_2, TAU};
pub(super) static INFO: Info = Info {
    key: "82811c34d4bb47184086583c67b21d04f4161bbcce13732d5e391fcc654b5364",
    title: "PandaFlow Weather BETA",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Weather>::default(),
};

type Color = [f64; 3];

#[derive(Default, Clone)]
struct Weather {
    layers: [Vec<Drop>; 3],
    stars: Vec<Star>,
    rings: Vec<(f64, f64)>,
    last_pulse: f64,
    flash: f64,
    echo: Option<f64>,
    star_angles: [f64; 2],
    envelope: f64,
    last: f64,
}

impl Snapshot for Weather {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}

#[derive(Clone)]
struct Drop {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    phase: f64,
    seed: f64,
    spin: f64,
    spin_speed: f64,
    meteor: bool,
}

#[derive(Clone)]
struct Star {
    x: f64,
    y: f64,
    phase: f64,
    age: f64,
}

#[derive(Clone, Copy)]
struct Layer<'a> {
    shape: &'a str,
    color: Color,
    count: f64,
    speed: f64,
    length: f64,
    angle: f64,
    blink: f64,
    meteors: usize,
}

struct Scene<'a> {
    layers: [Layer<'a>; 3],
    cycle: f64,
    low: f64,
    high: f64,
    blink: bool,
    scale: f64,
    width: f64,
    height: f64,
    intensity: f64,
    thickness: f64,
}
const NAMES: [&str; 3] = ["primary", "secondary", "tertiary"];

impl<'a> Scene<'a> {
    fn new(h: &'a Host) -> Self {
        let scale = h.num("objectScale") / 100.;
        let intensity = h.num("presetIntensity") / 100.;
        let width = (320. * scale).round();
        let height = (200. * scale).round();
        let mut scene = Self {
            layers: NAMES.map(|name| {
                let rain = |key: &str| h.num(&format!("{name}Rain{key}"));
                Layer {
                    color: hex(h.text(&format!("{name}Color"))),
                    shape: h.text(&format!("{name}Shape")),
                    count: rain("Count"),
                    speed: rain("Speed"),
                    angle: rain("Angle"),
                    length: rain("Length"),
                    blink: rain("BlinkPeriod") / 100.,
                    meteors: h.num(&format!("{name}MeteorCount")) as usize,
                }
            }),
            cycle: h.num("breathingCycleSec"),
            low: h.num("breathingMin"),
            high: h.num("breathingMax"),
            blink: h.flag("useBlink"),
            width,
            height,
            scale,
            intensity,
            thickness: h.num("influenceWidth") / 100. * ((width + height) / 200.),
        };
        let space = ["Star", "Meteor", "StarShip"];
        // The first two layers' preset counts and speeds scale with intensity;
        // the third, and both Pulsar variants, use fixed base values.
        let (shapes, counts, speeds, lengths, third, cycle, low, high, blink) =
            match h.text("preset") {
                "Storm" => (
                    ["WaterDropletStorm"; 3],
                    [40., 35., 80.],
                    [500., 480., 500.],
                    [22., 18., 8.],
                    "#FFD966",
                    400.,
                    8.,
                    95.,
                    false,
                ),
                "Calm" => (
                    ["Line", "Dot", "Star"],
                    [8., 6., 20.],
                    [120., 100., 120.],
                    [18., 14., 25.],
                    "#B3E5FC",
                    1000.,
                    20.,
                    50.,
                    false,
                ),
                "Waves" => (
                    ["Dot"; 3],
                    [16., 16., 40.],
                    [200., 200., 180.],
                    [20., 20., 15.],
                    "#4DD0E1",
                    800.,
                    scene.low,
                    scene.high,
                    false,
                ),
                "Rain" => (
                    ["WaterDroplet"; 3],
                    [20., 20., 60.],
                    [250., 230., 200.],
                    [16., 14., 12.],
                    "#90CAF9",
                    700.,
                    scene.low,
                    scene.high,
                    false,
                ),
                "Snow" => (
                    ["Snow"; 3],
                    [24., 24., 30.],
                    [80., 70., 80.],
                    [6., 6., 20.],
                    "#FFF8E1",
                    1200.,
                    25.,
                    55.,
                    true,
                ),
                "Sandstorm" => (
                    ["Sand"; 3],
                    [50., 45., 70.],
                    [400., 380., 400.],
                    [15., 12., 10.],
                    "#D7B899",
                    500.,
                    15.,
                    65.,
                    true,
                ),
                "Pulsar" | "Pulsar2" => {
                    scene.layers[0].color = [255.; 3];
                    scene.layers[1].color = hex("#80D8FF");
                    scene.layers[0].angle = 90.;
                    scene.layers[1].angle = 90.;
                    (
                        space,
                        [40., 20., 5.],
                        [500., 300., 700.],
                        [15., 20., 12.],
                        "#FFEB3B",
                        250.,
                        5.,
                        100.,
                        false,
                    )
                }
                "Stars" => (
                    space,
                    [6., 4., 15.],
                    [500., 480., 300.],
                    [12., 10., 8.],
                    "#FFF59D",
                    1500.,
                    5.,
                    20.,
                    true,
                ),
                _ => return scene,
            };
        for (i, l) in scene.layers.iter_mut().enumerate() {
            let factor = if i < 2 && !h.text("preset").starts_with("Pulsar") {
                intensity
            } else {
                1.
            };
            l.shape = shapes[i];
            l.count = (counts[i] * factor).round();
            l.speed = speeds[i] * factor;
            l.length = lengths[i];
        }
        scene.layers[2].color = hex(third);
        scene.cycle = cycle;
        scene.low = low;
        scene.high = high;
        scene.blink = blink;
        scene
    }

    fn color(&self, h: &Host, source: &str, custom: &str) -> Color {
        match h.text(source) {
            "Primary" => self.layers[0].color,
            "Secondary" => self.layers[1].color,
            "Tertiary" => self.layers[2].color,
            "Random" => std::array::from_fn(|_| h.random() * 255.),
            "Custom" => hex(h.text(custom)),
            _ => hex(h.text("themeColor")),
        }
    }

    fn spawn(&self, h: &Host, l: &Layer, meteor: Option<f64>) -> Drop {
        let angle = meteor.unwrap_or(l.angle).to_radians();
        let (vy, vx) = angle.sin_cos();
        let (x, y) = if vx.abs() > vy.abs() {
            (
                if vx > 0. { -10. } else { self.width + 10. },
                h.random() * self.height,
            )
        } else {
            (
                h.random() * self.width,
                if vy > 0. { -10. } else { self.height + 10. },
            )
        };
        let boost = if meteor.is_some() {
            h.num("meteorShowerBoost")
        } else {
            1.
        };
        let speed = l.speed * boost / 1000. * self.scale * self.width * (0.8 + h.random() * 0.4);
        Drop {
            x,
            y,
            vx: vx * speed,
            vy: vy * speed,
            phase: h.random(),
            seed: h.random(),
            spin: 0.,
            spin_speed: (h.random() * 2. - 1.) * 0.8,
            meteor: meteor.is_some(),
        }
    }
}

fn population(count: f64, intensity: f64, max: usize) -> usize {
    let base = if count == 0. { 10. } else { count };
    ((base * (0.5 + 1.5 * intensity.clamp(0., 3.))).round() as usize).min(max)
}

fn visible(h: &Host, x: f64, y: f64, r: f64) -> bool {
    let start = h.points.partition_point(|p| f64::from(p[1]) < y - r);
    h.points[start..]
        .iter()
        .take_while(|p| f64::from(p[1]) <= y + r)
        .any(|p| (f64::from(p[0]) - x).abs() <= r)
}

impl Drop {
    fn paint(&self, c: &mut Canvas, h: &Host, s: &Scene, l: &Layer, now: f64) {
        let shape = if self.meteor { "Meteor" } else { l.shape };
        let len = l.length / 100. * s.height * s.scale;
        let size = len * s.thickness;
        let meteor = h.num("meteorSize") * s.scale;
        let ship = h.num("starShipSize") * s.scale;
        // Skip entire paths if the bounding box misses every LED. Keep all
        // motion and random draws independent of visibility for paused remaps.
        let radius = match shape {
            "Dot" => size * 0.15,
            "Sand" => size * 0.1,
            "Star" => size * 0.4,
            "WaterDroplet" => size,
            "WaterDropletStorm" => 2.5 * size,
            "Meteor" => (meteor * 4.).max(meteor * meteor * 0.033),
            "Snow" => size * s.scale * (1. + size * s.scale * 0.01),
            "StarShip" => ship,
            _ => (len + s.thickness) * s.scale,
        };
        if !visible(h, self.x, self.y, radius + 2.) {
            return;
        }
        let alpha = if s.blink
            && !self.meteor
            && l.blink > 0.
            && (now / l.blink + self.phase) % 1. >= 0.5
        {
            0.35
        } else {
            1.
        };
        let [r, g, b] = l.color;
        let style = rgba(r, g, b, if shape == "Sand" { alpha * 0.7 } else { alpha });
        let angle = self.vy.atan2(self.vx);
        c.save();
        c.begin();
        match shape {
            "Dot" | "Sand" => {
                c.arc(self.x, self.y, radius, 0., TAU);
                c.fill(&style);
            }
            "Star" => {
                c.translate(self.x, self.y);
                c.rotate(angle);
                let d = size * 0.15;
                c.width = (size * 0.05).max(1.);
                c.move_to(0., -d);
                c.line_to(d, 0.);
                c.line_to(0., d);
                c.line_to(-d, 0.);
                c.close();
                c.stroke(&style);
                for _ in 0..4 {
                    c.begin();
                    c.move_to(-size * 0.1, -d);
                    c.line_to(size * 0.1, -d);
                    c.line_to(0., -size * 0.4);
                    c.close();
                    c.fill(&style);
                    c.rotate(FRAC_PI_2);
                }
            }
            "WaterDroplet" | "WaterDropletStorm" => {
                let (a, t, b) = if shape == "WaterDroplet" {
                    (-6., -10., -6.)
                } else {
                    (-5., -25., -4.)
                };
                let (sin, cos) = (angle - FRAC_PI_2).sin_cos();
                let q = size / 10.;
                // Native Canvas path opcode 2 is quadraticCurveTo.
                canvas::draw(
                    &c.surface,
                    None,
                    0,
                    &[0., 0., 0., 2., -3., a, 0., t, 2., 3., b, 0., 0.],
                    &style,
                    1.,
                    0.,
                    "source-over",
                    &[q * cos, q * sin, -q * sin, q * cos, self.x, self.y].map(|x| x as f32),
                );
            }
            "Snow" => {
                let len = size * s.scale;
                c.translate(self.x, self.y);
                c.rotate(angle + ((h.time / 1000. + self.phase) * 8.).sin() * 0.2);
                c.scale(len / 10., len / 10.);
                c.move_to(0., -5.);
                c.line_to(0., 5.);
                c.move_to(-3., -2.);
                c.line_to(3., 2.);
                c.move_to(-3., 2.);
                c.line_to(3., -2.);
                c.width = (len * 0.12).max(1.);
                c.stroke(&style);
            }
            "StarShip" => {
                c.translate(self.x, self.y);
                c.rotate(angle + FRAC_PI_2);
                c.scale(ship / 10., ship / 10.);
                c.move_to(0., -5.);
                c.line_to(4., 4.);
                for i in 1..=7 {
                    let t = -(i as f64) * FRAC_PI_2 * 2. / 7.;
                    c.line_to(4. * t.cos(), 4. + 4. * t.sin());
                }
                c.close();
                c.fill(&style);
            }
            "Meteor" => {
                c.translate(self.x, self.y);
                c.rotate(angle);
                c.width = (meteor * 0.33).max(1.);
                c.move_to(-meteor * 3.75, 0.);
                c.line_to(-meteor * 0.25, 0.);
                c.stroke(&linear(
                    -meteor * 3.75,
                    0.,
                    0.,
                    0.,
                    &[(0., &rgba(r, g, b, 0.)), (1., &style)],
                ));
                c.begin();
                c.rotate(self.spin);
                c.scale(meteor / 10., meteor / 10.);
                let mut seed = ((self.seed + h.num("globalSeed")) * 1e9).floor();
                let mut rnd = || {
                    seed = (1664525. * seed + 1013904223.) % 4294967296.;
                    seed / 4294967296.
                };
                let n = 6 + (rnd() * 2.).floor() as usize;
                let base = meteor * (0.26 + 0.02 * rnd());
                for i in 0..n {
                    let a = self.spin + i as f64 / n as f64 * TAU;
                    let radius = base * (0.9 + 0.2 * rnd());
                    let (x, y) = (radius * a.cos(), radius * a.sin());
                    if i == 0 {
                        c.move_to(x, y);
                    } else {
                        c.line_to(x, y);
                    }
                }
                c.close();
                c.fill(&style);
            }
            _ => {
                let half = len * s.scale / 2.;
                let (dx, dy) = (angle.cos() * half, angle.sin() * half);
                c.width = (s.thickness * s.scale).round().max(1.);
                c.move_to(self.x - dx, self.y - dy);
                c.line_to(self.x + dx, self.y + dy);
                c.stroke(&style);
            }
        }
        c.restore();
    }
}

#[derive(Default)]
struct Wind {
    overlay: f64,
    drift: Option<(f64, f64)>,
    shower: bool,
}

impl Weather {
    fn behavior(&mut self, h: &Host, s: &mut Scene, now: f64, dt: f64) -> Wind {
        let mut wind = Wind::default();
        let k = s.intensity;
        let chance = |name: &str| h.random() < h.num(name) * k / 10000.;
        let sign = || if h.random() < 0.5 { -1. } else { 1. };
        let [a, b, d] = &mut s.layers;
        match h.text("preset") {
            "Storm" => {
                let gust = ((now * 1.7).sin() + (now * 2.3 + 1.1).sin()) * 3. * (1. + k);
                a.angle += gust;
                b.angle -= gust * 0.7;
                if self.echo.is_some_and(|t| t <= now) {
                    self.flash = 0.15 * k;
                    self.echo = None;
                }
                self.flash = (self.flash - dt).max(0.);
                if self.flash == 0. && chance("stormLightningChance") {
                    self.flash = 0.20 + h.random() * 0.15 * k;
                    if h.random() < 0.2 {
                        self.echo = Some(now + 0.15);
                    }
                }
                wind.overlay = (self.flash / 0.35).min(1.);
                if chance("stormMicroGustChance") {
                    a.angle += sign() * 10. * k;
                    b.angle += sign() * 7. * k;
                }
            }
            "Calm" | "Rain" | "Snow" | "Waves" => {
                let (angle, freq, amount) = match h.text("preset") {
                    "Waves" => (60., 0.8, 20.),
                    "Snow" => {
                        let x = 0.05 * ((now * 0.7).sin() + 0.5 * (now * 1.1 + 2.1).sin()) * k;
                        wind.drift = Some((x, 0.25 * (1. + k)));
                        (90., 0.6, 10.)
                    }
                    "Calm" => (90., 0.3, 5.),
                    _ => (90., 1.2, 5.),
                };
                a.angle = angle + (now * freq).sin() * amount * k;
                b.angle = 180. - a.angle;
            }
            "Sandstorm" => {
                let gust = (now * 1.3).sin() * 8. * (1. + k);
                a.angle = 15. + gust;
                b.angle = 165. - gust;
                let p = now * 5.;
                let haze =
                    0.6 * p.sin() + 0.4 * (p * 0.53 + 1.7).sin() + 0.3 * (p * 0.37 + 0.3).sin();
                wind.overlay = (0.08 + 0.07 * haze * k).clamp(0., 0.3);
                if chance("sandstormGustBurstChance") {
                    for l in [a, b, d] {
                        l.angle += sign() * 15. * k;
                    }
                }
            }
            "Pulsar" | "Pulsar2" => {
                let period = s.cycle / 100.;
                if (now % period) / period < 0.05 && now - self.last_pulse > period * 0.5 {
                    self.last_pulse = now;
                    let (count, delay) = if h.text("preset") == "Pulsar" {
                        ((k * 2.).ceil() as usize, 0.15)
                    } else {
                        (2 + (h.random() * 2. * k).floor() as usize, 0.2)
                    };
                    self.rings
                        .extend((0..count).map(|i| (now + i as f64 * delay, 0.)));
                }
            }
            "Stars" => {
                self.star_angles[0] += 5. * k * ((now * 0.2).sin() + 0.5 * (now * 0.37).sin()) * dt;
                self.star_angles[1] +=
                    5. * k * ((now * 0.17 + 1.1).sin() + 0.5 * (now * 0.29 + 0.7).sin()) * dt;
                a.angle = self.star_angles[0];
                b.angle = self.star_angles[1];
                wind.shower = chance("starsMeteorShowerChance");
            }
            _ => {}
        }
        wind
    }

    fn particles(&mut self, h: &Host, s: &Scene, wind: &Wind, dt: f64) {
        let max = h.num("maxDrops") as usize;
        // The source updates motion twice: before painting the background and
        // again after topping up each population. New drops only move once.
        for pass in 0..2 {
            for (drops, l) in self.layers.iter_mut().zip(&s.layers) {
                drops.truncate(max);
                if pass == 1 {
                    let n = population(l.count, s.intensity, max);
                    drops.truncate(n);
                    while drops.len() < n {
                        drops.push(s.spawn(h, l, None));
                    }
                }
            }
            if wind.shower {
                let base = h.random() * 360.;
                for (drops, l) in self.layers.iter_mut().zip(&s.layers) {
                    for _ in 0..l.meteors {
                        let angle = base + (h.random() * 2. - 1.) * 5.;
                        drops.push(s.spawn(h, l, Some(angle)));
                    }
                }
            }
            let margin = 100. * s.scale;
            for drops in &mut self.layers {
                drops.retain_mut(|d| {
                    if let Some((x, jitter)) = wind.drift {
                        d.vx +=
                            x * s.width * dt * s.scale + jitter * (h.random() - 0.5) * dt * 100.;
                    }
                    d.x += d.vx * dt;
                    d.y += d.vy * dt;
                    d.spin += d.spin_speed * dt;
                    d.x >= -margin
                        && d.x <= s.width + margin
                        && d.y >= -margin
                        && d.y <= s.height + margin
                });
            }
        }
    }

    fn extras(&mut self, c: &mut Canvas, h: &Host, s: &Scene, now: f64, dt: f64) {
        let [r, g, b] = s.layers[0].color;
        self.rings.retain_mut(|(start, age)| {
            if now < *start {
                return true;
            }
            *age += dt;
            if *age >= 1. {
                return false;
            }
            c.width = (0.015 * (s.width + s.height)).round().max(1.);
            c.begin();
            c.arc(
                s.width / 2.,
                s.height / 2.,
                (0.02 + *age * 0.4) * s.width,
                0.,
                TAU,
            );
            c.stroke(&rgba(r, g, b, 1. - *age));
            true
        });
        for star in &mut self.stars {
            star.age += dt;
            star.phase = (star.phase + dt * 0.5) % 1.;
            if star.age >= h.num("staticStarLifespan") {
                star.x = h.random() * s.width;
                star.y = h.random() * s.height;
                star.phase = h.random();
                star.age = 0.;
            }
        }
        let radius = h.num("staticStarSize");
        for star in &self.stars {
            let [r, g, b] = s.color(h, "staticStarColorSource", "staticStarCustomColor");
            if visible(h, star.x, star.y, radius + 2.) {
                c.begin();
                c.arc(star.x, star.y, radius, 0., TAU);
                c.fill(&rgba(r, g, b, 0.5 + 0.5 * (TAU * star.phase).sin()));
            }
        }
    }

    fn breath(&mut self, h: &Host, s: &Scene, now: f64, dt: f64) -> f64 {
        let period = s.cycle / 100.;
        let phase = 0.5 - 0.5 * (TAU * (now % period) / period).cos();
        let low = if s.low == 0. { 15. } else { s.low };
        let high = if s.high == 0. { 80. } else { s.high };
        let base = (low + (high - low) * phase.powf(1. / 2.2)) / 100.;
        if !h.flag("audioReactive") {
            return base;
        }
        // Both source choices use Studio's selected audio bus, not a second
        // capture session. Convert the host's dB level to normalized RMS.
        let level = 10f64.powf(h.audio().level / 20.) * h.num("audioSensitivity");
        let floor = h.num("audioFloor");
        let span = h.num("audioCeiling") - floor;
        let target = if span <= 0. {
            0.
        } else {
            ((level - floor) / span).clamp(0., 1.)
        };
        let time = h.num(if target > self.envelope {
            "audioAttackMs"
        } else {
            "audioReleaseMs"
        });
        self.envelope = target + (self.envelope - target) * (-dt * 1000. / time).exp();
        let audio = (s.low + (s.high - s.low) * self.envelope) / 100.;
        base + (audio - base) * h.num("audioMix") / 100.
    }
}

impl Light for Weather {
    fn supports(&self, v: &Value) -> bool {
        v["usePicture"] != true
    }
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.last = h.now / 1000.;
        self.star_angles = [45., 225.];
        if h.text("preset") == "Stars" {
            let scene = Scene::new(h);
            self.stars = (0..h.num("staticStarCount") as usize)
                .map(|_| Star {
                    x: h.random() * scene.width,
                    y: h.random() * scene.height,
                    phase: h.random(),
                    age: h.random() * h.num("staticStarLifespan"),
                })
                .collect();
        } else if h.text("preset").starts_with("Pulsar") {
            self.last_pulse = self.last;
            self.rings.push((self.last, 0.));
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let now = h.now / 1000.;
        let dt = (now - self.last).clamp(0., 0.05);
        self.last = now;
        let mut scene = Scene::new(h);
        let base = scene.color(h, "breathingColorSource", "breathingCustomColor");
        let f = self.breath(h, &scene, now, dt);
        let wind = self.behavior(h, &mut scene, now, dt);
        let bg = std::array::from_fn(|i| {
            ((1. - wind.overlay) * base[i] * f + wind.overlay * [255., 240., 200.][i]).round() as u8
        });
        for &[x, y] in h.points {
            let (x, y) = (f64::from(x), f64::from(y));
            c.put(
                x,
                y,
                if x < scene.width && y < scene.height {
                    bg
                } else {
                    [0; 3]
                },
            );
        }
        self.extras(c, h, &scene, now, dt);
        self.particles(h, &scene, &wind, dt);
        for (drops, l) in self.layers.iter().zip(&scene.layers) {
            for d in drops {
                d.paint(c, h, &scene, l, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn population_matches_script_caps_and_zero_fallback() {
        assert_eq!(population(0., 1., 500), 20);
        assert_eq!(population(60., 9.99, 999), 300);
        assert_eq!(population(80., 3., 50), 50);
    }
    #[test]
    fn switchable_audio_does_not_open_capture_for_plain_weather() {
        let mut v = serde_json::json!({"breathingCycleSec":200,"breathingMin":15,"breathingMax":95,"audioAttackMs":30,"audioReleaseMs":180,"audioSensitivity":100,"audioFloor":5,"audioCeiling":35,"audioMix":100});
        for enabled in [false, true] {
            v["audioReactive"] = Value::Bool(enabled);
            let host = Host {
                values: &v,
                points: &[],
                seed: &Cell::new(1),
                time: 0.,
                now: 0.,
                hour: 0.,
                minute: 0.,
                second: 0.,
                ms: 0.,
                read: &Cell::new(false),
                signal: Signal {
                    freq: [0.; 200],
                    level: -1.,
                    density: 0.,
                },
            };
            let mut weather = Weather::default();
            let f = weather.breath(&host, &Scene::new(&host), 0., 0.05);
            assert_eq!(host.read.get(), enabled);
            if enabled {
                assert!(f > 0.75 && f < 0.95);
            } else {
                assert_eq!(f, 0.15);
            }
        }
    }
}
