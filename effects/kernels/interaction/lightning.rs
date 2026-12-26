type Point = (f64, f64);
struct Bolt {
    paths: Vec<Vec<Point>>,
    life: f64,
}
#[derive(Default)]
struct Lightning {
    bolts: Vec<Bolt>,
    last: Option<(Point, f64)>,
}

fn bolt_path(h: &Host, start: Point, end: Point) -> Vec<Point> {
    fn append(h: &Host, a: Point, b: Point, d: f64, path: &mut Vec<Point>) {
        if d < 1.5 {
            path.push(b);
            return;
        }
        let mid = (
            (a.0 + b.0) / 2. + (h.random() - 0.5) * d,
            (a.1 + b.1) / 2. + (h.random() - 0.5) * d,
        );
        append(h, a, mid, d / 2., path);
        append(h, mid, b, d / 2., path);
    }
    let mut path = vec![start];
    let d = (end.0 - start.0).hypot(end.1 - start.1) * 0.5;
    append(h, start, end, d, &mut path);
    path
}

impl Lightning {
    fn tap(&mut self, h: &Host, x: f64, y: f64) {
        let (branches, size) = if PACK {
            (
                (4. * factor(h, "fxAmount")).round().max(1.),
                70. * factor(h, "fxSize"),
            )
        } else {
            (h.num("branches").ceil(), h.num("boltSize"))
        };
        let mut paths = Vec::new();
        for _ in 0..branches as usize {
            let angle = h.random() * TURN;
            let len = size * (0.6 + h.random() * 0.7);
            let path = bolt_path(h, (x, y), (x + angle.cos() * len, y + angle.sin() * len));
            let branch = h.random() < 0.5 && path.len() > 4;
            let mid = path[path.len() / 2];
            paths.push(path);
            if branch {
                let a = angle + (h.random() - 0.5) * 1.6;
                paths.push(bolt_path(
                    h,
                    mid,
                    (mid.0 + a.cos() * len * 0.5, mid.1 + a.sin() * len * 0.5),
                ));
            }
        }
        if let Some((last, time)) = self.last {
            if h.time - time < 700. && (last.0 - x).hypot(last.1 - y) < 140. {
                paths.push(bolt_path(h, last, (x, y)));
            }
        }
        self.last = Some(((x, y), h.time));
        push_bounded(&mut self.bolts, Bolt { paths, life: 1. }, 25);
    }

    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (fade, thickness) = if PACK {
            (
                dt * 1.8 * factor(h, "fxSpeed") / factor(h, "fxDuration"),
                factor(h, "fxThickness"),
            )
        } else {
            (dt * h.num("fadeSpeed") * 0.3, 1.)
        };
        let color = hex(h.text("color1"));
        for bolt in self.bolts.iter_mut().rev() {
            bolt.life -= fade;
            if bolt.life <= 0. {
                continue;
            }
            let a = bolt.life * (0.55 + 0.45 * h.random());
            let layers = [
                (6., css(color, a * 0.35)),
                (3., css(color, a * 0.7)),
                (1.2, css(WHITE, a)),
            ];
            for path in &bolt.paths {
                for (width, style) in &layers {
                    c.width = width * thickness;
                    c.begin();
                    c.move_to(path[0].0, path[0].1);
                    for &(x, y) in &path[1..] {
                        c.line_to(x, y);
                    }
                    c.stroke(style);
                }
            }
        }
        self.bolts.retain(|b| b.life > 0.);
    }
}
