//! Pixel Fill, Derek Huber (original and reformatted mirror).
//! Compute each LED's reveal time rather than repainting every cell on every tick.
use super::*;
use std::sync::Arc;

pub(super) static ORIGINAL: Info = Info {
    key: "f8d219dff60c967ddc88c3a33cbc64da0cea400a71f7fd45774bd0f294fc6efa",
    title: "Pixel Fill",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Fill>::default(),
};
pub(super) static MIRROR: Info = Info {
    key: "a998da08f7f0f1147dd28c4231852096bb6fbc43a4bd800e9ba442d6566c6b30",
    ..ORIGINAL
};

#[derive(Default, Clone)]
struct Fill {
    rank: Arc<[usize]>,
    tick: usize,
}

impl Snapshot for Fill {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}

fn order(w: usize, h: usize, method: &str, random: impl Fn() -> f64) -> Vec<usize> {
    let mut cells = Vec::with_capacity(w * h);
    match method {
        "Snake" => {
            for row in 0..h {
                for j in 0..w {
                    let x = if row % 2 == 0 { j } else { w - 1 - j };
                    cells.push((h - 1 - row) * w + x);
                }
            }
        }
        "Inward Spiral" | "Outward Spiral" => {
            // Trace a square and clip it to the rectangular light field.
            let inward = method == "Inward Spiral";
            let (mut x, mut y) = if inward {
                (w as i32 - 1, h as i32 - 1 + ((w - h) / 2) as i32)
            } else {
                ((w / 2) as i32, (h / 2) as i32)
            };
            let mut steps = if inward { w - 1 } else { 1 };
            let mut direction = 0;
            let directions = [(-1, 0), (0, -1), (1, 0), (0, 1)];
            let mut remaining = steps;
            while cells.len() < w * h {
                if (0..w as i32).contains(&x) && (0..h as i32).contains(&y) {
                    cells.push(y as usize * w + x as usize);
                }
                if remaining == 0 {
                    direction += 1;
                    if inward && direction >= 3 && direction % 2 == 1 {
                        steps = steps.saturating_sub(1);
                    }
                    if !inward && direction % 2 == 0 {
                        steps += 1;
                    }
                    remaining = steps;
                }
                let (dx, dy) = directions[direction % 4];
                x += dx;
                y += dy;
                remaining = remaining.saturating_sub(1);
            }
        }
        _ => {
            cells.extend(0..w * h);
            for i in (1..cells.len()).rev() {
                cells.swap(i, (random() * (i + 1) as f64) as usize);
            }
        }
    }
    cells
}

fn opacity(age: usize, speed: f64) -> f64 {
    let step = 0.005 * speed;
    if age as f64 * step >= 0.5 {
        return 1.;
    }
    1. - (1..=age).fold(1., |a, i| a * (1. - step * i as f64))
}

impl Light for Fill {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let scale = h.num("scale").clamp(1., 20.) as usize;
        let (w, rows) = (320usize.div_ceil(scale), 200usize.div_ceil(scale));
        let batch = (h.num("fillSpeed") * 10. / scale as f64).ceil().max(1.) as usize;
        let finish = (rows * w).div_ceil(batch)
            + if h.flag("instantFill") {
                0
            } else {
                (100. / h.num("fadeInSpeed")).ceil() as usize - 1
            };
        let restart = finish
            + if h.flag("instantRestart") {
                0
            } else {
                (100. / h.num("fadeOutSpeed")).ceil() as usize
            };
        if self.rank.is_empty() || self.tick > restart {
            let mut ranks = vec![0; w * rows];
            for (n, index) in order(w, rows, h.text("fillMethod"), || h.random())
                .into_iter()
                .enumerate()
            {
                ranks[index] = n / batch + 1;
            }
            self.rank = ranks.into();
            self.tick = 0;
        }
        let bg = hex(h.text("backgroundColor"));
        let fade = opacity(self.tick.saturating_sub(finish), h.num("fadeOutSpeed"));
        let method = h.text("fillColor");
        let stops = match method {
            "2-Color Gradient" => 2,
            "3-Color Gradient" => 3,
            "4-Color Gradient" => 4,
            _ => 1,
        };
        let palette = ["color1", "color2", "color3", "color4"].map(|key| hex(h.text(key)));
        let mut positions =
            ["color1Pos", "color2Pos", "color3Pos", "color4Pos"].map(|k| h.num(k) / 320.);
        for i in 1..stops {
            positions[i] = positions[i].max(positions[i - 1]);
        }
        let (sx, sy) = (h.num("startX"), h.num("startY"));
        let (dx, dy) = (h.num("endX") - sx, h.num("endY") - sy);
        for &[x, y] in h.points {
            let (col, row) = (x as usize / scale, y as usize / scale);
            let start = self.rank[row * w + col];
            let amount = if self.tick < start {
                0.
            } else if h.flag("instantFill") {
                1.
            } else {
                opacity(self.tick - start + 1, h.num("fadeInSpeed"))
            } * (1. - fade);
            let (x, y) = (f64::from(x), f64::from(y));
            let fg = match method {
                "Vertical Rainbow" | "Horizontal Rainbow" => {
                    let hue = if method == "Vertical Rainbow" {
                        (col * scale) as f64 / 320.
                    } else {
                        (row * scale) as f64 / 200.
                    };
                    [0., 2. / 3., 1. / 3.]
                        .map(|s| 255. * (((hue + s).fract() * 6. - 3.).abs() - 1.).clamp(0., 1.))
                }
                _ => {
                    let t =
                        ((x + 0.5 - sx) * dx + (y + 0.5 - sy) * dy) / (dx * dx + dy * dy).max(1.);
                    let i = positions[..stops].partition_point(|p| *p <= t);
                    if i == 0 {
                        palette[0]
                    } else if i == stops {
                        palette[i - 1]
                    } else {
                        let f = (t - positions[i - 1]) / (positions[i] - positions[i - 1]);
                        std::array::from_fn(|j| {
                            palette[i - 1][j] + f * (palette[i][j] - palette[i - 1][j])
                        })
                    }
                }
            };
            c.put(
                x,
                y,
                std::array::from_fn(|i| byte(bg[i] + amount * (fg[i] - bg[i]))),
            );
        }
        self.tick += 1;
    }
}

#[test]
fn traversal_visits_every_cell_once_at_all_scales() {
    for scale in 1..=20 {
        let (w, h) = (320usize.div_ceil(scale), 200usize.div_ceil(scale));
        for mode in ["Random", "Snake", "Inward Spiral", "Outward Spiral"] {
            let mut cells = order(w, h, mode, || 0.27);
            cells.sort_unstable();
            assert!(cells.into_iter().eq(0..w * h), "{scale} {mode}");
        }
    }
}
