//! Sparse LED interpretations of the Studio scenes. Evaluate light fields at
//! the requested key centres, not Canvas paths at all 64,000 pixels.
use super::*;
use std::f64::consts::TAU;

pub(super) static NATURE: Info = Info {
    key: "190e5eb4c2ae9dfb92a6b86cb93d61bd43d29483625f7d80f016cd42b54e3db4",
    title: "Nature Studio",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::new(Studio::new(true)),
};

pub(super) static SYNTH: Info = Info {
    key: "424afac407af8a04aed0c43cc30c322d17a028c68575d984e421d636cea34b5c",
    title: "SynthWave Studio",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::new(Studio::new(false)),
};

type Color = [f64; 3];
const WHITE: Color = [255.; 3];
fn unpack(n: u32) -> Color {
    [16, 8, 0].map(|s| ((n >> s) & 255) as f64)
}
fn unit(v: f64) -> f64 {
    v.clamp(0., 1.)
}
fn mix(a: Color, b: Color, t: f64) -> Color {
    std::array::from_fn(|i| a[i] + unit(t) * (b[i] - a[i]))
}
fn add(a: &mut Color, b: Color, t: f64) {
    for (v, c) in a.iter_mut().zip(b) {
        *v += c * t.max(0.);
    }
}
fn hue([r, g, b]: Color, deg: f64) -> Color {
    if deg == 0. {
        return [r, g, b];
    }
    let (s, c) = deg.to_radians().sin_cos();
    let grey = (0.299 * r + 0.587 * g + 0.114 * b) * (1. - c);
    [
        grey + c * r + s * (0.168 * r + 0.330 * g - 0.497 * b),
        grey + c * g + s * (-0.328 * r + 0.035 * g + 0.288 * b),
        grey + c * (b - 0.001 * (r + g)) + s * (1.250 * r - 1.050 * g - 0.203 * b),
    ]
    .map(|v| v.clamp(0., 255.).floor())
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scene {
    Aurora,
    Abyss,
    Grove,
    Sakura,
    Canopy,
    Autumn,
    Magma,
    Monsoon,
    Desert,
    Fungi,
    Geode,
    Pond,
    Grid,
    Highway,
    Portal,
    Skyline,
    Web,
    Glitch,
    Tendrils,
    Reactor,
    Bands,
    Thunder,
    Mandala,
    Kinetic,
    Rain,
    Disc,
    Nebula,
}
use Scene::*;
const GRID: [u32; 4] = [0xff0064, 0x00c8ff, 0xff8200, 0x8c00e6];
const PRESETS: &[(&str, Scene, [u32; 4])] = &[
    (
        "Aurora Borealis (Northern Lights)",
        Aurora,
        [0x00ff9d, 0x00d4ff, 0x7b2cbf, 0x0f0e17],
    ),
    (
        "Bioluminescent Abyssal Deep",
        Abyss,
        [0x00f0ff, 0x0a66ff, 0x8c00ff, 0x020614],
    ),
    (
        "Enchanted Firefly Grove",
        Grove,
        [0xadff2f, 0xffd700, 0x2e8b57, 0x08140c],
    ),
    (
        "Sakura Blossom Drift",
        Sakura,
        [0xffb7c5, 0xff69b4, 0xfff0f5, 0x1c0e18],
    ),
    (
        "Amazonian Rainforest Canopy",
        Canopy,
        [0x32cd32, 0x00fa9a, 0xffd700, 0x06180a],
    ),
    (
        "Autumn Twilight and Falling Leaves",
        Autumn,
        [0xff8c00, 0xd22b2b, 0xffd700, 0x1c0a06],
    ),
    (
        "Volcanic Caldera and Magma Fissures",
        Magma,
        [0xff4500, 0xffd700, 0xb22222, 0x120505],
    ),
    (
        "Tropical Monsoon and Water Ripples",
        Monsoon,
        [0x40e0d0, 0x1e90ff, 0xf0f8ff, 0x04101c],
    ),
    (
        "Celestial Desert Dunes",
        Desert,
        [0xf4a460, 0xdaa520, 0x8a2be2, 0x0e0a16],
    ),
    (
        "Mystic Fungi and Spore Cloud",
        Fungi,
        [0xba55d3, 0x00ffff, 0xff1493, 0x0c0618],
    ),
    (
        "Crystal Geode Cavern",
        Geode,
        [0x9932cc, 0x00ffc8, 0xffffff, 0x0a081a],
    ),
    (
        "Zen Koi Pond and Water Lilies",
        Pond,
        [0xff4500, 0xffffff, 0x228b22, 0x031219],
    ),
    ("Outrun Synthwave", Grid, GRID),
    ("Neon Highway Pursuit", Highway, GRID),
    ("Retro Arcade Portal", Portal, GRID),
    ("Night City Skyline", Skyline, GRID),
    ("Spider-Man Classic", Web, [0xeb0a19, 0x004be6, 0xb4dcff, 0]),
    (
        "Miles Morales (Spider-Verse)",
        Glitch,
        [0xeb001e, 0xffb400, 0x00d2ff, 0],
    ),
    (
        "Venom Symbiote",
        Tendrils,
        [0x8200e6, 0xdc0032, 0xbeb4f0, 0],
    ),
    (
        "Iron Man (Mark 85)",
        Reactor,
        [0xdc0a14, 0xffa000, 0x00dcff, 0],
    ),
    ("Captain America", Bands, [0x003cdc, 0xe60f1e, 0xc8dcf5, 0]),
    (
        "Thor (Asgardian)",
        Thunder,
        [0x006ef0, 0xb4e1ff, 0xffa01e, 0],
    ),
    (
        "Doctor Strange (Mystic Mandala)",
        Mandala,
        [0xff8c00, 0xffd700, 0xd22314, 0],
    ),
    (
        "Black Panther (Wakanda Kinetic)",
        Kinetic,
        [0x9600f0, 0x5a00b4, 0xe6beff, 0],
    ),
    (
        "Matrix Digital Rain",
        Rain,
        [0x00ff64, 0x00b432, 0xdcffdc, 0],
    ),
    ("Tron Cyber Arena", Disc, [0x00f0ff, 0x0064ff, 0xff7800, 0]),
    (
        "Star-Lord Cosmic Nebula",
        Nebula,
        [0xff00a0, 0x00dcff, 0xa028f0, 0],
    ),
];

fn preset(h: &Host, nature: bool) -> (Scene, [u32; 4]) {
    let name = h.text("themePreset");
    let &(_, scene, base) = PRESETS
        .iter()
        .find(|p| p.0 == name)
        .unwrap_or(&PRESETS[if nature { 0 } else { 12 }]);
    (
        scene,
        match h.text("retroPalette") {
            "Miami Hotline" => [0xff0078, 0x00e6e6, 0xffaa14, 0],
            "Sunset Vaporwave" => [0xff3c8c, 0x8c3cff, 0x00dcb4, 0],
            "Cyberpunk 2077" => [0xffd200, 0x00dcc8, 0xff0050, 0],
            _ => base,
        },
    )
}

fn palette(h: &Host, nature: bool, time: f64, base: [u32; 4]) -> [Color; 4] {
    let mode = h.text(if nature {
        "colorPaletteMode"
    } else {
        "retroPalette"
    });
    let (a, b) = (hex(h.text("color1")), hex(h.text("color2")));
    let tint = h.num("colorTint") / 100.;
    let angle = if h.flag("colorCycle") {
        time * h.num("colorCycleSpeed") * 4.
    } else {
        0.
    };
    let saturation = h.num("colorSaturation") / 100.;
    let contrast = if nature {
        h.num("colorContrast") / 100.
    } else {
        1.
    };
    std::array::from_fn(|i| {
        let custom = mix(a, b, i as f64 / 3.);
        let raw = match mode {
            "Solid Color" => a,
            "Custom Dual Gradient" => custom,
            _ => mix(unpack(base[i]), custom, tint),
        };
        let col = hue(raw, angle);
        let grey = 0.299 * col[0] + 0.587 * col[1] + 0.114 * col[2];
        col.map(|v| ((grey + (v - grey) * saturation - 127.5) * contrast + 127.5).clamp(0., 255.))
    })
}

#[derive(Clone)]
struct Studio {
    nature: bool,
    time: f64,
    previous: f64,
    last_kick: f64,
    live: bool,
    bands: [f64; 3],
    taps: Vec<Burst>,
}
impl Snapshot for Studio {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
impl Studio {
    fn new(nature: bool) -> Self {
        Self {
            nature,
            time: 0.,
            previous: 0.,
            last_kick: f64::NEG_INFINITY,
            live: false,
            bands: [0.; 3],
            taps: vec![],
        }
    }

    fn advance(&mut self, h: &Host) -> (bool, bool) {
        let dt = ((h.time - self.previous) / 1000.).clamp(0., 0.1);
        self.previous = h.time;
        let audio = h.flag("audioOn");
        let tempo = if audio && self.live {
            1. + 0.18 * self.bands[0].min(1.)
        } else {
            1.
        };
        self.time += dt * h.num("engineSpeed") / 50. * 0.18 * tempo;
        self.live = false;
        let mut raw = [0.; 3];
        if audio {
            let signal = h.audio();
            let gain = h.num("audioSens") * h.num("volumeBoost") / 225.;
            self.live = signal.freq[..100].iter().sum::<f64>() > 5. || signal.level > 1.;
            raw = [
                &signal.freq[..10],
                &signal.freq[10..45],
                &signal.freq[45..100],
            ]
            .map(|bin| bin.iter().sum::<f64>() * gain / (255. * bin.len() as f64));
            let level = signal.level * gain / 100.;
            if level > raw[0] * 0.4 {
                self.live = true;
                for (band, factor) in raw.iter_mut().zip([1.2, 0.9, 0.7]) {
                    *band = band.max(level * factor);
                }
            } else if !self.live {
                raw = [0.04 + 0.02 * self.time.sin(), 0., 0.];
            }
        }
        let release = 0.08 + h.num("audioDecay") * 0.032;
        for (band, target) in self.bands.iter_mut().zip(raw) {
            let alpha = if !audio {
                0.2
            } else if !self.live {
                release * 0.2
            } else if target > *band {
                0.45
            } else {
                release
            };
            *band += (target - *band) * alpha;
        }
        let kick = self.live
            && h.flag("bassTrigger")
            && (raw[0] > 0.38 || raw[0] - self.bands[0] > 0.11)
            && h.time - self.last_kick > 180.;
        if kick {
            self.last_kick = h.time;
            if h.flag(if self.nature {
                "audioRipple"
            } else {
                "bassRipple"
            }) {
                self.spawn(h, 120. + h.random() * 80., 80. + h.random() * 40.);
            }
        }
        self.taps.retain_mut(|p| {
            p.age += dt * 60.;
            p.age < p.duration * 0.99
        });
        (kick, kick || (raw[0] - 0.3) * 1.8 >= 0.55)
    }

    fn spawn(&mut self, h: &Host, x: f64, y: f64) {
        if !h.flag("tapEnable") {
            return;
        }
        let (scene, base) = preset(h, self.nature);
        let style = match h.text("tapStyle") {
            "Water Ripple" => Water,
            "Firefly Swarm Burst" => Swarm,
            "Sakura Petal Scatter" => Petals,
            "Spore Puff" => Spore,
            "Lightning Strike" => Bolt,
            "Magma Splash" => Splash,
            "Leaf Gust" => Leaves,
            "Crystal Shards" => Shards,
            "Spider Web Blast" => Net,
            "Bio-Electric Sparks" => Sparks,
            "Concussive Shockwave" => Shock,
            "Laser Crossbeams" => Cross,
            "Mystic Tao Mandala" => Seal,
            "Vibranium Pulse" => Pulse,
            _ => match scene {
                Aurora | Grove => Swarm,
                Sakura => Petals,
                Canopy | Autumn => Leaves,
                Magma => Splash,
                Monsoon => Bolt,
                Desert | Geode => Shards,
                Fungi => Spore,
                Web => Net,
                Glitch | Thunder | Nebula => Sparks,
                Tendrils | Reactor | Bands | Disc => Shock,
                Mandala => Seal,
                Kinetic => Pulse,
                Rain => Cross,
                _ => Water,
            },
        };
        let color = match h.text("tapColorMode") {
            "Web White" => WHITE,
            "Electric Cyan" => unpack(0x00f0ff),
            "Crimson Red" => unpack(0xeb1428),
            "Primary Color" => hex(h.text("color1")),
            "Secondary Color" => hex(h.text("color2")),
            "Custom Tap Color" => hex(h.text(if self.nature {
                "tapCustomColor"
            } else {
                "tapColor"
            })),
            "Prismatic Rainbow" | "Rainbow Burst" => {
                hex(&hsl(self.time * 120. + h.random() * 60., 100., 55.))
            }
            _ => unpack(base[(h.random() * 4.) as usize]),
        };
        if self.taps.len() == 20 {
            self.taps.remove(0);
        }
        let speed = h.num("tapSpeed") / 50.;
        self.taps.push(Burst {
            x,
            y,
            style,
            color,
            phase: h.random() * TAU,
            age: 0.,
            duration: (25. + h.num("tapDuration") * 0.7).round(),
            speed: if self.nature {
                (speed * 2.8).max(1.2)
            } else {
                speed * 3.
            },
        });
    }
}
#[derive(Clone, Copy)]
enum Shape {
    Water,
    Swarm,
    Petals,
    Spore,
    Bolt,
    Splash,
    Leaves,
    Shards,
    Net,
    Sparks,
    Shock,
    Cross,
    Seal,
    Pulse,
}
use Shape::*;
#[derive(Clone)]
struct Burst {
    x: f64,
    y: f64,
    style: Shape,
    color: Color,
    age: f64,
    duration: f64,
    speed: f64,
    phase: f64,
}

fn line(d: f64, width: f64) -> f64 {
    unit(1. - d.abs() / width)
}
fn repeat(x: f64, period: f64) -> f64 {
    x - (x / period).round() * period
}
fn hash(x: f64) -> f64 {
    ((x * 127.1 + 311.7).sin() * 43758.5453).rem_euclid(1.)
}
impl Burst {
    fn sample(&self, x: f64, y: f64) -> f64 {
        let (x, y) = (x - self.x, y - self.y);
        let r = 1. + self.age * self.speed;
        let d = x.hypot(y);
        let a = y.atan2(x) - self.phase;
        let ring = line(d - r, 5.);
        let v = match self.style {
            Water => ring + 0.5 * line(d - r * 0.65, 4.),
            Bolt => line(x - 8. * (y * 0.2 + self.age).sin(), 5.) * unit(1. - y.abs() / (r * 4.)),
            Shock => line(d - r, 12.) + line(d, r) * 0.4,
            Cross => line(x.abs().min(y.abs()), 5.) * unit(1. - d / (r * 3.)),
            Pulse => ring + line(d - r * 0.8, 4.) + line(d - r * 0.5, 3.),
            Seal => ring + line(d - r * (0.6 + 0.25 * (a * 6. + self.age * 0.1).cos()), 4.),
            Net | Sparks => {
                let bend = if matches!(self.style, Sparks) {
                    (d * 0.4).sin() * 0.5
                } else {
                    0.
                };
                ring + line((a * 5. + bend).sin() * d, 10.) * unit(r - d)
            }
            other => {
                let (count, drift, fall, reach) = match other {
                    Swarm => (8., 0., 0., 0.8),
                    Spore => (13., 0., -0.4, 0.5),
                    Splash => (9., 0., self.age * 0.02 - 0.5, 0.9),
                    Leaves => (6., 0.7, 0.2, 0.6),
                    Petals => (5., 0.2, 0.3, 0.7),
                    _ => (10., 0., 0., 1.),
                };
                let (u, v) = (x - drift * r, y - fall * r);
                let angle = (v.atan2(u) - self.phase) * count / TAU;
                line(
                    u.hypot(v) - r * (reach + 0.18 * (angle.round() + self.age * 0.2).sin()),
                    8.,
                ) * line(repeat(angle, 1.) * r / count * TAU, 5.)
            }
        };
        (v + line(d, 10.) * line(self.age, 8.)) * (1. - self.age / self.duration)
    }
}

struct Field {
    scene: Scene,
    colors: [Color; 4],
    time: f64,
    density: f64,
    scale: f64,
    energy: f64,
    bloom: f64,
    bass: f64,
    mid: f64,
    high: f64,
    kick: f64,
    detail: bool,
    stars: bool,
    mountains: bool,
    horizon: f64,
    pulse: f64,
    spread: f64,
    wind: f64,
    sway: f64,
    rain: bool,
    center: bool,
}
impl Field {
    fn color(&self, t: f64) -> Color {
        let pos = unit(t) * 3.;
        let i = (pos as usize).min(2);
        mix(self.colors[i], self.colors[i + 1], pos - i as f64)
    }
    fn glow(&self, d: f64, w: f64) -> f64 {
        line(d, w)
            + if self.bloom > 0. {
                0.28 * line(d, w + self.bloom)
            } else {
                0.
            }
    }
    // A jittered lattice makes the moving particle field independent of LED order.
    fn dust(&self, x: f64, y: f64, drift: f64, fall: f64, radius: f64) -> f64 {
        let size = 44. / self.density.sqrt();
        let u = (x - self.time * drift) / size;
        let v = (y - self.time * fall) / size;
        let id = u.floor() + v.floor() * 131.;
        let dx = (u.rem_euclid(1.) - 0.2 - 0.6 * hash(id)) * size;
        let dy = (v.rem_euclid(1.) - 0.2 - 0.6 * hash(id + 73.)) * size;
        self.glow(dx.hypot(dy), radius * self.scale) * (0.65 + 0.35 * (id + self.time * 4.).sin())
    }
    fn nature(&self, x: f64, y: f64) -> Color {
        let (t, s, n) = (self.time * self.sway, self.scale, self.density);
        let (a, b, c) = (self.color(0.05), self.color(0.4), self.color(0.8));
        let mut out = [0.; 3];
        let wave = (x * 0.035 + t).sin() * 12. * s;
        let floor = 160. + wave;
        let wind = self.wind * 22.;
        if self.stars && self.detail && matches!(self.scene, Aurora | Desert | Grove) && y < 125. {
            add(
                &mut out,
                WHITE,
                self.dust(x, y, 2., 0., 5. + self.high * 4.),
            );
        }
        match self.scene {
            Aurora => {
                if self.detail {
                    let pitch = 320. / (11. * n).floor().max(1.);
                    let dx = repeat(x + 16. * (x * 0.035 + t).sin(), pitch);
                    add(
                        &mut out,
                        b,
                        line(dx, (9. + self.bass * 6.) * s * self.spread)
                            * (0.25 + 0.4 * (t * 2.2 + x * 0.08).sin() + self.mid * 0.35),
                    );
                }
                let tiers = if self.energy > 1. { 5 } else { 4 };
                for i in 0..tiers {
                    let k = i as f64;
                    let f = (k + 0.5) / tiers as f64;
                    let base = if self.center {
                        56. + 92. * f
                    } else {
                        32. + 130. * f
                    };
                    let amp =
                        (22. + k * 6. + self.bass * 25. + self.mid * 12. + self.kick * 20.) * s;
                    let crest = base
                        + (x * (0.012 + k * 0.003) * n + t * (0.7 + k * 0.25) + k * 1.8).sin()
                            * amp
                        + (x * 0.025 - t * 0.5).cos() * 9. * s;
                    let z = (y - base + amp) / (2.6 * amp);
                    if y >= crest {
                        let opacity = if z < 0.3 { z / 0.3 } else { (1. - z) / 0.7 };
                        out = mix(out, [a, b, c][i % 3], opacity * 0.85);
                    }
                    add(&mut out, WHITE, self.glow(y - crest, 2. * s + 1.) * 0.45);
                }
            }
            Abyss | Fungi | Pond => {
                let pond = self.scene == Pond;
                let fungi = self.scene == Fungi;
                let pitch = 320. / ((if fungi { 5. } else { 3. }) * n + 1.).floor();
                let u = x + if fungi {
                    (t + y * 0.02).sin() * 6. * self.wind
                } else {
                    t * 32.
                };
                let id = (u / pitch).round();
                let dx = repeat(u, pitch) / s;
                let dy = (y - 100. - (t + id * 3.).sin() * 53.) / s;
                if pond {
                    let body = (dx * 0.45).hypot(dy + 4. * (dx * 0.13 + t * 3.).sin());
                    add(
                        &mut out,
                        mix(a, b, unit((dx * 0.23).sin())),
                        self.glow(body, 13.),
                    );
                    if self.detail {
                        add(&mut out, c, self.dust(x, y, 4., 2., 24.));
                    }
                } else {
                    let dome = dx.hypot(dy * 1.6);
                    if dy < 4. {
                        add(
                            &mut out,
                            mix(a, b, dx.abs() / 24.),
                            self.glow(dome - 18., 12.) + 0.35 * line(dome, 21.),
                        );
                    } else if fungi {
                        add(&mut out, c, self.glow(dx, 6.) * unit((floor - y) / 10.));
                    } else {
                        add(
                            &mut out,
                            b,
                            self.glow(repeat(dx + 3. * (dy * 0.2 + t).sin(), 8.), 3.)
                                * line(dx, 18.)
                                * line(dy, 52.),
                        );
                    }
                    add(&mut out, b, self.glow(y - floor, 20.) * 0.5);
                    if self.detail {
                        add(&mut out, a, self.dust(x, y, wind * 0.2, -26., 8.));
                    }
                }
            }
            Grove | Canopy => {
                add(&mut out, b, unit((y - floor + 20.) / 45.) * 0.7);
                add(&mut out, c, unit((43. + wave - y) / 20.));
                if self.scene == Grove {
                    add(&mut out, a, self.dust(x, y, wind * 0.35, -10., 13.) * 1.6);
                } else {
                    let vine = repeat(x + 8. * self.wind * (t + y * 0.04).sin(), 36. / n);
                    add(&mut out, a, self.glow(vine, 4. * s) * line(y, 170.));
                    if self.detail {
                        add(
                            &mut out,
                            b,
                            line(repeat(x - y * 0.4 + t * 8., 67.), 16. * self.spread) * 0.55,
                        );
                    }
                }
            }
            Autumn | Sakura | Desert => {
                let desert = self.scene == Desert;
                if self.scene == Autumn {
                    add(&mut out, b, 0.32 * line(y - 90., 120.));
                }
                for i in 0..4 {
                    let k = i as f64;
                    let d = y
                        - (if desert { 85. } else { 37. })
                        - k * 32.
                        - (x * 0.022 * n + t + k * 2.).sin() * 16. * s;
                    if desert {
                        if d > 0. {
                            out = mix([c, a, b, a][i], [0.; 3], d / 65.);
                        }
                    } else if self.detail {
                        add(&mut out, [a, b, c, a][i], self.glow(d, 6.) * 0.55);
                    }
                }
                if !desert {
                    add(
                        &mut out,
                        mix(a, b, unit((x * 0.1).sin())),
                        self.dust(x + wave, y, wind, 28., 12.) * 1.4,
                    );
                } else if self.detail {
                    add(
                        &mut out,
                        c,
                        self.glow(y - x * 0.17 - 20., 3.) * line(x - (t * 90.) % 380., 36.),
                    );
                }
            }
            Magma => {
                let d = repeat(y + wave + 5. * (x * 0.17 - t * 2.).sin(), 48. / n);
                add(&mut out, a, self.glow(d, 11. * s));
                add(&mut out, b, line(d, (3. + self.bass * 4.) * s));
                if self.detail {
                    add(&mut out, c, self.dust(x, y, wind, -52., 8.));
                }
            }
            Monsoon => {
                for i in 0..4 {
                    let k = i as f64;
                    let d = (x - 40. - 80. * k - 18. * (k + t).cos())
                        .hypot((y - 110. - 42. * (k * 2. + t).sin()) * 2.);
                    add(
                        &mut out,
                        [a, b][i % 2],
                        self.glow(d - (t * 43. + k * 23.) % 86. * s, 5.),
                    );
                }
            }
            Geode => {
                let pitch = 320. / (9. * n + 2.);
                let id = (x / pitch).floor();
                let edge = if id % 2. == 0. { y } else { 200. - y };
                let dx = repeat(x - pitch * 0.5, pitch);
                let tip = (100. + 55. * (id + t).sin()) * s - edge;
                let d = dx.abs() - tip.min(42.) * 0.3;
                add(
                    &mut out,
                    mix(a, b, hash(id)),
                    self.glow(d, 5.) + unit(-d) * 0.5,
                );
                if self.detail {
                    add(&mut out, c, line(dx, 2.) * unit(tip));
                }
            }
            _ => unreachable!(),
        }
        if self.rain || self.scene == Monsoon {
            add(
                &mut out,
                b,
                self.dust(x + y * self.wind * 0.18, y * 0.4, 0., 96., 5.),
            );
        }
        if self.kick > 0. || self.bass > 0.48 {
            add(
                &mut out,
                b,
                self.glow(
                    (x - 160.).hypot(y - 100.) - (t * 45.) % 192. - self.bass * 35.,
                    5.,
                ),
            );
        }
        out
    }

    fn synth(&self, x: f64, y: f64) -> Color {
        let (t, s, n) = (self.time, self.scale, self.density);
        let (a, b, c) = (self.color(0.), self.color(0.35), self.color(0.65));
        let (u, v) = (x - 160., y - 100.);
        let (r, angle) = (u.hypot(v) / s, v.atan2(u));
        let mut out = [0.; 3];
        let h = self.horizon;
        let z = (y - h) / (200. - h);
        let count = (12. * n).round().max(4.);
        let power = self.bass + 0.6 * self.kick;
        if matches!(self.scene, Grid | Highway | Portal | Skyline) {
            if self.stars && y < h {
                add(&mut out, WHITE, self.dust(x, y, 0., 0., 3.));
            }
            if self.mountains && matches!(self.scene, Grid | Highway) && y < h {
                let top = h
                    - (18. + self.mid * 10.)
                        * (1. + (x * 0.073).sin() * 0.55 + (x * 0.17).cos() * 0.4);
                add(&mut out, b, self.glow(y - top, 3.));
                if y >= top && self.detail {
                    add(
                        &mut out,
                        b,
                        (self.glow(repeat(x + 0.6 * (y - top), 24. / n), 2.)
                            + self.glow(repeat(y - top, 8.), 2.))
                            * 0.35,
                    );
                }
            }
        }
        match self.scene {
            Grid => {
                let radius = (36. + self.pulse * 35.) * s;
                let d = u.hypot(y - h);
                if y < h {
                    let slices = if self.energy < 1. {
                        8.
                    } else if self.energy > 1. {
                        7.
                    } else {
                        6.
                    };
                    let pitch = radius * 0.75 / slices;
                    let shift = y - h + radius * 0.75;
                    if d < radius
                        && (shift < 0. || shift % pitch > 1.2 + 0.6 * (shift / pitch).floor())
                    {
                        out = mix(
                            self.color(0.75),
                            self.color(0.15),
                            (y - h + radius) / (1.2 * radius),
                        );
                    }
                    add(
                        &mut out,
                        c,
                        self.glow(d - radius, 4. + power * 16.) * (0.2 + self.kick * 0.5),
                    );
                } else {
                    let pitch = 512. / ((12. * n).floor() + 4.) * z;
                    let wire = self.color(0.85);
                    if pitch > 0. && u.abs() <= 512. * z {
                        add(&mut out, wire, self.glow(repeat(u, pitch), 2.5) * 0.85);
                    }
                    let num = if self.energy > 1. { 13. } else { 11. };
                    let offset = (t * 0.35 * self.energy) % 1.;
                    let near = (z.powf(1. / 2.3) * num - offset)
                        .round()
                        .clamp(0., num - 1.);
                    let f = (near + offset) / num;
                    add(
                        &mut out,
                        wire,
                        self.glow((z - f.powf(2.3)) * (200. - h), 2.5)
                            * unit(f * 1.4 + self.bass * 0.35),
                    );
                    if self.detail && self.stars {
                        add(&mut out, wire, self.dust(x, y, 3., -16., 3.));
                    }
                }
            }
            Highway => {
                let bend = (t * 0.5).sin() * 48.;
                if z >= 0. {
                    let depth = z.sqrt();
                    let mid = u - bend * (1. - depth) * depth;
                    let pitch = depth * 80. * s;
                    for k in -2_i32..=2 {
                        add(
                            &mut out,
                            self.color(if k % 2 == 0 { 0.8 } else { 0.25 }),
                            self.glow(mid - pitch * k as f64, 3.),
                        );
                    }
                    let marker = repeat((depth - t * 0.25) * count, 1.);
                    add(
                        &mut out,
                        c,
                        self.glow(mid.abs() - pitch * 2. - 6., 10.) * line(marker, 0.22),
                    );
                    if self.detail {
                        for i in -1..=1 {
                            let depth = (0.45 + i as f64 * 0.25 + t * 0.045) % 1.;
                            let dx = u - i as f64 * depth * 105. - bend * (1. - depth) * depth;
                            let dy = y - h - depth * depth * (200. - h);
                            if dx.abs() < (depth * 22. * s).max(6.) {
                                add(&mut out, a, self.glow(dy, 6.));
                            }
                        }
                    }
                }
            }
            Portal => {
                let dy = (y - h) / 0.65;
                let angle = dy.atan2(u);
                let d = u.hypot(dy);
                let spin = (t * 0.6).sin() * 0.25;
                for i in 0..count as usize {
                    let reach = (i as f64 / count + t * 0.14) % 1.;
                    let radius = (12. + 210. * reach * reach) * s;
                    let sector = repeat(angle + if i % 2 == 0 { spin } else { -spin }, TAU / 8.);
                    let edge = d * (TAU / 16. - sector.abs()).cos() - radius * (TAU / 16.).cos();
                    add(
                        &mut out,
                        self.color(reach),
                        self.glow(edge, 3. + reach * 3. + self.mid * 2.) * reach,
                    );
                    if self.detail {
                        let chase = repeat(angle - t * 2. - i as f64 * 0.8, TAU) * d;
                        add(
                            &mut out,
                            self.color(reach + 0.2),
                            self.glow(chase.hypot(d - radius), 5.),
                        );
                    }
                }
                if self.mountains {
                    add(
                        &mut out,
                        c,
                        line(y - h - u.abs() * (200. - h) / 160., 3.) * 0.3,
                    );
                }
            }
            Skyline => {
                for i in 0..3 {
                    if i == 0 && !self.mountains {
                        continue;
                    }
                    let k = i as f64;
                    let buildings = (count * (0.6 + k * 0.2)).round().max(5.);
                    let pitch = 360. / buildings;
                    let ax = x + (t * (3. + k * 4.)) % pitch;
                    let id = (ax / pitch).floor();
                    let dx = ax % pitch;
                    let bh = (18. + ((id + buildings) * 37.) % 65.) * s * (0.55 + k * 0.2);
                    let dy = y - h - k * 28. + bh;
                    if (0.0..bh).contains(&dy) && dx < pitch - 4. {
                        out = [0.; 3];
                        let edge = dx.min(pitch - 4. - dx).min(dy);
                        add(
                            &mut out,
                            self.color(k / 3. + id * 0.04),
                            self.glow(edge, 3.) * (0.3 + k * 0.2),
                        );
                        if self.detail
                            && dx > 4.
                            && dx < pitch - 8.
                            && dy % 11. > 5.
                            && dy % 11. < 8.5
                        {
                            let j = id + (dy / 11.).floor();
                            add(
                                &mut out,
                                self.color((j % 4.) / 4.),
                                0.5 + 0.2 * (t * 2. + j).sin(),
                            );
                        }
                    }
                }
                if y > h + 60. {
                    add(
                        &mut out,
                        self.color((y - h - 60.) / (count * 4.)),
                        line(repeat(y - h, 4.), 2.) * (0.14 + self.mid * 0.2),
                    );
                }
            }
            Web => {
                let spokes = (6. * n).round().max(2.);
                add(
                    &mut out,
                    c,
                    self.glow((angle * spokes + t * 0.2).sin() * r, spokes * 2.),
                );
                let arc = repeat(r + 4. * (angle * spokes * 2. + t * 0.4).cos(), 26. / n);
                add(&mut out, b, self.glow(arc, 3.));
                add(&mut out, a, self.glow(r, 18. + power * 18.));
                if self.detail {
                    add(&mut out, a, self.glow(r - t * 55. % 180., 5.));
                }
            }
            Glitch => {
                let id = (y / (8. * s)).floor();
                let offset = hash(id + (t * 9.).floor());
                let d = x - offset * 320.;
                if self.detail {
                    add(&mut out, a, line(d, 80. * n) * offset);
                    add(&mut out, c, line(d + 20., 40.) * offset);
                }
                let bolt = repeat(
                    v + 18. * (x * 0.09 + t * 8.).sin() + 5. * (x * 0.39 + t * 20.).sin(),
                    88. / n,
                );
                add(&mut out, b, self.glow(bolt, 4. + power * 3.));
            }
            Tendrils => {
                let phase = angle + 0.4 * (r * 0.045 + t * 2.).sin() + t * 0.3;
                let d = (phase * (3. * n + 1.).round()).sin() * r;
                add(&mut out, a, self.glow(d, 18. + power * 10.));
                add(&mut out, b, self.glow(d, 5.));
                if self.detail {
                    add(&mut out, c, self.glow(d - 8., 3.) * 0.45);
                }
            }
            Reactor | Mandala => {
                let distance = repeat(r, 26. / n);
                let rays = if self.scene == Reactor { 12. } else { 8. };
                let phase = angle * rays + t * 4.;
                add(&mut out, a, self.glow(distance, 3.) * line(r, 145.));
                add(&mut out, c, self.glow(r, 16. + power * 28.));
                if self.scene == Mandala {
                    add(
                        &mut out,
                        b,
                        self.glow(r - (34. + power * 24.) * (1. + 0.5 * phase.sin()), 4.),
                    );
                    if self.detail {
                        add(&mut out, a, self.dust(x, y, 5., -20., 5.));
                    }
                } else {
                    if self.detail {
                        add(
                            &mut out,
                            b,
                            self.glow(distance, 8.) * unit(phase.sin() * 3.) * line(r - 60., 44.),
                        );
                    }
                    add(&mut out, c, self.glow(v, 5. * s) * power);
                }
            }
            Bands | Disc => {
                let disc = self.scene == Disc;
                let dx = u - 110. * (t * 1.3).sin();
                let dy = v - 60. * (t * 2.1).cos();
                let d = dx.hypot(dy) / s;
                if disc {
                    if self.detail {
                        add(
                            &mut out,
                            b,
                            self.glow(
                                repeat(x + t * 20., 42. / n)
                                    .abs()
                                    .min(repeat(y, 42. / n).abs()),
                                2.,
                            ) * 0.5,
                        );
                    }
                    add(&mut out, a, self.glow(d - 20. - power * 15., 5.));
                    add(
                        &mut out,
                        c,
                        self.glow(d - 10., 4.) * unit((dy.atan2(dx) * 8. + t * 12.).cos()),
                    );
                } else {
                    let radius = 36. + power * 10.;
                    for (i, col) in [a, b, c, b].into_iter().enumerate() {
                        add(
                            &mut out,
                            col,
                            self.glow(d - radius * (0.4 + 0.2 * i as f64), 6.),
                        );
                    }
                    if self.detail {
                        add(
                            &mut out,
                            c,
                            self.glow((dx + 24. * n).hypot(dy) / s - radius, 4.) * 0.3,
                        );
                    }
                }
            }
            Thunder => {
                add(&mut out, a, line(y, 50. + power * 25.));
                let d = repeat(
                    x + 16. * (y * 0.074 + t * 4.).sin() + 6. * (y * 0.31 + t * 12.).sin(),
                    110. / n,
                );
                add(&mut out, b, self.glow(d, 4. * s) * (0.65 + power));
                if self.detail {
                    add(&mut out, c, line(d - 0.18 * y, 3.) * 0.6);
                }
            }
            Kinetic => {
                let weave = repeat(v - repeat(u, 42. / n).abs() + 10. * t, 34. / n);
                add(&mut out, b, self.glow(weave, 4.));
                add(&mut out, a, self.glow(r - 45. - 35. * power, 9.));
                if self.detail {
                    add(
                        &mut out,
                        c,
                        self.glow(r - 45. - 35. * power, 5.) * unit((angle * 10. + t).cos()),
                    );
                }
            }
            Rain => {
                let pitch = 16. * s / n;
                let id = (x / pitch).floor();
                let dy = (hash(id) * 250. + t * (50. + hash(id + 1.) * 100.) - y).rem_euclid(250.);
                let alpha = unit(1. - dy / (110. * s)) * line(x % pitch - pitch / 2., pitch * 0.6);
                add(
                    &mut out,
                    mix(a, b, dy / 100.),
                    alpha * (0.4 + 0.6 * hash(id + (dy / 8.).floor())),
                );
                if self.detail {
                    add(&mut out, c, line(dy, 12.) * alpha);
                }
            }
            Nebula => {
                let phase = angle * 3. + t + r * 0.036 * n;
                add(
                    &mut out,
                    mix(a, c, 0.5 + 0.5 * phase.cos()),
                    line(phase.sin(), 0.9) * line(r, 190.),
                );
                add(&mut out, b, self.glow(r, 16. + power * 25.));
                if self.detail {
                    add(&mut out, b, self.dust(x, y, 10., -5., 5.));
                }
            }
            _ => unreachable!(),
        }
        out
    }
}

impl Light for Studio {
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        self.spawn(h, x, y);
    }
    fn draw(&mut self, canvas: &mut Canvas, h: &Host) {
        let (kick, peak) = self.advance(h);
        let nature = self.nature;
        let (scene, base) = preset(h, nature);
        let [bass, mid, high] = self.bands;
        let fit = h.text("keyboardFit");
        let center = fit.starts_with("Center");
        let intense = fit.contains("Intense");
        let fit_y = if center {
            0.78
        } else if intense {
            1.18
        } else if nature {
            1.05
        } else {
            1.
        };
        let energy = if h.text("modeStyle").contains("High Energy") || intense {
            if nature {
                1.3
            } else {
                1.25
            }
        } else if h.text("modeStyle").contains("Deep") {
            if nature {
                0.75
            } else {
                0.8
            }
        } else {
            1.
        };
        let kick = f64::from(kick);
        let field = Field {
            scene,
            colors: palette(h, nature, self.time, base),
            time: self.time,
            density: h.num("engineDensity") / 50. * energy,
            scale: h.num("engineScale") / 50.,
            energy,
            bloom: if h.flag("glowBloom") {
                h.num(if nature { "bloomRadius" } else { "glowRadius" }) + bass * 4.
            } else {
                0.
            },
            bass,
            mid,
            high,
            kick,
            detail: h.flag("secondaryFX"),
            stars: h.flag(if nature { "starFieldOn" } else { "starsOn" }),
            mountains: h.flag("mountainsOn"),
            horizon: h.num("gridHeight") * 2.,
            pulse: if h.flag("bassSunPulse") {
                bass + 0.43 * kick
            } else {
                0.
            },
            spread: h.num("beamSpread") / 100.,
            wind: h.num("windStrength") / 50.,
            sway: h.num("floraSway") / 50.,
            rain: h.flag("rainStreaks"),
            center,
        };
        let zoom = h.num("screenZoom") / 100.;
        let inv = |stretch, mirror| {
            if h.flag(mirror) {
                -100. / (zoom * h.num(stretch))
            } else {
                100. / (zoom * h.num(stretch))
            }
        };
        let sx = inv("screenStretchX", "screenMirrorH");
        let sy = inv("screenStretchY", "screenMirrorV") / fit_y;
        let (sin, cos) = h.num("screenRotation").to_radians().sin_cos();
        let pan = (h.num("screenPosX"), h.num("screenPosY"));
        let bg = if nature {
            [0.; 3]
        } else {
            hex(h.text("bgColor"))
        };
        let brightness = h.num("masterBrightness") / 100.;
        let gain = energy
            * (if nature {
                h.num("ledGlowBoost") / 100.
            } else {
                1.
            })
            * (1. + bass * 0.2 + mid * 0.08 + high * 0.04 + kick * 0.15);
        let vignette = if h.flag("softVignette") {
            h.num("vignetteStrength") * if nature { 0.0085 } else { 0.009 }
        } else {
            0.
        };
        let crt = h.flag("scanlines");
        let flash_color = |source, key, speed| match h.text(source) {
            "Primary Color" => hex(h.text("color1")),
            "Secondary Color" => hex(h.text("color2")),
            "Custom Color" => hex(h.text(key)),
            name if name.starts_with("Rainbow") => hex(&hsl(self.time * speed, 100., 60.)),
            _ => WHITE,
        };
        let flash = flash_color("bassFlashMode", "bassFlashColor", 120.);
        let style = h.text("bassFlashStyle");
        let strength = if h.flag("bassPulse") && bass >= 0.04 {
            (bass * h.num("bassFlashIntensity") * 0.0085).min(0.65)
        } else {
            0.
        };
        let (strobe, alpha) = if peak && h.flag("stormLightning") {
            (
                hex(h.text("color1")).map(|v| (v + 100.).min(255.)),
                (h.num("stormIntensity") * 0.008).min(0.7)
                    * (0.85 + 0.15 * (self.time * 25.).sin()),
            )
        } else if peak && h.flag("strobeMode") {
            (
                flash_color("strobeColorSource", "strobeColor", 300.),
                (h.num("strobeIntensity") * 0.0085).min(0.75),
            )
        } else {
            (WHITE, 0.)
        };
        let sample = |px: f64, py: f64| {
            let (dx, dy) = (px - 160. - pan.0, py - 100. - pan.1);
            let u = (cos * dx + sin * dy) * sx;
            let v = (cos * dy - sin * dx) * sy;
            let (x, y) = (u + 160., v + 100.);
            let mut out = bg;
            if u.abs() < 160. && v.abs() < 100. {
                let pattern = if nature {
                    field.nature(x, y)
                } else {
                    field.synth(x, y)
                };
                add(&mut out, pattern, gain);
                if strength > 0. {
                    let flash_mask = match style {
                        "Vignette Edge Pulse" => unit((u.hypot(v) - 35.) / 195.4),
                        "Radial Wave Blast" => line(u.hypot(v), bass * 160.),
                        "Horizon Mist Flare" | "Center Strobe Flare" => line(v, 8. + bass * 24.),
                        "Dual Canopy Burst" | "Dual Horizon Burst" => {
                            line(100. - v.abs(), 12. + bass * 22.)
                        }
                        _ => 0.45,
                    };
                    add(&mut out, flash, strength * flash_mask);
                }
                out = mix(out.map(|v| v.min(255.)), strobe, alpha);
                for p in &self.taps {
                    add(&mut out, p.color, p.sample(x, y));
                }
            }
            let edge = unit(((px - 160.).hypot(py - 100.) - 70.) / 154.);
            let scan = if crt && py % 3. < 1.2 { 0.78 } else { 1. };
            out.map(|v| v.min(255.) * scan * (1. - edge * vignette))
        };
        // Cache a small area sample for each 22x6 keyboard cell requested.
        let snap = unit((100. - h.num("pixelRes")) / 90.);
        let mut cells = [None; 132];
        for &[x, y] in h.points {
            if x >= 320 || y >= 200 {
                continue;
            }
            let (x, y) = (f64::from(x), f64::from(y));
            let mut col = if snap < 1. {
                sample(x + 0.5, y + 0.5)
            } else {
                [0.; 3]
            };
            if snap > 0. {
                let (i, j) = (
                    ((x + 0.5) * 22. / 320.).floor(),
                    ((y + 0.5) * 6. / 200.).floor(),
                );
                let avg = cells[(j * 22. + i) as usize].get_or_insert_with(|| {
                    let mut sum = [0.; 3];
                    for dx in [0.25, 0.75] {
                        for dy in [0.25, 0.75] {
                            add(
                                &mut sum,
                                sample((i + dx) * 320. / 22., (j + dy) * 200. / 6.),
                                0.25,
                            );
                        }
                    }
                    sum
                });
                col = mix(col, *avg, snap);
            }
            canvas.put(x, y, col.map(|v| byte(v * brightness)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn controls(name: &str) -> Value {
        json!({
            "themePreset":name,"colorSaturation":100,"colorContrast":100,"ledGlowBoost":125,
            "color1":"#ff2211","color2":"#2244ff","masterBrightness":100,"engineScale":50,
            "engineSpeed":30,"engineDensity":50,"floraSway":50,"windStrength":50,"beamSpread":100,
            "secondaryFX":true,"starsOn":true,"mountainsOn":true,"gridHeight":50,"starFieldOn":true,
            "screenZoom":100,"screenStretchX":100,"screenStretchY":100,"pixelRes":100,
            "tapEnable":true,"tapDuration":50,"tapSpeed":50,"tapStyle":"Water Ripple","tapColorMode":"Web White",
            "audioSens":50,"volumeBoost":6,"audioDecay":4,"bassTrigger":true
        })
    }
    fn instance(info: &'static Info, values: Value) -> Instance {
        let mut fx = Instance::from_fields(info, &[], &Value::Null).unwrap();
        fx.values = values;
        fx.seed.set(42);
        fx
    }
    #[test]
    fn scenes_animate_without_audio_and_remap_from_the_same_tick() {
        let points: models::Points = (0..320)
            .step_by(9)
            .flat_map(|x| (0..200).step_by(9).map(move |y| [x, y]))
            .collect();
        for (i, &(name, _, _)) in PRESETS.iter().enumerate() {
            let info = if i < 12 { &NATURE } else { &SYNTH };
            let mut fx = instance(info, controls(name));
            let mut sparse = instance(info, controls(name));
            let sites = vec![[160, 100]];
            let start = fx.frame(0., &Value::Null, None, &points, false);
            sparse.frame(0., &Value::Null, None, &sites, false);
            let next = fx.frame(100., &Value::Null, None, &points, false);
            sparse.frame(100., &Value::Null, None, &sites, false);
            assert!(start != next, "static scene: {name}");
            assert!(
                next == sparse.frame(120., &Value::Null, None, &points, true),
                "remap: {name}"
            );
            assert!(!fx.needs_audio());
        }
    }
    #[test]
    fn taps_and_audio_are_opt_in_and_matrix_cells_share_light() {
        let points = vec![[22, 43], [23, 44]];
        for (name, info) in [
            ("Outrun Synthwave", &SYNTH),
            ("Aurora Borealis (Northern Lights)", &NATURE),
        ] {
            let mut fx = instance(info, controls(name));
            fx.values["tapEnable"] = false.into();
            let idle = fx.frame(0., &Value::Null, Some(points[0]), &points, false);
            fx.values["tapEnable"] = true.into();
            let tapped = fx.frame(0., &Value::Null, Some(points[0]), &points, false);
            assert_ne!(idle, tapped);
            assert!(!fx.needs_audio());
            fx.values["audioOn"] = true.into();
            fx.values["pixelRes"] = 10.into();
            let received = fx.frame(33., &json!({"freq":vec![255;200]}), None, &points, false);
            assert!(fx.needs_audio());
            assert_eq!(received[0], received[1]);
        }
    }
}
