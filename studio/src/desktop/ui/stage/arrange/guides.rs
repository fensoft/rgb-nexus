use super::*;

type Point = (i32, i32);

/// Extend the true local top normal, not the top of the axis-aligned box.
/// A different edge is usable if the normal runs offscreen or into resize.
pub(super) fn handle(item: &scene::Item, view: View) -> Option<(Point, Point)> {
    if item.locked || item.hidden {
        return None;
    }
    let (a, b, w, h) = view.bounds(item.rect);
    let center = (a + w / 2, b + h / 2);
    let (x, y, cw, ch) = view.clip;
    for (u, v) in [(0.5, 0.), (0.5, 1.), (1., 0.5), (0., 0.5)] {
        let [u, v] = item.local(u, v);
        let (dx, dy) = ((u - 0.5) * w as f32, (v - 0.5) * h as f32);
        let k = 1. + 21. / dx.hypot(dy).max(0.01);
        let px = center.0 + (dx * k).round() as i32;
        let py = center.1 + (dy * k).round() as i32;
        if inside((x + 12, y + 12, cw - 24, ch - 24), px, py)
            && ((px - a - w).abs() > 22 || (py - b - h).abs() > 22)
        {
            return Some((center, (px, py)));
        }
    }
    None
}

pub(super) struct Gap {
    pub start: [i32; 2],
    pub end: [i32; 2],
    pub mm: [i32; 2],
    pub distance: i32,
}

fn closest(a: i32, aw: i32, b: i32, bw: i32) -> (i32, i32) {
    if a + aw < b {
        return (a + aw, b);
    }
    if b + bw < a {
        return (a, b + bw);
    }
    let mid = (a.max(b) + (a + aw).min(b + bw)) / 2;
    (mid, mid)
}

/// Measure bounding edges, not centers. With a single selection target its
/// nearest visible neighbor; Ctrl+click picks an explicit pair instead.
pub(super) fn measure(s: &scene::Scene, edit: &Edit) -> Option<Gap> {
    let i = edit.primary(s)?;
    if s.items[i].hidden {
        return None;
    }
    let a = s.items[i].rect;
    let gap = |item: &scene::Item| {
        let b = item.rect;
        let (x, u) = closest(a.x, a.w, b.x, b.w);
        let (y, v) = closest(a.y, a.h, b.y, b.h);
        let dx = (u - x).abs() as f64 * 0.835 * s.desk.scale();
        let dy = (v - y).abs() as f64 * 0.392 * s.desk.scale();
        Gap {
            start: [x, y],
            end: [u, v],
            mm: [dx.round() as i32, dy.round() as i32],
            distance: dx.hypot(dy).round() as i32,
        }
    };
    if let Some(item) = edit
        .selected
        .iter()
        .rev()
        .filter(|&&j| j != i)
        .filter_map(|&j| s.items.get(j))
        .find(|t| !t.hidden)
    {
        return Some(gap(item));
    }
    s.items
        .iter()
        .enumerate()
        .filter(|(j, item)| *j != i && !item.hidden)
        .map(|(_, item)| gap(item))
        .min_by_key(|g| g.distance)
}

impl Gap {
    pub(super) fn draw(&self, c: &Canvas, view: View) {
        let (x, y) = view.point(self.start[0], self.start[1]);
        let (u, v) = view.point(self.end[0], self.end[1]);
        let color = 0xffc580;
        let tag = |a, b, n| {
            c.rect(a - 35, b - 10, 70, 20, 8, 0x101722);
            c.text(a - 35, b - 10, 70, 20, 12, color, &format!("{n} mm"), true);
        };
        if x != u {
            c.rect(x.min(u), y, (u - x).abs(), 1, 0, color);
            tag((x + u) / 2, y + if y > v { 15 } else { -15 }, self.mm[0]);
        }
        if y != v {
            c.rect(u, y.min(v), 1, (y - v).abs(), 0, color);
            tag(u + if u < x { -41 } else { 41 }, (v + y) / 2, self.mm[1]);
        }
        for (a, b) in [(x, y), (u, v)] {
            c.rect(a - 2, b - 2, 5, 5, 5, color);
        }
    }
}

pub(super) fn rulers(c: &Canvas, view: View, desk: &scene::Desk) {
    let (x, y, w, h) = view.clip;
    let bounds = desk.bounds();
    let zero = if desk.show_desk {
        view.point(bounds.x, bounds.y)
    } else {
        view.point(0, 0)
    };
    let pixels_per_mm = view.w / (835. * desk.scale());
    if pixels_per_mm <= 0. {
        return;
    }
    // Choose a 1/2/5 interval that leaves enough room for five-digit labels.
    let mut decade = 1;
    while 10. * (decade as f64) * pixels_per_mm < 58. {
        decade *= 10;
    }
    let major = [1, 2, 5, 10]
        .into_iter()
        .map(|n| n * decade)
        .find(|&n| n as f64 * pixels_per_mm >= 58.)
        .unwrap_or(10 * decade);
    let step = (major / 5).max(1);
    c.rect(x, y, w, 21, 0, 0x151f2c);
    c.rect(x, y, 32, h, 0, 0x151f2c);
    c.text(x, y, 32, 21, 11, MINT, "mm", true);
    for (axis, lo, hi, origin) in [(0, x + 32, x + w, zero.0), (1, y + 21, y + h, zero.1)] {
        let world = |p: i32| (p - origin) as f64 / (pixels_per_mm * step as f64);
        for i in world(lo).ceil() as i32..=world(hi).floor() as i32 {
            let value = i * step;
            let pos = origin + (value as f64 * pixels_per_mm).round() as i32;
            let full = value % major == 0;
            let length = if full { 6 } else { 3 };
            if axis == 0 {
                c.rect(pos, y + 21 - length, 1, length, 0, DIM);
                if full && pos >= lo + 20 {
                    c.text(pos - 24, y, 48, 15, 11, DIM, &value.to_string(), true);
                }
            } else {
                c.rect(x + 32 - length, pos, length, 1, 0, DIM);
                if full && pos >= lo + 8 {
                    c.text(
                        x,
                        pos - 8,
                        27,
                        16,
                        if value.abs() >= 10000 { 8 } else { 10 },
                        DIM,
                        &value.to_string(),
                        true,
                    );
                }
            }
        }
    }
}

pub(super) fn map_box((x, y, w, _): Box2) -> Box2 {
    (x + 14, y + 434, w - 28, (w - 28) * 392 / 835)
}

pub(super) fn map_camera((l, t, w, h): Box2, zoom: f64, x: i32, y: i32) -> Camera {
    let focus =
        |p: i32, start: i32, size: i32| ((p - start) as f64 * 1000. / size as f64).clamp(0., 1000.);
    Camera {
        center: [focus(x, l, w), focus(y, t, h)],
        zoom,
    }
}

pub(super) fn draw_map(c: &Canvas, map: Box2, s: &scene::Scene, edit: &Edit, view: View) {
    let (x, y, w, h) = map;
    let (l, t, cw, ch) = view.clip;
    let primary = edit.primary(s);
    c.rect(x - 2, y - 2, w + 4, h + 4, 6, 0x303b4a);
    c.rect(x, y, w, h, 4, 0x0b1018);
    c.clipped(map, || {
        for (i, item) in s.items.iter().enumerate().filter(|(_, t)| !t.hidden) {
            let r = item.rect;
            let tint = if Some(i) == primary || edit.selected.contains(&i) {
                MINT
            } else if item.locked {
                0xffbc75
            } else {
                0x576880
            };
            c.rect(
                x + r.x * w / 1000,
                y + r.y * h / 1000,
                (r.w * w / 1000).max(2),
                (r.h * h / 1000).max(2),
                2,
                tint,
            );
        }
        // Intersect viewport and scene, including zoomed-out and off-center views.
        let px = |p: i32| (((p as f64 - view.x) * w as f64 / view.w).round() as i32).clamp(0, w);
        let py = |p: i32| (((p as f64 - view.y) * h as f64 / view.h).round() as i32).clamp(0, h);
        let (a, b) = (x + px(l), y + py(t));
        let (dw, dh) = (px(l + cw) - px(l), py(t + ch) - py(t));
        if dw > 0 && dh > 0 {
            for (u, v, ww, hh) in [
                (a, b, dw, 1),
                (a, b + dh - 1, dw, 1),
                (a, b, 1, dh),
                (a + dw - 1, b, 1, dh),
            ] {
                c.rect(u, v, ww, hh, 0, WHITE);
            }
        }
    });
}
