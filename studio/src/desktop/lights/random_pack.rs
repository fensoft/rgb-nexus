//! Random Pack uses a full surface: overlapping effects can leave
//! alpha trails at coordinates that have not yet been mapped to LEDs.
use super::*;
use std::f64::consts::{FRAC_PI_2, TAU};
mod curves;
use curves::{hue, Param};
mod duel;
use duel::Duel;

pub(super) static INFO: Info = Info {
    key: "da3f5c18c13a252c9c02e075b176f236bf387104c341aa798123c380433ff0b9",
    title: "Random Pack",
    audio: false,
    taps: true,
    dense: true,
    calendar: true,
    create: || Box::<Pack>::default(),
};

fn asleep(now: f64, sleep: f64, wake: f64) -> bool {
    if sleep < wake {
        now >= sleep && now < wake
    } else {
        now >= sleep || now < wake
    }
}
#[derive(Default)]
struct Pack {
    night: f64,
    previous: Option<usize>,
    active: Option<Scene>,
    exiting: Option<Scene>,
    switch_at: f64,
}
impl Pack {
    fn night(h: &Host) -> bool {
        asleep(
            h.hour * 60. + h.minute + h.second / 60.,
            h.num("sleepHour") * 60. + h.num("sleepMinute"),
            h.num("wakeHour") * 60. + h.num("wakeMinute"),
        )
    }
    fn switch(&mut self, h: &Host) {
        let kind = if let Some(old) = self.previous {
            let i = (h.random() * 7.) as usize;
            i + usize::from(i >= old)
        } else {
            (h.random() * 8.) as usize
        };
        self.previous = Some(kind);
        self.exiting = self.active.replace(Scene::new(kind, h));
        let min = h.num("minSwitchMin");
        let max = h.num("maxSwitchMin").max(min);
        self.switch_at =
            h.now + 60000. * (min + (max - min) * (h.random() + h.random() + h.random()) / 3.);
    }
}
impl Snapshot for Pack {}
impl Light for Pack {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        if Self::night(h) {
            self.night = 1.;
        } else {
            self.switch(h);
        }
    }
    fn tap(&mut self, _: &mut Canvas, h: &Host, x: f64, y: f64) {
        if let Some(scene) = &mut self.active {
            match &mut scene.effect {
                Effect::Data {
                    pixels, emp, delay, ..
                } => {
                    pixels.clear();
                    *emp = Some((x, y, 1.));
                    *delay = 60;
                }
                Effect::Vapor {
                    ripples,
                    shade,
                    until,
                    ..
                } => {
                    *shade = (*shade + 0.2).min(1.);
                    *until = h.now + 1500.;
                    ripples.push((x, y, h.now, 0., 30., "#ff06f4"));
                    ripples.push((x, y, h.now + 100., 0., 10., "#00c5ff"));
                }
                _ => {}
            }
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let step = 1. / (60. * h.num("fadeDuration").max(1.));
        self.night = (self.night + if Self::night(h) { step } else { -step }).clamp(0., 1.);
        if self.night >= 1. {
            self.active = None;
            self.exiting = None;
            wash(c, 1.);
            return;
        }
        if self.active.is_none() || h.now >= self.switch_at {
            self.switch(h);
        }
        if let Some(s) = &mut self.active {
            s.draw(c, h, false);
        }
        if self.exiting.as_mut().is_some_and(|s| s.draw(c, h, true)) {
            self.exiting = None;
        }
        if self.night > 0. {
            wash(c, 1. - (1. - self.night).powf(2.2));
        }
    }
}
fn wash(c: &mut Canvas, a: f64) {
    c.alpha = a;
    c.fill_rect(0., 0., 320., 200., "black");
    c.alpha = 1.;
}
fn disc(c: &mut Canvas, x: f64, y: f64, r: f64, col: &str) {
    c.begin();
    c.arc(x, y, r, 0., TAU);
    c.fill(col);
}
fn ring(c: &mut Canvas, x: f64, y: f64, r: f64, w: f64, col: &str) {
    c.begin();
    c.width = w;
    c.arc(x, y, r, 0., TAU);
    c.stroke(col);
}
struct Pixel {
    x: f64,
    y: f64,
    size: f64,
    angle: f64,
    step: f64,
    offset: f64,
    gradient: bool,
}
struct Bubble {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    idx: usize,
    r: f64,
    alpha: f64,
}
struct Stripe {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    rot: f64,
    height: f64,
    gradient: String,
    expires: f64,
}
struct Blip {
    x: f64,
    y: f64,
    deg: f64,
    r: f64,
    dir: f64,
    alpha: f64,
    life: f64,
}
struct Drop {
    x: f64,
    y: f64,
    speed: f64,
    color: String,
    trail: Vec<f64>,
}
struct Column {
    idx: usize,
    x: f64,
    y: f64,
    dy: f64,
    glyph: char,
    trail: Vec<(f64, f64, char)>,
}

enum Effect {
    Data {
        pixels: Vec<Pixel>,
        cycle: f64,
        emp: Option<(f64, f64, f64)>,
        delay: u8,
    },
    Pastel(Vec<Bubble>),
    Vapor {
        stripes: Vec<Stripe>,
        ripples: Vec<(f64, f64, f64, f64, f64, &'static str)>,
        shade: f64,
        until: f64,
    },
    Radar {
        angle: f64,
        len: f64,
        alpha: f64,
        ripple: f64,
        blips: Vec<Blip>,
    },
    Rain(Vec<Drop>),
    Duel(Duel),
    Terminal(Vec<Column>),
    Sweep {
        dir: u8,
        front: f64,
        bg: String,
        fg: String,
        fade: f64,
    },
}
struct Scene {
    params: Vec<Param>,
    effect: Effect,
}
impl Scene {
    fn new(kind: usize, h: &Host) -> Self {
        let params = Param::scene(kind, h);
        let effect = match kind {
            0 => Effect::Data {
                pixels: vec![],
                cycle: 0.,
                emp: None,
                delay: 0,
            },
            1 => Effect::Pastel(vec![]),
            2 => Effect::Vapor {
                stripes: vec![],
                ripples: vec![],
                shade: 0.,
                until: 0.,
            },
            3 => Effect::Radar {
                angle: 0.,
                len: 0.,
                alpha: 0.,
                ripple: 0.,
                blips: vec![],
            },
            4 => Effect::Rain(vec![]),
            5 => Effect::Duel(Duel::new(h)),
            6 => Effect::Terminal(vec![]),
            _ => {
                h.random();
                Effect::Sweep {
                    dir: 0,
                    front: 0.,
                    bg: String::new(),
                    fg: hsl(h.random() * 360., 100., 50.),
                    fade: 0.,
                }
            }
        };
        Self { params, effect }
    }
    // Return true when an outgoing layer has no visible work left.
    fn draw(&mut self, c: &mut Canvas, h: &Host, exit: bool) -> bool {
        let freeze = matches!(&self.effect, Effect::Duel(d) if d.locked());
        for param in &mut self.params {
            param.update(h, freeze);
        }
        let p = &self.params;
        match &mut self.effect {
            Effect::Data {
                pixels,
                cycle,
                delay,
                emp,
            } => {
                if !exit {
                    wash(c, 0.5 - p[1].n() / 200.);
                }
                let mode = p[4].n();
                *cycle = if mode < 0.1 {
                    (*cycle + p[3].n() / 50.) % 360.
                } else {
                    0.
                };
                if !exit && pixels.len() < 100 {
                    if *delay > 0 {
                        *delay -= 1;
                    } else {
                        let size = p[0].n();
                        pixels.push(Pixel {
                            angle: (h.random() * 4.).floor() * FRAC_PI_2,
                            x: h.random() * 320. - size / 2.,
                            y: -size - 60.,
                            size,
                            step: p[2].n() / 10.,
                            offset: if mode >= 0.5 { h.random() * 360. } else { 0. },
                            gradient: (0.1..0.5).contains(&mode),
                        });
                    }
                }
                for q in pixels.iter_mut().rev() {
                    let col = hsl(
                        80. + *cycle + q.offset + if q.gradient { q.x + q.y } else { 0. },
                        100.,
                        50.,
                    );
                    c.save();
                    c.translate(160., 100.);
                    c.rotate(q.angle);
                    c.fill_rect(q.x - 160., q.y - 100., q.size, q.size, &col);
                    c.restore();
                    q.y += q.step;
                }
                pixels.retain(|q| q.y < 320.);
                if let Some((x, y, r)) = emp {
                    c.alpha = 0.5;
                    ring(c, *x, *y, *r, 20., &hsl(198. + *cycle, 100., 44.));
                    c.alpha = 1.;
                    *r += 10.;
                    if *r > 310. {
                        *emp = None;
                    }
                }
                pixels.is_empty() && emp.is_none()
            }
            Effect::Pastel(bubbles) => {
                if !exit {
                    wash(c, 0.13);
                    if bubbles.len() < 500 {
                        for _ in 0..11 {
                            for dir in [1., -1.] {
                                let x = h.random() * 320.;
                                let dx = h.random()
                                    * h.random().ceil()
                                    * if h.random() >= 0.5 { 1. } else { -1. };
                                let dy = (h.random() * 2. + 0.5) * dir;
                                h.random(); // nominal line width, unused by fill
                                bubbles.push(Bubble {
                                    x,
                                    y: if dir > 0. { 0. } else { 200. },
                                    dx,
                                    dy,
                                    idx: (h.random() * 4.) as usize,
                                    r: h.random() * 10. + 5.,
                                    alpha: h.random() * 0.7 + 0.3,
                                });
                            }
                        }
                    }
                }
                let colors: [String; 4] = std::array::from_fn(|i| p[i + 3].color());
                for b in bubbles.iter_mut() {
                    let radius = b.r * p[0].n() / 50.;
                    if b.x + radius > 0. && b.x - radius < 320. {
                        c.alpha = b.alpha;
                        disc(c, b.x, b.y, radius, &colors[b.idx]);
                    }
                    b.x += b.dx * p[1].n() / 50.;
                    b.y += b.dy * p[1].n() / 50.;
                }
                c.alpha = 1.;
                bubbles.retain(|b| (0.0..=210.).contains(&b.y));
                bubbles.is_empty()
            }
            Effect::Vapor {
                stripes,
                ripples,
                shade,
                until,
            } => {
                if !exit {
                    wash(c, 1.);
                    if h.random() > 1. - p[0].n() / 100. {
                        let horizontal = h.random() > 0.5;
                        let forward = h.random() > 0.5;
                        let color = p[3].fresh(h);
                        let tilt = h.random() > 0.5;
                        let straight = h.random() > 0.8;
                        let angle: f64 = match (horizontal, tilt, straight) {
                            (true, true, _) => 45.,
                            (true, false, _) => 135.,
                            (_, true, _) => 25.,
                            (_, _, true) => 0.,
                            _ => -25.,
                        };
                        let step = p[1].n() * if forward { 1. } else { -1. };
                        let height = p[2].n() * 4.;
                        let gradient = linear(
                            0.,
                            0.,
                            0.,
                            height,
                            &[(0., "transparent"), (0.5, &color), (1., "transparent")],
                        );
                        let (x, y, dx, dy) = if horizontal {
                            (if forward { -250. } else { 700. }, -150., step, 0.)
                        } else {
                            (-150., if forward { -250. } else { 350. }, 0., step)
                        };
                        stripes.push(Stripe {
                            x,
                            y,
                            dx,
                            dy,
                            height,
                            gradient,
                            rot: angle.to_radians(),
                            expires: h.now + 15000.,
                        });
                    }
                }
                for b in stripes.iter_mut().rev() {
                    c.save();
                    c.translate(b.x, b.y);
                    c.rotate(b.rot);
                    c.fill_rect(0., 0., 600., b.height, &b.gradient);
                    c.restore();
                    b.x += b.dx;
                    b.y += b.dy;
                }
                stripes.retain(|b| h.now <= b.expires && b.x.abs() < 1000. && b.y.abs() < 900.);
                if h.now > *until {
                    *shade = (*shade - 0.01).max(0.);
                }
                if *shade > 0. && !exit {
                    wash(c, *shade);
                }
                for (x, y, start, r, w, col) in ripples.iter_mut().rev() {
                    if h.now >= *start && *shade > 0. {
                        ring(c, *x, *y, *r, *w, col);
                        *r += 4.;
                    }
                }
                ripples.retain(|q| h.now < q.2 + 3000. && *shade > 0.);
                stripes.is_empty() && ripples.is_empty()
            }
            Effect::Radar {
                angle,
                len,
                alpha,
                ripple,
                blips,
            } => {
                let speed = p[1].n() / 10.;
                if !exit {
                    *len = (*len + 3.3).min(200.);
                    *alpha = (*alpha + 0.05).min(1.);
                    wash(c, 1. - p[2].n() / 100.);
                    if *len >= 200. {
                        *ripple = if *ripple < 750. { *ripple + speed } else { 1. };
                        ring(c, 160., 100., *ripple, 10., &p[5].color());
                    }
                } else {
                    blips.clear();
                    if *len > 0. {
                        *len = (*len - 3.3).max(0.);
                    } else {
                        *alpha = (*alpha - 0.05).max(0.);
                    }
                }
                let (s, k) = angle.to_radians().sin_cos();
                let fg = p[3].color();
                c.alpha = *alpha;
                disc(c, 160., 100., 5., &fg);
                if *len > 0. {
                    c.width = 10.;
                    c.begin();
                    c.move_to(160., 100.);
                    c.line_to(160. + k * *len, 100. + s * *len);
                    c.stroke(&fg);
                }
                if !exit
                    && *len >= 200.
                    && (h.random() * (30. - speed)).round() == 5.
                    && blips.len() < 5
                {
                    h.random(); // offset sampled by the source but not used
                    blips.push(Blip {
                        x: 0.,
                        y: 0.,
                        deg: *angle,
                        r: h.random() * 50. + 50.,
                        dir: if (h.random() * 2.).round() == 1. {
                            -1.
                        } else {
                            1.
                        },
                        alpha: 1.,
                        life: h.random() * 20. + 20.,
                    });
                }
                let col = p[4].color();
                for b in blips.iter_mut().rev() {
                    c.alpha = b.alpha;
                    disc(c, b.x, b.y, p[0].n(), &col);
                    b.alpha = (b.alpha - 0.03).max(0.1);
                    if (b.deg.round() - angle.round()).abs() < 10. {
                        b.life -= 1.;
                        b.alpha = 1.;
                        b.r += b.dir * speed;
                    }
                    let (sn, cs) = b.deg.to_radians().sin_cos();
                    b.x = 160. + b.r * cs;
                    b.y = 100. + b.r * sn;
                }
                c.alpha = 1.;
                blips.retain(|b| b.life > 0.);
                *angle = if *angle < 360. { *angle + speed } else { 0. };
                *alpha <= 0.
            }
            Effect::Rain(drops) => {
                if !exit {
                    wash(c, 1.);
                    if drops.len() < 50 && h.random() >= 0.75 {
                        drops.push(Drop {
                            x: h.random() * 320.,
                            y: -15.,
                            speed: h.random(),
                            color: hsl(hue(h.random() * 360.), 100., 50.),
                            trail: Vec::with_capacity(15),
                        });
                    }
                }
                let size = p[1].n();
                for d in drops.iter_mut().rev() {
                    d.y += p[0].n() / 10. * d.speed + 0.3;
                    if d.trail.len() == 15 {
                        d.trail.remove(0);
                    }
                    d.trail.push(d.y);
                    for (i, &y) in d.trail.iter().enumerate().skip(1) {
                        c.alpha = i as f64 / d.trail.len() as f64;
                        c.fill_rect(d.x, y, size, size, &d.color);
                    }
                }
                c.alpha = 1.;
                drops.retain(|d| d.y <= 230.);
                drops.is_empty()
            }
            Effect::Duel(d) => d.draw(c, h, p, exit),
            Effect::Terminal(columns) => {
                let size = p[0].n();
                let count = (320. / size).ceil() as usize;
                let glyph = || {
                    b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789@#$%&*"[(h.random() * 42.) as usize]
                        as char
                };
                if !exit {
                    wash(c, 0.25);
                    let height = if columns.is_empty() { 300. } else { 100. };
                    for idx in columns.len()..count {
                        columns.push(Column {
                            idx,
                            x: idx as f64 * size,
                            y: -h.random() * height,
                            glyph: glyph(),
                            dy: 1.5 + h.random() * 3.5,
                            trail: Vec::with_capacity(8),
                        });
                    }
                }
                let [a, b, l] = p[1].channels();
                let head = hsl(a, b, (l + 25.).min(95.));
                let font = format!("{size:.1}px monospace, sans-serif");
                let trails: [String; 8] = std::array::from_fn(|i| {
                    format!(
                        "hsla({a},{b}%,{}%,{})",
                        (l - i as f64 * 4.).max(15.),
                        (1. - (i + 1) as f64 / 9.) * 0.6
                    )
                });
                for q in columns.iter_mut().rev() {
                    q.x += (q.idx as f64 * size - q.x) * 0.05;
                    if h.random() < 0.15 {
                        q.glyph = glyph();
                    }
                    if q.trail.len() == 8 {
                        q.trail.pop();
                    }
                    q.trail.insert(0, (q.x, q.y, q.glyph));
                    let mut buf = [0; 4];
                    for (i, &(x, y, g)) in q.trail.iter().enumerate() {
                        if y > 0. && y < 200. + size {
                            c.text(g.encode_utf8(&mut buf), x, y, &trails[i], &font, "start");
                        }
                    }
                    if q.y > 0. && q.y < 200. + size {
                        c.text(
                            q.glyph.encode_utf8(&mut buf),
                            q.x,
                            q.y,
                            &head,
                            &font,
                            "start",
                        );
                        // The compatibility canvas only loads system fonts
                        // on Windows/macOS. Retain the scrolling light on
                        // headless systems without those font files.
                        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                        c.fill_rect(q.x, q.y - size, size * 0.6, size, &head);
                    }
                    q.y += q.dy;
                    if q.y > 200. + 8. * size && !exit && q.idx < count {
                        q.y = -h.random() * 40.;
                        q.dy = 1.5 + h.random() * 3.5;
                        q.trail.clear();
                    }
                }
                columns.retain(|q| q.y <= 200. + 8. * size);
                columns.is_empty()
            }
            Effect::Sweep {
                dir,
                front,
                bg,
                fg,
                fade,
            } => {
                if *front <= 0. {
                    *dir = (*dir + 1) % 4;
                    *front = if *dir % 2 == 0 { 320. } else { 200. };
                    *bg = std::mem::replace(fg, hsl(h.random() * 360., 100., 50.));
                }
                *fade = (*fade + if exit { -1. } else { 1. }).clamp(0., 480.);
                c.alpha = *fade / 480.;
                let (x, y, w, t) = match *dir {
                    0 => (0., 0., 320. - *front, 200.),
                    1 => (0., 0., 320., 200. - *front),
                    2 => (*front, 0., 320. - *front, 200.),
                    _ => (0., *front, 320., 200. - *front),
                };
                // Disjoint rectangles composite the sweep once, as if drawn
                // onto an opaque offscreen buffer before the cross-fade.
                if *dir % 2 == 0 {
                    c.fill_rect(if x > 0. { 0. } else { w }, 0., *front, 200., bg);
                } else {
                    c.fill_rect(0., if y > 0. { 0. } else { t }, 320., *front, bg);
                }
                if w > 0. && t > 0. {
                    c.fill_rect(x, y, w, t, fg);
                }
                c.alpha = 1.;
                *front -= p[0].n() / 10.;
                *fade <= 0.
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sleep_intervals_are_half_open_and_wrap_at_midnight() {
        assert!(asleep(61., 60., 660.));
        assert!(!asleep(660., 60., 660.));
        assert!(asleep(3., 1380., 60.));
        assert!(asleep(1380., 1380., 60.));
        assert!(!asleep(500., 1380., 60.));
        assert!(asleep(200., 30., 30.));
    }
    #[test]
    fn all_scenes_animate_and_retire() {
        let v = Value::Null;
        let mut h = Host {
            values: &v,
            points: &[],
            seed: &Cell::new(1),
            time: 0.,
            now: 0.,
            hour: 12.,
            minute: 0.,
            second: 0.,
            ms: 0.,
            signal: Signal {
                level: 0.,
                density: 0.,
                freq: [0.; 200],
            },
            read: &Cell::new(false),
        };
        for kind in 0..8 {
            let mut c = Canvas::default();
            let mut scene = Scene::new(kind, &h);
            // Stop at the first lit frame: bars can enter from well outside
            // the canvas, whereas Pastel spawns 22 discs on the first frame.
            let visible = (0..300).any(|_| {
                h.now += 50.;
                scene.draw(&mut c, &h, false);
                c.surface.borrow()[0]
                    .pixels()
                    .iter()
                    .any(|p| p.red() > 0 || p.green() > 0 || p.blue() > 0)
            });
            assert!(visible, "scene {kind}");
            // Even the slowest bubble (0.05 px/frame) exits within 4201 frames.
            assert!(
                (0..4202).any(|_| {
                    h.now += 50.;
                    scene.draw(&mut c, &h, true)
                }),
                "scene {kind} should finish"
            );
        }
    }
}
