use std::f64::consts::PI;
type Point = (f64, f64);
#[derive(Default)]
struct Kernel {
    permutation: Vec<usize>,
    last: f64,
    bass: f64,
    zoom: f64,
    angle: f64,
    pulses: Vec<Pulse>,
    map: Vec<[f64; 3]>,
}
struct Pulse {
    start: f64,
    duration: f64,
    phase: f64,
}

impl Kernel {
    fn polygon(&self, shape: &str, t: f64) -> Vec<Point> {
        let sides = match shape {
            "Triangle" => 3,
            "Pentagon" => 5,
            "Hexagon" => 6,
            "Star" => 10,
            "Amorphous" => 25,
            _ => return vec![(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)],
        };
        (0..sides)
            .map(|i| {
                let a = i as f64 * 2. * PI / sides as f64
                    - if matches!(sides, 6 | 25) { 0. } else { PI / 2. };
                let (sin, cos) = a.sin_cos();
                let r = match sides {
                    10 if i % 2 == 1 => 0.4,
                    25 => {
                        let noise = simplex(
                            &self.permutation,
                            [
                                cos * 0.5 + t * 0.5,
                                sin * 0.5 + t * 0.5,
                                t * 0.5 + self.bass * 0.2,
                            ],
                        );
                        1. + noise * 0.2 * (1. + self.bass * 0.2)
                    }
                    _ => 1.,
                };
                (r * cos, r * sin)
            })
            .collect()
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.permutation = (0..256).collect();
        for i in (1..=255).rev() {
            let v = ((257 - i) as f64).sin() * 43758.5453;
            self.permutation
                .swap(i, ((v - v.floor()) * (i + 1) as f64) as usize);
        }
        let p = palette(h.text("palette"));
        let end = p.len() - 1;
        for i in 0..256 {
            let q = i as f64 / 255. * end as f64;
            let j = q as usize;
            let a = p[j];
            let b = p[(j + 1).min(end)];
            self.map.push(std::array::from_fn(|k| {
                (a[k] + (b[k] - a[k]) * (q - j as f64)).round()
            }));
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.last) / 1000.;
        self.last = h.time;
        if dt > 0.1 {
            return;
        }
        let t = h.time * 0.001;
        let num = |key| h.num(key).trunc();
        let (dx, dy) = if h.flag("autoPilot") {
            let phase = t * (num("autoPilotSpeed") / 20.);
            let offset = |xyz| simplex(&self.permutation, xyz) * num("autoPilotRadius");
            (offset([phase, 0., 0.]), offset([0., phase, 0.]))
        } else {
            (num("centerXOffset"), num("centerYOffset"))
        };
        let (vx, vy) = (160. + 320. * (dx / 100.), 100. + 200. * (dy / 100.));
        c.fill_rect(0., 0., 320., 200., "black");
        let mut zoom = num("zoomSpeed");
        let mut rotation = num("rotationSpeed");
        let mut twist = num("twist");
        let sensitivity = num("reactivityAmount");
        if h.flag("soundResponsive") {
            let bass = h.audio().freq[1..4]
                .iter()
                .map(|x| x.trunc().rem_euclid(256.))
                .sum::<f64>()
                / 3.
                / 255.;
            self.bass += (bass - self.bass) * (1. - num("smoothingAmount") / 100.);
            let v = self.bass * sensitivity;
            match h.text("reactivityMode") {
                "Zoom" => zoom += v,
                "Rotation" => rotation += v,
                "Twist" => twist += v,
                // This revision resets the flash latch on each animation callback.
                "Flash" if self.bass >= 0.25 => self.pulses.push(Pulse {
                    start: h.time,
                    duration: (0.8 - (0.8 - 0.1) * self.bass) * 1000.,
                    phase: 0.,
                }),
                _ => {}
            }
        }
        let n = num("numShapes");
        self.angle += rotation * 0.1 * 5. * dt;
        self.zoom = (self.zoom + zoom * 0.1 / 10. * dt) % (1. / n);
        self.pulses.retain_mut(|pulse| {
            pulse.phase = (h.time - pulse.start) / pulse.duration;
            pulse.phase <= 1.
        });
        let window = (0.001 + 0.015 * (sensitivity / 100.)) / 2.;
        let ramp = Ramp::new(h, "color1", "color2");
        let points = self.polygon(h.text("shape"), t);
        let width = num("lineWidth");
        let mut previous: Option<(Vec<Point>, f64)> = None;
        let skew = h.flag("skewPerspective");
        let walls = h.flag("solidWalls");
        let links = h.flag("connectCorners");
        let flow = t * (num("colorFlowSpeed") / -50.);
        for i in 0..n as usize {
            let q = (i as f64 / n + self.zoom) % 1.;
            let depth = 2f64.powf(12. * (q - 1.));
            let scale = depth * 800.;
            if scale < 1. {
                continue;
            }
            let (sin, cos) = ((self.angle + depth * twist * 5.) * PI / 180.).sin_cos();
            let (cx, cy) = if skew {
                (160. * q + vx * (1. - q), 100. * q + vy * (1. - q))
            } else {
                (vx, vy)
            };
            let corners: Vec<_> = points
                .iter()
                .map(|&(x, y)| {
                    let (x, y) = (x * (scale / 2.), y * (scale / 2.));
                    (x * cos - y * sin + cx, x * sin + y * cos + cy)
                })
                .collect();
            let w = width + width * 2. * depth;
            let pick = ((q * 2. * PI + flow).sin() + 1.) / 2.;
            let base = if ramp.custom {
                ramp.at(pick).map(f64::round)
            } else {
                self.map[((pick * 256.) as usize).min(255)]
            };
            let color = css(base.map(|v| v * (q * q)));
            if let Some((prev, pw)) = &previous {
                if walls {
                    let flash = self
                        .pulses
                        .iter()
                        .any(|p| q >= p.phase - window && q <= p.phase + window);
                    let wall = if flash { "#fff" } else { "black" };
                    for j in 0..corners.len() {
                        let k = (j + 1) % corners.len();
                        c.begin();
                        c.move_to(prev[j].0, prev[j].1);
                        c.line_to(prev[k].0, prev[k].1);
                        c.line_to(corners[k].0, corners[k].1);
                        c.line_to(corners[j].0, corners[j].1);
                        c.close();
                        c.fill(wall);
                    }
                }
                if links {
                    c.width = (w + pw) / 2.;
                    for (&(x, y), &(u, v)) in prev.iter().zip(&corners) {
                        c.begin();
                        c.move_to(x, y);
                        c.line_to(u, v);
                        c.stroke(&color);
                    }
                }
            }
            c.width = w;
            c.begin();
            c.move_to(corners[0].0, corners[0].1);
            for &(x, y) in &corners[1..] {
                c.line_to(x, y)
            }
            c.close();
            c.stroke(&color);
            previous = Some((corners, w));
        }
    }
}
