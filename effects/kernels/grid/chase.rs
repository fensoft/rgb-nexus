#[derive(Default)]
struct Kernel {
    clock: LoopClock,
    solids: [String; 2],
    strips: [String; 6],
    fans: [String; 2],
    wheel: Vec<String>,
}
fn spectrum(x: f64, y: f64, offset: f64, alpha: impl Fn(f64) -> f64) -> String {
    let colors: [String; 12] = std::array::from_fn(|i| {
        format!(
            "hsla({},100%,50%,{})",
            30. * i as f64 + offset,
            alpha(i as f64)
        )
    });
    let stops: [(f64, &str); 12] = std::array::from_fn(|i| (i as f64 / 12., colors[i].as_str()));
    linear(0., 0., x, y, &stops)
}
impl Light for Kernel {
    fn supports(&self, v: &Value) -> bool {
        v["speed"].as_f64().is_some_and(|x| x.fract() == 0.)
    }
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        let rainbow = h.flag("rainbow");
        let bg = h.text("backgroundColor");
        let colors = [h.text("color1"), h.text("color2")];
        if rainbow {
            self.wheel = (0..90).map(|i| hsl(4. * i as f64, 100., 50.)).collect();
        }
        for i in 0..2 {
            let color = colors[i];
            self.solids[i] = if !rainbow {
                color.into()
            } else if i == 0 {
                spectrum(0., 50., 0., |_| 1.)
            } else {
                spectrum(50., 0., 0., |_| 1.)
            };
            let other = if h.flag("fanIncludeOtherColor") {
                colors[1 - i]
            } else {
                bg
            };
            self.fans[i] = linear(-25., 0., 25., 0., &[(0., color), (0.5, bg), (1., other)]);
            for kind in 0..3 {
                self.strips[i * 3 + kind] = if rainbow {
                    spectrum(0., 200., if i == 0 { 180. } else { 0. }, |j| match kind {
                        0 => j.min(12. - j) / 6.,
                        1 => j / 12.,
                        _ => (12. - j) / 12.,
                    })
                } else {
                    match kind {
                        0 => linear(0., 0., 0., 200., &[(0., bg), (0.5, color), (1., bg)]),
                        1 => linear(0., 0., 0., 200., &[(0., bg), (1., color)]),
                        _ => linear(0., 0., 0., 200., &[(0., color), (1., bg)]),
                    }
                };
            }
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::TAU;
        let (p, passes) = self.clock.step(h, 1);
        let bg = h.text("backgroundColor");
        let colors = [h.text("color1"), h.text("color2")];
        let pitch = 200. + h.num("stripGap");
        let w = 220. / 6.;
        for _ in 0..passes {
            c.fill_rect(0., 0., 320., 200., bg);
            for i in 0..4 {
                c.save();
                c.translate(0., i as f64 * 50.);
                if i >= 2 {
                    c.alpha = (1. - 2. * p).abs();
                }
                c.fill_rect(0., 0., 50., 50., &self.solids[i % 2]);
                c.restore();
            }
            for (i, color) in self.strips.iter().enumerate() {
                c.save();
                c.translate(50. + i as f64 * w, p * pitch);
                c.fill_rect(0., 0., w, 200., color);
                c.translate(0., -pitch);
                c.fill_rect(0., 0., w, 200., color);
                c.restore();
            }
            for i in 0..4 {
                c.save();
                c.translate(295., 25. + 50. * i as f64);
                c.rotate(p * TAU * if i % 2 == 0 { 1. } else { -1. });
                if self.wheel.is_empty() {
                    disk(c, 50., &self.fans[i / 2]);
                } else {
                    for (j, color) in self.wheel.iter().enumerate() {
                        c.begin();
                        c.arc(
                            0.,
                            0.,
                            50.,
                            TAU / 90. * j as f64,
                            TAU / 90. * (j + 2) as f64,
                        );
                        c.line_to(0., 0.);
                        c.close();
                        c.fill(color);
                    }
                }
                disk(
                    c,
                    25. * (h.num("fanInnerPercentCovered") / 100.),
                    match h.text("innerFanColor") {
                        "Other Color" => colors[1 - i / 2],
                        "Same Color" => colors[i / 2],
                        _ => bg,
                    },
                );
                c.restore();
            }
        }
    }
}
