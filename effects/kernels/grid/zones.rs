#[derive(Default)]
struct Kernel;
fn zone(c: &mut Canvas, h: &Host, name: &str, [a, b]: [&str; 2], [x, y, sx, sy]: [f64; 4]) {
    use std::f64::consts::{PI, TAU};
    c.save();
    c.translate(x.floor(), y.floor());
    c.scale(sx, sy);
    let time = h.time * h.num("effectSpeed");
    let phase = |period: f64| (time / period % 100000.) / 100000.;
    let t = phase(3.);
    let fill = |c: &Canvas, s: &str| c.fill_rect(0., 0., 160., 100., s);
    match h.text(name) {
        "Static1" => fill(c, a),
        "Static2" => fill(c, b),
        "Alternate" => {
            let t = phase(2.);
            let v = if t > 0.75 {
                (TAU * (t - 0.25 - 0.5) / 0.5 + PI).cos() / 2. + 0.5
            } else if t > 0.5 {
                0.
            } else if t > 0.25 {
                (TAU * (t - 0.25) / 0.5).cos() / 2. + 0.5
            } else {
                1.
            };
            fill(c, &mix(a, b, v));
        }
        "Wave" => fill(
            c,
            &linear(
                -320. * (1. - t),
                0.,
                160. + 320. * t,
                0.,
                &[
                    (0., a),
                    (1. / 6., a),
                    (1. / 3., b),
                    (0.5, b),
                    (2. / 3., a),
                    (1. - 1. / 6., a),
                    (1., b),
                ],
            ),
        ),
        "Swirl" => {
            let r = 142400_f64.sqrt() / 4. * 0.3;
            let (s, k) = (TAU * t).sin_cos();
            fill(
                c,
                &linear(
                    80. + r * k,
                    50. + r * s,
                    80. - r * k,
                    50. - r * s,
                    &[(0., a), (1., b)],
                ),
            );
        }
        "Pulse" => {
            let (p, a, b) = if t < 0.5 {
                (2. * t, a, b)
            } else {
                (2. * t - 1., b, a)
            };
            let gradient = if p < 0.7 {
                radial(
                    80.,
                    50.,
                    0.,
                    80.,
                    50.,
                    128.,
                    &[(0., a), (p, a), (p + 0.3, b), (1., b)],
                )
            } else {
                radial(
                    80.,
                    50.,
                    0.,
                    80.,
                    50.,
                    128.,
                    &[(0., &mix(b, a, 1. - p)), (p - 0.7, a), (1., a)],
                )
            };
            fill(c, &gradient);
        }
        "Shift" => {
            let (left, right) = if t < 0.1 {
                (0., 160.)
            } else if t < 0.5 {
                (160. * (t - 0.1) / 0.4, 160. * (1. - (t - 0.1) / 0.4))
            } else if t < 0.6 {
                (160., 0.)
            } else {
                (160. * (1. - (t - 0.6) / 0.4), 160. * (t - 0.6) / 0.4)
            };
            if left > 0. {
                c.fill_rect(0., 0., left, 100., a);
            }
            if right > 0. {
                c.fill_rect(left, 0., right, 100., b);
            }
        }
        "Rainbow" => fill(c, &hsl(phase(2.) * 360., 100., 50.)),
        "RainbowWave" => {
            for i in 0..160 {
                let x = i as f64;
                let color = hsl((t - x / 320.) * 360. % 360., 100., 50.);
                c.fill_rect(x, 0., if i == 159 { 1. } else { 1.5 }, 100., &color);
            }
        }
        "RainbowSwirl" => {
            // As in the QuickJS host the Path2D clip is a no-op, so the
            // sectors can overlap previously drawn zones.
            for i in 0..120 {
                let j = i as f64;
                c.begin();
                c.move_to(80., 50.);
                c.arc(
                    80.,
                    50.,
                    520.,
                    j * 2. * PI / 120.,
                    (j + 1.) * 2. * PI / 120.,
                );
                c.close();
                c.fill(&hsl((t - j / 120.) * 360. % 360., 100., 50.));
            }
        }
        _ => fill(c, "black"),
    }
    c.restore();
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, _: &Host) {
        c.fill_rect(0., 0., 320., 200., "black");
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let x = h.num("leftrightsplit");
        let y = h.num("topdownsplit");
        let left = [h.text("effectA"), h.text("effectB")];
        let right = [h.text("effectC"), h.text("effectD")];
        let w = 1. - x / 100.;
        let height = 1. - y / 100.;
        let x0 = 160. * x / 50.;
        let y0 = 100. * y / 50.;
        let y1 = 100. * (1. + y / 100.);
        if x > 0. {
            if y > 0. {
                zone(c, h, "effectLeftBig", left, [0., 0., x / 50., y / 50.]);
            }
            if y < 100. {
                for (name, colors, xpos, ypos) in [
                    ("effectLeftSmall1", left, 0., y0),
                    ("effectLeftSmall2", left, 0., y1),
                    ("effectRightSmall1", right, 80. * x / 50., y0),
                    ("effectRightSmall2", right, 80. * x / 50., y1),
                ] {
                    zone(c, h, name, colors, [xpos, ypos, x / 100., height]);
                }
            }
        }
        if x < 100. {
            if y > 0. {
                zone(
                    c,
                    h,
                    "effectRightBig",
                    right,
                    [x0, 0., 2. - x / 50., y / 50.],
                );
            }
            if y < 100. {
                c.fill_rect(x0, y0, 160. * w, 100. * height, h.text("staticA"));
                c.fill_rect(
                    160. * (1. + x / 100.),
                    y0,
                    160. * w,
                    100. * height,
                    h.text("staticB"),
                );
                for (key, yy) in [
                    ("staticC", y1),
                    ("staticD", 200. / 3. * (2. + y / 100.)),
                    ("staticE", 200. / 6. * (5. + y / 100.)),
                ] {
                    c.fill_rect(x0, yy, 320. * w, 200. / 6. * height, h.text(key));
                }
            }
        }
    }
}
