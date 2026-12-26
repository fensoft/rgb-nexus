use std::f64::consts::{PI, TAU};
type Color = [f64; 3];
const CLEAR: &str = "rgba(0,0,0,0)";
fn tint([r, g, b]: Color, alpha: f64) -> String {
    rgba(r, g, b, alpha)
}
fn brighter(col: Color, extra: f64) -> Color {
    col.map(|v| (v + extra).min(255.))
}
fn disc(c: &mut Canvas, x: f64, y: f64, r: f64, style: &str) {
    c.begin();
    c.arc(x, y, r, 0., TAU);
    c.fill(style);
}
fn glow(c: &mut Canvas, x: f64, y: f64, r: f64, stops: &[(f64, &str)]) {
    disc(c, x, y, r, &radial(x, y, 0., x, y, r, stops));
}
fn stroke(c: &mut Canvas, style: &str, width: f64) {
    c.width = width.max(2.5);
    c.stroke(style);
}
fn segment(c: &mut Canvas, x: f64, y: f64, u: f64, v: f64) {
    c.move_to(x, y);
    c.line_to(u, v);
}
fn rotate_hue([r, g, b]: Color, deg: f64) -> Color {
    if deg == 0. {
        return [r, g, b];
    }
    let (s, k) = (deg * (PI / 180.)).sin_cos();
    [
        (0.299 + 0.701 * k + 0.168 * s) * r
            + (0.587 - 0.587 * k + 0.330 * s) * g
            + (0.114 - 0.114 * k - 0.497 * s) * b,
        (0.299 - 0.299 * k - 0.328 * s) * r
            + (0.587 + 0.413 * k + 0.035 * s) * g
            + (0.114 - 0.114 * k + 0.288 * s) * b,
        (0.299 - 0.300 * k + 1.250 * s) * r
            + (0.587 - 0.588 * k - 1.050 * s) * g
            + (0.114 + 0.886 * k - 0.203 * s) * b,
    ]
    .map(|v| v.trunc().clamp(0., 255.))
}
struct Star {
    x: f64,
    y: f64,
    r: f64,
    speed: f64,
    phase: f64,
}
struct Rain {
    x: f64,
    y: f64,
    len: f64,
    speed: f64,
    width: f64,
    alpha: f64,
}
struct Ripple {
    x: f64,
    y: f64,
    r: f64,
    limit: f64,
    speed: f64,
}
struct Spore {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    r: f64,
    phase: f64,
}
struct Packet {
    position: f64,
    speed: f64,
}
#[derive(Default)]
struct Kernel {
    time: f64,
    last: f64,
    stars: Vec<Star>,
    rain: Vec<Rain>,
    ripples: Vec<Ripple>,
    spores: Vec<Spore>,
    packets: Vec<Packet>,
    matrix: Canvas,
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.last = h.now;
        let rand = || h.random();
        for _ in 0..120 {
            self.stars.push(Star {
                x: rand() * 320.,
                y: rand() * 200.,
                r: 0.5 + rand() * 1.5,
                speed: 0.5 + rand() * 2.,
                phase: rand() * TAU,
            });
        }
        for _ in 0..110 {
            self.rain.push(Rain {
                x: rand() * 320.,
                y: rand() * 200.,
                len: 8. + rand() * 20.,
                speed: 2. + rand() * 4.5,
                width: 0.8 + rand() * 1.4,
                alpha: 0.2 + rand() * 0.7,
            });
        }
        for _ in 0..12 {
            self.ripples.push(Ripple {
                x: rand() * 320.,
                y: rand() * 200.,
                r: rand() * 80.,
                limit: 40. + rand() * 60.,
                speed: 0.4 + rand() * 0.6,
            });
        }
        for _ in 0..60 {
            self.spores.push(Spore {
                x: rand() * 320.,
                y: rand() * 200.,
                dx: (rand() - 0.5) * 0.4,
                dy: -0.2 - rand() * 0.5,
                r: 1. + rand() * 2.2,
                phase: rand() * TAU,
            });
        }
        for _ in 0..16 {
            self.packets.push(Packet {
                position: rand(),
                speed: 0.003 + rand() * 0.006,
            });
            rand(); // Reserved packet length in this revision.
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = ((h.now - self.last) * 0.001).min(0.1);
        self.last = h.now;
        let speed = h.num("ambientSpeed") / 50.;
        self.time += dt * speed * 0.18;
        c.save();
        c.fill_rect(0., 0., 320., 200., h.text("bgColor"));
        let zoom = h.num("screenZoom") / 100.;
        let flip = |name| if h.flag(name) { -1. } else { 1. };
        c.translate(160. + h.num("screenPosX"), 100. + h.num("screenPosY"));
        c.rotate(h.num("screenRotation") * PI / 180.);
        c.scale(
            zoom * (h.num("screenStretchX") / 100.) * flip("screenMirrorH"),
            zoom * (h.num("screenStretchY") / 100.) * flip("screenMirrorV"),
        );
        c.translate(-160., -100.);
        self.render(c, h, dt * 60. * speed * 0.18);
        c.restore();
        if h.flag("softVignette") {
            let black = rgba(0., 0., 0., h.num("vignetteStrength") / 100. * 0.85);
            c.fill_rect(
                0.,
                0.,
                320.,
                200.,
                &radial(
                    160.,
                    100.,
                    70.,
                    160.,
                    100.,
                    208.,
                    &[(0., CLEAR), (1., &black)],
                ),
            );
        }
        let res = h.num("pixelRes");
        if res < 100. {
            self.matrix.draw_image(c, 0., 0., 22., 6.);
            c.save();
            c.alpha = ((100. - res) / 90.).min(1.);
            c.draw_image(&self.matrix, 0., 0., 320., 200.);
            c.restore();
        }
    }
}
impl Kernel {
    fn render(&mut self, c: &mut Canvas, h: &Host, step: f64) {
        let t = self.time;
        let mode = h.text("colorMode");
        let p = palette(mode);
        let a = hex(h.text("color1"));
        let b = hex(h.text("color2"));
        let blend = h.num("colorTint") / 100.;
        let hue = if h.flag("colorCycle") {
            (t * h.num("colorCycleSpeed") * 4.) % 360.
        } else {
            0.
        };
        let col = |v: f64| {
            let v = v.clamp(0., 1.);
            let i = ((v * 3.) as usize).min(2);
            let f = v * 3. - i as f64;
            let base = std::array::from_fn(|j| {
                let custom = a[j] + (b[j] - a[j]) * v;
                let x = f64::from(p[i][j]);
                let y = f64::from(p[i + 1][j]);
                match mode {
                    "Solid Color" => a[j],
                    "Custom Dual Gradient" => custom,
                    _ => (x + (y - x) * f) * (1. - blend) + custom * blend,
                }
                .trunc()
            });
            rotate_hue(base, hue)
        };
        let density = h.num("modeDensity") / 50.;
        let detail = h.num("modeDetail") / 50.;
        let secondary = h.flag("modeSecondary");
        let count = |n: f64| (n * density) as usize;
        match h.text("visMode") {
            "Hyper Nebula" => {
                let n = count(6.) + 2;
                for i in 0..n {
                    let v = i as f64 / n as f64;
                    let angle = v * TAU + t * 0.18;
                    let r = 35. + (t * 0.6 + i as f64).sin() * 30.;
                    let size = (55. + (t * 0.4 + i as f64 * 2.).cos() * 20.) * detail;
                    glow(
                        c,
                        160. + angle.cos() * r * 1.4,
                        100. + angle.sin() * r,
                        size,
                        &[
                            (0., &tint(col(v), 0.55)),
                            (0.6, &tint(col(v), 0.15)),
                            (1., CLEAR),
                        ],
                    );
                }
                glow(
                    c,
                    160.,
                    100.,
                    32. * detail,
                    &[
                        (0., "rgba(255,255,255,0.9)"),
                        (0.3, &tint(col(0.8), 0.7)),
                        (1., CLEAR),
                    ],
                );
                if secondary {
                    for s in &self.stars {
                        disc(
                            c,
                            s.x,
                            s.y,
                            s.r * 0.6,
                            &rgba(
                                255.,
                                255.,
                                255.,
                                0.2 + 0.8 * (t * s.speed * 1.5 + s.phase).sin(),
                            ),
                        );
                    }
                }
            }
            "Event Horizon" => {
                let n = count(18.) + 6;
                let core = 26. * detail;
                for i in 0..n {
                    let v = i as f64 / n as f64;
                    c.save();
                    c.translate(160., 100.);
                    c.scale(1.8, 0.62);
                    c.rotate(t * (0.8 - v * 0.5));
                    c.begin();
                    c.arc(0., 0., core * 1.35 + i as f64 * 4.2, 0., TAU);
                    stroke(
                        c,
                        &tint(col(v), 0.75 - v * 0.5),
                        (2.2 + (v * PI).sin() * 2.) * detail,
                    );
                    c.restore();
                }
                c.begin();
                c.arc(160., 100., core * 1.18, 0., TAU);
                stroke(c, &tint(col(0.2), 0.9), 3. * detail);
                disc(c, 160., 100., core, "#000000");
            }
            "Quantum Circuit" => {
                let n = count(8.) + 3;
                let dx = 320. / n as f64;
                c.begin();
                for i in 0..=n {
                    let x = i as f64 * dx;
                    segment(c, x, 0., x, 200.);
                }
                for j in 0..=5 {
                    let y = j as f64 * 40.;
                    segment(c, 0., y, 320., y);
                }
                stroke(c, &tint(col(0.1), 0.25), 1.5 * detail);
                let paint = tint(col(0.85), 0.9);
                for (i, pkt) in self.packets.iter_mut().enumerate() {
                    pkt.position = (pkt.position + pkt.speed) % 1.;
                    let y = ((i % 8 % 5) as f64 + 0.5) * 40.;
                    c.fill_rect(
                        pkt.position * 380. - 30.,
                        y - 2. * detail,
                        18. * detail,
                        4. * detail,
                        &paint,
                    );
                    if secondary && i % 2 == 0 {
                        disc(
                            c,
                            ((pkt.position * n as f64).floor() + 0.5) * dx,
                            y,
                            3.5 * detail,
                            &paint,
                        );
                    }
                }
            }
            "Cyber Grid Horizon" => {
                let r = 42. * detail;
                let g = linear(
                    160.,
                    96. - r,
                    160.,
                    96. + r,
                    &[(0., &tint(col(0.9), 1.)), (1., &tint(col(0.3), 1.))],
                );
                disc(c, 160., 96., r, &g);
                for i in 0..6 {
                    c.fill_rect(
                        160. - r - 5.,
                        96. - r * 0.2 + i as f64 * 8.,
                        r * 2. + 10.,
                        1.2 + i as f64 * 0.7,
                        "#000000",
                    );
                }
                let grid = tint(col(0.6), 0.75);
                let n = count(14.) as i32 + 6;
                for i in -n..=n {
                    c.begin();
                    segment(
                        c,
                        160.,
                        96.,
                        160. + i as f64 * (320. / n as f64) * 1.8,
                        200.,
                    );
                    stroke(c, &grid, 1.2 * detail);
                }
                for i in 0..10 {
                    let v = (i as f64 / 10. + (t * 0.9) % 0.1) % 1.;
                    let y = 96. + v.powf(2.2) * 104.;
                    c.begin();
                    segment(c, 0., y, 320., y);
                    stroke(c, &grid, 1.2 * detail);
                }
            }
            "Reactor Core" => {
                let n = count(5.) + 2;
                for i in 0..n {
                    let radius = (22. + i as f64 * 16.) * detail;
                    let rot = t * (0.6 - i as f64 * 0.15) * if i % 2 == 0 { 1. } else { -1. };
                    let color = tint(col(i as f64 / n as f64), 0.8);
                    c.save();
                    c.translate(160., 100.);
                    c.rotate(rot);
                    let segments = 4 + 2 * i;
                    for j in 0..segments {
                        let angle = j as f64 / segments as f64 * TAU;
                        c.begin();
                        c.arc(0., 0., radius, angle, angle + TAU / segments as f64 * 0.65);
                        stroke(c, &color, (1.5 + (i % 2) as f64) * detail);
                    }
                    c.restore();
                }
                if secondary {
                    let r = (22. + n as f64 * 16.) * detail;
                    let g = radial(
                        160.,
                        100.,
                        0.,
                        160.,
                        100.,
                        r,
                        &[(0., &tint(col(0.9), 0.6)), (1., &tint(col(0.9), 0.))],
                    );
                    c.begin();
                    c.move_to(160., 100.);
                    c.arc(160., 100., r, t * 2.2 - 0.45, t * 2.2);
                    c.close();
                    c.fill(&g);
                }
                glow(
                    c,
                    160.,
                    100.,
                    (12. + (t * 3.).sin() * 3.) * detail,
                    &[(0., "#FFFFFF"), (0.5, &tint(col(0.5), 0.9)), (1., CLEAR)],
                );
            }
            "Neon Rain on Glass" => {
                if secondary {
                    for i in 0..6 {
                        let v = i as f64 / 6.;
                        glow(
                            c,
                            v * 320. + (t * 0.2 + i as f64).sin() * 20.,
                            40. + (i % 3) as f64 * 50.,
                            35.,
                            &[(0., &tint(col(v), 0.25)), (1., CLEAR)],
                        );
                    }
                }
                for drop in self.rain.iter_mut().take(count(110.)) {
                    drop.y += drop.speed * step;
                    if drop.y > 200. + drop.len {
                        drop.y = -drop.len;
                        drop.x = h.random() * 320.;
                    }
                    c.begin();
                    segment(c, drop.x, drop.y, drop.x - 1.5, drop.y + drop.len);
                    stroke(c, &tint(col(0.7), drop.alpha), drop.width * detail);
                }
            }
            "Bioluminescent Abyss" => {
                for s in &mut self.spores {
                    s.x += s.dx * step;
                    s.y += s.dy * step;
                    if s.y < 0. {
                        s.y = 200.;
                        s.x = h.random() * 320.;
                    }
                    disc(
                        c,
                        s.x,
                        s.y,
                        s.r * detail,
                        &tint(col(0.3), 0.3 + 0.7 * (t * 2. + s.phase).sin()),
                    );
                }
                let n = count(3.) + 1;
                for i in 0..n {
                    let j = i as f64;
                    let x = 320. / (n + 1) as f64 * (j + 1.) + (t * 0.4 + j * 2.).sin() * 25.;
                    let y = 50. + (t * 0.5 + j).cos() * 20.;
                    let color = col(j / n as f64);
                    let pulse = 1. + (t * 1.8 + j).sin() * 0.15;
                    c.save();
                    c.translate(x, y);
                    c.scale(pulse, pulse);
                    let g = radial(
                        0.,
                        -10.,
                        0.,
                        0.,
                        0.,
                        24. * detail,
                        &[(0., &tint(color, 0.85)), (1., &tint(color, 0.05))],
                    );
                    c.begin();
                    c.arc(0., 0., 22. * detail, PI, 0.);
                    c.fill(&g);
                    for k in -3..=3 {
                        let x = k as f64 * 4.5 * detail;
                        c.begin();
                        c.move_to(x, 0.);
                        for y in (5..=55).step_by(8) {
                            let y = y as f64;
                            c.line_to(x + (y * 0.12 - t * 2.2 + k as f64).sin() * 7., y);
                        }
                        stroke(c, &tint(color, 0.65), 1.2 * detail);
                    }
                    c.restore();
                }
            }
            "Zen Water Garden" => {
                let n = count(12.).min(12);
                for (i, r) in self.ripples.iter_mut().take(n).enumerate() {
                    r.r += r.speed;
                    let alpha = (1. - r.r / r.limit).max(0.);
                    if r.r > r.limit {
                        r.r = 0.;
                        r.x = h.random() * 320.;
                        r.y = h.random() * 200.;
                        r.limit = 35. + h.random() * 55.;
                    }
                    c.begin();
                    c.arc(r.x, r.y, r.r * detail, 0., TAU);
                    stroke(
                        c,
                        &tint(col(i as f64 / n as f64), alpha * 0.7),
                        1.8 * detail,
                    );
                }
                if secondary {
                    for j in 0..4 {
                        c.begin();
                        for x in (0..=320).step_by(15) {
                            let x = x as f64;
                            let y =
                                40. * (j + 1) as f64 + (x * 0.04 + t * 1.2 + j as f64).sin() * 12.;
                            if x == 0. {
                                c.move_to(x, y);
                            } else {
                                c.line_to(x, y);
                            }
                        }
                        stroke(c, &tint(col(0.85), 0.25), detail);
                    }
                }
            }
            "Prism Caustics" => {
                c.save();
                c.translate(160., 100.);
                c.rotate(t * 0.35);
                c.begin();
                let r = 30. * detail;
                for i in 0..6 {
                    let angle = i as f64 / 6. * TAU;
                    let (x, y) = (angle.cos() * r, angle.sin() * r);
                    if i == 0 {
                        c.move_to(x, y);
                    } else {
                        c.line_to(x, y);
                    }
                }
                c.close();
                stroke(c, "#FFFFFF", 2.5 * detail);
                c.restore();
                let n = count(12.) + 4;
                for i in 0..n {
                    let v = i as f64 / n as f64;
                    let angle = v * TAU + t * 0.25;
                    let (x, y) = (160. + angle.cos() * 320., 100. + angle.sin() * 200.);
                    let g = linear(
                        160.,
                        100.,
                        x,
                        y,
                        &[
                            (0., "rgba(255,255,255,0.85)"),
                            (0.3, &tint(col(v), 0.75)),
                            (1., &tint(col(v), 0.)),
                        ],
                    );
                    c.begin();
                    segment(c, 160., 100., x - 15., y);
                    c.line_to(x + 15., y);
                    c.close();
                    c.fill(&g);
                }
            }
            "Glacial Frost" => {
                let growth = (t * 0.5).sin() * 0.5 + 0.5;
                let paint = tint(brighter(col(0.2), 70.), 0.85);
                for i in 0..6 {
                    let angle = i as f64 / 6. * TAU + t * 0.05;
                    let len = 85. * growth * detail;
                    c.begin();
                    segment(
                        c,
                        160.,
                        100.,
                        160. + angle.cos() * len,
                        100. + angle.sin() * len,
                    );
                    stroke(c, &paint, 1.6 * detail);
                    let n = count(4.) + 1;
                    for j in 1..=n {
                        let v = j as f64 / (n + 1) as f64;
                        if v > growth {
                            continue;
                        }
                        let x = 160. + angle.cos() * (len * v);
                        let y = 100. + angle.sin() * (len * v);
                        let size = 18. * (1. - v) * detail;
                        c.begin();
                        for a in [angle + 0.6, angle - 0.6] {
                            segment(c, x, y, x + a.cos() * size, y + a.sin() * size);
                        }
                        stroke(c, &paint, 1.6 * detail);
                    }
                }
                glow(
                    c,
                    160.,
                    100.,
                    22. * detail,
                    &[
                        (0., "rgba(255,255,255,0.9)"),
                        (0.5, &tint(col(0.2), 0.6)),
                        (1., CLEAR),
                    ],
                );
            }
            mode => {
                let metal = mode == "Liquid Mercury";
                if !metal && secondary {
                    for s in &self.stars {
                        disc(
                            c,
                            s.x,
                            s.y * 0.7,
                            s.r * 0.7,
                            &rgba(230., 245., 255., 0.3 + 0.7 * (t * s.speed + s.phase).sin()),
                        );
                    }
                }
                let n = if metal { count(8.) + 3 } else { count(4.) + 1 };
                for i in 0..n {
                    let j = i as f64;
                    let base = if metal {
                        200. / n as f64 * j
                    } else {
                        130. - j * 28.
                    };
                    let color = col(j / n as f64);
                    let speed = 0.8 + j * 0.25;
                    let wave: [_; 33] = std::array::from_fn(|k| {
                        let x = k as f64 * 10.;
                        let y = if metal {
                            base + (x * 0.02 + t * 1.5 + j).sin() * 15. * detail
                                + (x * 0.035 - t * 0.8).cos() * 8. * detail
                        } else {
                            base + (x * 0.015 + t * speed + j * 1.5).sin() * 22.
                                + (x * 0.035 - t * 0.6 * speed).sin() * 12.
                                + (x * 0.008 + t * 0.3 + j).cos() * 16.
                        };
                        (x, y)
                    });
                    let (g, width, line) = if metal {
                        (
                            linear(
                                0.,
                                base,
                                0.,
                                base + 45.,
                                &[
                                    (0., &tint(brighter(color, 60.), 0.75)),
                                    (0.5, &tint(color, 0.35)),
                                    (1., CLEAR),
                                ],
                            ),
                            2.,
                            "rgba(255,255,255,0.7)".into(),
                        )
                    } else {
                        (
                            linear(
                                0.,
                                base - 40.,
                                0.,
                                200.,
                                &[
                                    (0., &tint(color, 0.65)),
                                    (0.5, &tint(color, 0.25)),
                                    (1., CLEAR),
                                ],
                            ),
                            1.8,
                            tint(brighter(color, 50.), 0.8),
                        )
                    };
                    c.begin();
                    c.move_to(0., 200.);
                    for (x, y) in wave {
                        c.line_to(x, y);
                    }
                    c.line_to(320., 200.);
                    c.close();
                    c.fill(&g);
                    c.begin();
                    c.move_to(wave[0].0, wave[0].1);
                    for &(x, y) in &wave[1..] {
                        c.line_to(x, y);
                    }
                    stroke(c, &line, width * detail);
                }
            }
        }
    }
}
