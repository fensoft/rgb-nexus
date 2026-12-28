//! Device artwork is built in device space. The same transform the engine uses
//! for sampling places the whole object (including its legends) on the canvas.
use super::*;
use layout_art::mix;
use scene::{Item, Shape};
use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient,
    Paint, Path, PathBuilder, Pixmap, PixmapPaint, Point, RadialGradient, Shader, SpreadMode,
    Stroke, Transform,
};

mod keyboard;
mod mouse;
#[cfg(test)]
mod tests;

type Ink = Shader<'static>;
type Box2d = (i32, i32, i32, i32);
const UNLIT: u32 = 0x384353;

fn rgba(c: u32, a: u8) -> Color {
    Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, a)
}
fn solid(c: u32) -> Ink {
    Shader::SolidColor(rgba(c, 255))
}
fn gradient(a: (f32, f32), b: (f32, f32), colors: &[u32]) -> Ink {
    if colors.len() == 1 {
        return solid(colors[0]);
    }
    // A zone can be backed by thousands of hardware addresses. Avoid
    // evaluating an unbounded list of stops for each pixel of its trim.
    let count = colors.len().min(64);
    let stops = (0..count)
        .map(|i| {
            let c = colors[i * (colors.len() - 1) / (count - 1)];
            GradientStop::new(i as f32 / (count - 1) as f32, rgba(c, 255))
        })
        .collect();
    LinearGradient::new(
        Point::from_xy(a.0, a.1),
        Point::from_xy(b.0, b.1),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    )
    .unwrap_or_else(|| solid(colors[0]))
}
fn radial(x: f32, y: f32, r: f32, colors: &[(u32, u8)]) -> Ink {
    let p = Point::from_xy(x, y);
    let stops = colors
        .iter()
        .enumerate()
        .map(|(i, &(c, a))| GradientStop::new(i as f32 / (colors.len() - 1) as f32, rgba(c, a)))
        .collect();
    RadialGradient::new(p, p, r, stops, SpreadMode::Pad, Transform::identity())
        .unwrap_or_else(|| solid(colors[0].0))
}
fn rounded(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Path {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.);
    let (a, b) = (x + w, y + h);
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(a - r, y);
    p.quad_to(a, y, a, y + r);
    p.line_to(a, b - r);
    p.quad_to(a, b, a - r, b);
    p.line_to(x + r, b);
    p.quad_to(x, b, x, b - r);
    p.line_to(x, y + r);
    p.quad_to(x, y, x + r, y);
    p.close();
    p.finish().unwrap()
}

struct Art {
    map: Pixmap,
    pose: Transform,
    w: f32,
    h: f32,
    pad: u32,
    glow_step: u32,
    scale: f32,
}

type Shell = (u8, Transform, f32, f32, Pixmap);
thread_local! {
    static SHELLS: std::cell::RefCell<std::collections::VecDeque<Shell>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}
pub(super) fn clear_shells() {
    SHELLS.with_borrow_mut(|cache| cache.clear());
}

impl Art {
    // The plate and shell never depend on LED colors. Keep four immutable
    // layers, each subject to the same texture limit as a live device.
    fn static_layer(&mut self, kind: u8, render: impl FnOnce(&mut Art)) {
        // Avoid retaining several full-screen plates after panning at high DPI.
        if self.map.data().len() > 4 * 1024 * 1024 {
            return render(self);
        }
        SHELLS.with_borrow_mut(|cache| {
            let entry = if let Some(i) = cache.iter().position(|(id, pose, w, h, pix)| {
                (*id, *pose, *w, *h) == (kind, self.pose, self.w, self.h)
                    && pix.width() == self.map.width()
                    && pix.height() == self.map.height()
            }) {
                let entry = cache.remove(i).unwrap();
                self.map.data_mut().copy_from_slice(entry.4.data());
                entry
            } else {
                render(self);
                (kind, self.pose, self.w, self.h, self.map.clone())
            };
            cache.push_front(entry);
            cache.truncate(4);
        });
    }

    fn new(item: &Item, width: i32, height: i32, glow: bool) -> Option<Self> {
        if width <= 0 || height <= 0 {
            return None;
        }
        // Keep both the pixel count and the long edge bounded, even on a
        // narrow strip at maximum zoom. Slint scales the texture to its node.
        let (bw, bh) = (width as f32, height as f32);
        let scale = (560_000. / (bw * bh))
            .sqrt()
            .min(1600. / bw.max(bh))
            .min(1.);
        let (bw, bh) = ((bw * scale).round().max(1.), (bh * scale).round().max(1.));
        let (w, h, pose) = Self::projection(item, bw, bh);
        let glow_step = if glow {
            (w.min(h) * 0.12).round().clamp(2., 9.) as u32
        } else {
            0
        };
        // A full bend puts the centerline exactly on the bounding edge.
        // Reserve room for the outer half of the diffuser with glow off too.
        let bleed =
            if item.shape == Shape::Line && (item.strip.custom() || item.strip.single.is_some()) {
                strip_width(w, h).ceil() as u32
            } else if item.shape == Shape::Line && item.bend != 0 {
                (h.min(w * 0.33).clamp(1., 36.) * 0.45).ceil() as u32
            } else {
                0
            };
        let pad = glow_step * 4 + bleed;
        let pose = pose.post_translate(pad as f32, pad as f32);
        let map = Pixmap::new(bw as u32 + 2 * pad, bh as u32 + 2 * pad)?;
        Some(Self {
            map,
            pose,
            w,
            h,
            pad,
            glow_step,
            scale,
        })
    }
    fn projection(item: &Item, bw: f32, bh: f32) -> (f32, f32, Transform) {
        let pt = |u, v| {
            let [x, y] = item.local(u, v);
            (x * bw, y * bh)
        };
        let (x, y) = pt(0., 0.);
        let (a, b) = pt(1., 0.);
        let (c, d) = pt(0., 1.);
        let w = (a - x).hypot(b - y).max(0.01);
        let h = (c - x).hypot(d - y).max(0.01);
        let pose = Transform::from_row((a - x) / w, (b - y) / w, (c - x) / h, (d - y) / h, x, y);
        (w, h, pose)
    }

    fn fill(&mut self, path: &Path, shader: Ink) {
        self.map.fill_path(
            path,
            &Paint {
                shader,
                ..Default::default()
            },
            FillRule::Winding,
            self.pose,
            None,
        );
    }
    fn stroke(&mut self, path: &Path, width: f32, shader: Ink) {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        self.map.stroke_path(
            path,
            &Paint {
                shader,
                ..Default::default()
            },
            &stroke,
            self.pose,
            None,
        );
    }
    fn disc(&mut self, x: f32, y: f32, r: f32, ink: Ink) {
        if let Some(circle) = PathBuilder::from_circle(x, y, r) {
            self.fill(&circle, ink);
        }
    }

    // Extract light on a small grid, blur twice, and add the premultiplied
    // bloom back at full size. No per-LED blur masks or full-size scratch maps.
    fn bloom(&mut self) {
        let step = self.glow_step;
        if step == 0 {
            return;
        }
        let (w, h) = (
            self.map.width().div_ceil(step),
            self.map.height().div_ceil(step),
        );
        let mut light = Pixmap::new(w, h).unwrap();
        let stride = self.map.width() as usize;
        let n = step as usize;
        // The glow is already downsampled and blurred. Large cells only
        // need a representative grid; keep every pixel for narrow strips.
        let skip = if n >= 6 { 2 } else { 1 };
        let area = n.div_ceil(skip).pow(2) as u32;
        for (y, rows) in self.map.pixels().chunks(stride * n).enumerate() {
            for x in 0..w as usize {
                let mut sum = [0u32; 3];
                for row in rows.chunks_exact(stride).step_by(skip) {
                    for p in row[x * n..((x + 1) * n).min(stride)].iter().step_by(skip) {
                        // Reject graphite, bezel highlights and most of the
                        // neutral legend ink. Keep dim, saturated hues alive.
                        let (r, g, b) = (p.red(), p.green(), p.blue());
                        let floor = r.min(g).min(b).min(100);
                        for (s, k) in sum.iter_mut().zip([r, g, b]) {
                            *s += (k - floor) as u32;
                        }
                    }
                }
                let rgb = sum.map(|v| (v / area) as u8);
                let a = rgb[0].max(rgb[1]).max(rgb[2]);
                let i = (y * w as usize + x) * 4;
                light.data_mut()[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
            }
        }
        let mut tmp = Pixmap::new(w, h).unwrap();
        let stride = 4 * w as usize;
        for _ in 0..2 {
            for delta in [4, stride] {
                let data = light.data();
                for i in stride..data.len() - stride {
                    tmp.data_mut()[i] =
                        ((data[i - delta] as u16 + data[i] as u16 + data[i + delta] as u16) / 3)
                            as u8;
                }
                std::mem::swap(&mut light, &mut tmp);
            }
        }
        let paint = PixmapPaint {
            opacity: 0.78,
            blend_mode: BlendMode::Plus,
            quality: FilterQuality::Bilinear,
        };
        self.map.draw_pixmap(
            0,
            0,
            light.as_ref(),
            &paint,
            Transform::from_scale(step as f32, step as f32),
            None,
        );
    }
}

pub(super) fn draw(
    c: &Canvas,
    bounds: Box2d,
    clip: Box2d,
    item: &Item,
    tile: Option<&workspace::Tile>,
    board: Option<&bindings::Board>,
    keys: &[Key],
    p: &Profile,
    frame: &[[u8; 3]],
    live: bool,
) {
    let glow = p.scene.glow && live;
    let surface = if item.shape == Shape::Keys {
        keyboard::viewport(item, bounds, clip, c.pixels_per_unit.max(1.), glow)
    } else {
        Art::new(item, bounds.2, bounds.3, glow).map(|art| (art, bounds))
    };
    let Some((mut art, (x, y, w, h))) = surface else {
        return;
    };
    let colors: Vec<_> = (0..item.count.clamp(1, scene::MAX_PIXELS))
        .map(|i| {
            tile.filter(|_| live)
                .and_then(|t| t.samples.get(i).map(|d| tone(d.color(frame, t.gain), 1.)))
                .unwrap_or(UNLIT)
        })
        .collect();
    match (item.family.as_str(), item.shape) {
        ("kone" | "viper" | "g203", Shape::Point) => mouse::draw(&mut art, &colors),
        ("kone" | "viper" | "g203", _) if !item.custom_shape => mouse::draw(&mut art, &colors),
        ("qck" | "mp750", _) if !item.custom_shape => pad(&mut art, &colors),
        (_, Shape::Keys) => keyboard::draw(&mut art, keys, board, &p.offsets, &colors),
        (_, Shape::Line) => strip(&mut art, item, &colors),
        (_, Shape::Point) => lamp(&mut art, colors[0]),
        (_, Shape::Grid) => grid(&mut art, item, tile, &colors),
        (_, Shape::Zone) => pad(&mut art, &colors),
    }
    art.bloom();
    let margin = (art.pad as f32 / art.scale).round() as i32;
    c.rgba(
        x - margin,
        y - margin,
        w + 2 * margin,
        h + 2 * margin,
        &art.map,
    );
}

fn pad(art: &mut Art, colors: &[u32]) {
    let (w, h) = (art.w, art.h);
    let d = w.min(h);
    let rim = (d * 0.022).clamp(0.65, 6.).min(d / 5.);
    let r = d * 0.09;
    let outline = rounded(rim, rim, w - 2. * rim, h - 2. * rim, r);
    art.fill(
        &outline,
        gradient((0., 0.), (w, h), &[0x252c39, 0x151b26, 0x10141d]),
    );
    art.stroke(&outline, rim * 1.9, solid(0x080d14));
    let ink = gradient((0., 0.), (w, 0.), colors);
    art.stroke(&outline, rim, ink.clone());
    let inner = rounded(
        2.4 * rim,
        2.4 * rim,
        w - 4.8 * rim,
        h - 4.8 * rim,
        (r - rim).max(0.),
    );
    art.stroke(&inner, rim * 0.28, solid(0x394251));
    // Molded cable block on the mat's leading edge.
    let tab = rounded(w * 0.08, 0., w * 0.14, r * 0.9, r * 0.24);
    art.fill(
        &tab,
        gradient((0., 0.), (0., r), &[0x49505d, 0x151b25, 0x0b0f16]),
    );
    art.fill(&rounded(w * 0.12, 0.33 * r, w * 0.06, 0.14 * r, r), ink);
}

fn lamp(art: &mut Art, color: u32) {
    let (x, y) = (art.w * 0.5, art.h * 0.5);
    let r = x.min(y);
    art.disc(
        x,
        y,
        r,
        gradient(
            (x - r, y - r),
            (x + r, y + r),
            &[0x6c7788, 0x171d24, 0x080c11],
        ),
    );
    art.disc(x, y, r * 0.92, solid(0x080c12));
    let lens = radial(
        x - 0.18 * r,
        y - 0.26 * r,
        1.17 * r,
        &[
            (mix(color, 0xffffff, 40), 255),
            (color, 255),
            (mix(color, 0x0b0f16, 60), 255),
        ],
    );
    art.disc(x, y, r * 0.83, lens);
}

fn grid(art: &mut Art, item: &Item, tile: Option<&workspace::Tile>, colors: &[u32]) {
    let (w, h) = (art.w, art.h);
    let n = colors.len();
    let cols = if item.columns == n {
        (n as f32).sqrt().ceil() as usize
    } else {
        item.columns.clamp(1, n)
    };
    let size = (w / cols as f32).min(h / n.div_ceil(cols) as f32);
    let r = size * 0.34;
    art.fill(
        &rounded(0., 0., w, h, size * 0.35),
        gradient((0., 0.), (w, h), &[0x2a313e, 0x0a1019]),
    );
    // Quantized effect samples can collapse neighboring cells. They identify
    // the wiring order, but physical spacing comes from the logical lattice.
    let serpentine = cols > 1
        && tile.and_then(|t| t.samples.get(cols)).is_some_and(|s| {
            let start = |reverse| {
                let (u, v) = scene::site(cols, n, cols, reverse);
                item.rect.pixel(item.local(u, v))
            };
            s.center == start(true) && s.center != start(false)
        });
    let rows = n.div_ceil(cols);
    if n > 768 || size < 2. {
        // At subpixel pitch a single texture is both clearer and much cheaper
        // than thousands of tiny antialiased paths.
        let mut matrix = Pixmap::new(cols as u32, rows as u32).unwrap();
        for (i, &color) in colors.iter().enumerate() {
            let (row, col) = (i / cols, i % cols);
            let col = if serpentine && row % 2 == 1 {
                cols - 1 - col
            } else {
                col
            };
            let index = 4 * (row * cols + col);
            matrix.data_mut()[index..index + 4].copy_from_slice(&[
                (color >> 16) as u8,
                (color >> 8) as u8,
                color as u8,
                255,
            ]);
        }
        let transform = art.pose.pre_scale(w / cols as f32, h / rows as f32);
        art.map.draw_pixmap(
            0,
            0,
            matrix.as_ref(),
            &PixmapPaint::default(),
            transform,
            None,
        );
        return;
    }
    for (i, &color) in colors.iter().enumerate() {
        let (u, v) = scene::site(i, n, cols, serpentine);
        let (x, y) = ((w - size) * u + 0.5 * size, (h - size) * v + 0.5 * size);
        if size > 7. {
            art.disc(x, y, r * 1.25, solid(0x06090e));
        }
        art.disc(x, y, r, solid(color));
        if size > 9. {
            art.disc(
                x - r * 0.12,
                y - r * 0.2,
                r * 0.48,
                solid(mix(color, 0xffffff, 22)),
            );
        }
    }
}

fn screen_point(art: &Art, [u, v]: [f32; 2]) -> Point {
    Point::from_xy(
        art.pad as f32 + u * (art.map.width() - 2 * art.pad) as f32,
        art.pad as f32 + v * (art.map.height() - 2 * art.pad) as f32,
    )
}

fn strip_width(w: f32, h: f32) -> f32 {
    (w.min(h) * 0.085).clamp(4., 15.)
}

fn traced_strip(art: &mut Art, item: &Item, colors: &[u32]) {
    let width = strip_width(art.w, art.h);
    let strip = &item.strip;
    let mut rail = PathBuilder::new();
    let mut prev = None::<Point>;
    let mut length = 0.0_f32;
    let mut vertex = |uv| {
        let p = screen_point(art, uv);
        if let Some(q) = prev {
            length += (p.x - q.x).hypot(p.y - q.y);
            rail.line_to(p.x, p.y);
        } else {
            rail.move_to(p.x, p.y);
        }
        prev = Some(p);
    };
    if strip.points.is_empty() {
        for i in 0..=96 {
            vertex(strip.path_point(item, i as f32 / 96.));
        }
    } else {
        for &[x, y] in strip
            .points
            .iter()
            .chain(strip.points.first().filter(|_| strip.closed))
        {
            vertex(item.local(x as f32 / 1000., y as f32 / 1000.));
        }
    }
    if let Some(track) = rail.finish() {
        art.stroke(&track, width, solid(0x414d5e));
        art.stroke(&track, width * 0.82, solid(0x0c111a));
    }
    // Sample dense rails at display resolution, but always use the physical
    // address at each displayed site, including both sides of a wiring seam.
    let n = colors.len();
    let count = n.min((length / 2.).ceil().clamp(2., 768.) as usize);
    let intervals = |k: usize| if strip.closed { k } else { k - 1 };
    let r = (width * 0.31).min((length / intervals(count).max(1) as f32 * 0.4).max(1.3));
    for i in 0..count {
        let slot = (i * intervals(n) + intervals(count) / 2) / intervals(count).max(1);
        let address = strip.address(slot, n);
        let t = if n == 1 {
            0.5
        } else {
            address as f32 / (n - 1) as f32
        };
        let p = screen_point(art, item.line_point(t));
        let color = colors[address];
        art.disc(p.x, p.y, r * 1.18, solid(mix(0x1d2534, color, 54)));
        art.disc(p.x, p.y, r, solid(color));
        if r > 2. {
            art.disc(p.x, p.y, r * 0.55, solid(mix(color, 0xffffff, 14)));
        }
    }
}

fn strip(art: &mut Art, item: &Item, colors: &[u32]) {
    // The engine has already transformed this curve; draw in texture space
    // rather than applying the object transform a second time.
    art.pose = Transform::identity();
    if item.strip.custom() || (colors.len() == 1 && item.strip.single.is_some()) {
        return traced_strip(art, item, colors);
    }
    let width = art.h.min(art.w * 0.33).clamp(1., 36.);
    let rail = width * 0.88;
    let inset = (rail * 0.5 / art.w).min(0.45);
    let path = |start: f32, end: f32| {
        let mut p = PathBuilder::new();
        let steps = if item.bend == 0 {
            1
        } else {
            ((end - start) * 64.).ceil() as i32
        };
        for j in 0..=steps {
            let t = start + (end - start) * j as f32 / steps as f32;
            let pt = screen_point(art, item.strip.path_point(item, t));
            if j == 0 {
                p.move_to(pt.x, pt.y);
            } else {
                p.line_to(pt.x, pt.y);
            }
        }
        p.finish().unwrap()
    };
    let track = path(inset, 1. - inset);
    let count = colors.len().min((art.w / 3.).clamp(1., 192.) as usize);
    let pitch = (1. - 2. * inset) / count as f32;
    let gap = (1.3 / art.w).min(pitch * 0.21);
    let thickness = (width * 0.48).min(art.w * pitch * 0.72);
    let segments: Vec<_> = (0..count)
        .map(|i| {
            let a = inset + i as f32 * pitch;
            let trim = (0.5 * (thickness / art.w + gap)).min(pitch * 0.475);
            let slot = ((2 * i + 1) * colors.len()) / (2 * count);
            let color = colors[item.strip.address(slot, colors.len())];
            (path(a + trim, a + pitch - trim), color)
        })
        .collect();
    art.stroke(&track, rail, solid(0x414d5e));
    art.stroke(&track, rail * 0.89, solid(0x0c111a));
    for (seg, color) in segments {
        art.stroke(&seg, thickness * 1.17, solid(mix(0x1d2534, color, 54)));
        art.stroke(&seg, thickness * 0.90, solid(color));
        art.stroke(&seg, thickness * 0.46, solid(mix(color, 0xffffff, 14)));
    }
}
