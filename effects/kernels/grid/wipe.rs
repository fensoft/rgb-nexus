#[derive(Default)]
struct Kernel {
    clock: LoopClock,
}
impl Light for Kernel {
    fn supports(&self, v: &Value) -> bool {
        ["speed", "colorCount"]
            .iter()
            .all(|k| v[*k].as_f64().is_some_and(|x| x.fract() == 0.))
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, SQRT_2};
        let n = h.num("colorCount") as usize;
        let (p, passes) = self.clock.step(h, n);
        let i = self.clock.index;
        let colors = [
            "color1", "color2", "color3", "color4", "color5", "color6", "color7",
        ];
        let old = h.text(colors[(i + n - 1) % n]);
        let new = h.text(colors[i]);
        let forward = mix(old, new, p);
        let reverse = mix(new, old, p);
        let soft = h.flag("softTransition");
        let wipe = if soft { forward.as_str() } else { new };
        for _ in 0..passes {
            for (row, color) in [new, old, &forward, &reverse].iter().enumerate() {
                c.fill_rect(
                    0.,
                    50. * row as f64,
                    50.,
                    50.,
                    if soft { wipe } else { color },
                );
            }
            let w = 220. / 3.;
            for (col, y, height, up) in [
                (0., 0., 200., false),
                (1., 0., 100., true),
                (1., 100., 100., false),
                (2., 0., 100., false),
                (2., 100., 100., true),
            ] {
                c.save();
                c.translate(50. + col * w, y);
                c.fill_rect(0., 0., w, height, old);
                let covered = p * height;
                c.fill_rect(0., if up { height - covered } else { 0. }, w, covered, wipe);
                c.restore();
            }
            // The compatibility host ignores clip(), but the Path2D
            // background is still filled, in order, before each sector.
            for row in 0..4 {
                c.save();
                c.translate(270., 50. * row as f64);
                c.begin();
                c.move_to(0., 0.);
                c.line_to(50., 0.);
                c.line_to(50., 50.);
                c.line_to(0., 50.);
                c.close();
                c.fill(if row == 3 { wipe } else { old });
                c.translate(25., 25.);
                if row < 2 {
                    c.rotate(-PI / 2.);
                    c.begin();
                    c.move_to(0., 0.);
                    let end = p * 360. * PI / 180.;
                    let radius = 25. * SQRT_2;
                    if row == 0 {
                        c.arc(0., 0., radius, 0., end);
                    } else {
                        // Counterclockwise arc, with the same tessellation as Canvas.
                        let steps = (end * radius.sqrt()).ceil().clamp(4., 80.) as usize;
                        for j in 0..=steps {
                            let t = -end * j as f64 / steps as f64;
                            c.line_to(radius * t.cos(), radius * t.sin());
                        }
                    }
                    c.close();
                    c.fill(wipe);
                    disk(
                        c,
                        25. * (h.num("innerFanSize") / 100.),
                        match h.text("innerFanColorType") {
                            "Previous Color" => old,
                            "Current Color" => wipe,
                            _ => h.text("customFanColor"),
                        },
                    );
                } else {
                    let (p, color) = if row == 2 { (p, wipe) } else { (1. - p, old) };
                    match h.text("pulseShape") {
                        "Circle" => disk(c, p * 50. / 2. * SQRT_2, color),
                        "Square" => c.fill_rect(-p * 25., -p * 25., p * 50., p * 50., color),
                        _ => {}
                    }
                }
                c.restore();
            }
        }
    }
}
