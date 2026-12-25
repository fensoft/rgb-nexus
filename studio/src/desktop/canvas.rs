use super::*;
use rquickjs::{function::Func, Ctx, TypedArray};
use std::{cell::RefCell, rc::Rc, sync::OnceLock};
use tiny_skia::*;
pub type Surface = Rc<RefCell<Vec<Pixmap>>>;
pub type RasterSites = Rc<RefCell<Option<models::Points>>>;
#[cfg(test)]
thread_local! {
    pub static SPARSE_FILL_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[test]
fn sparse_gradient_tiles_match_full_raster() {
    let style = r#"{"args":[160,100,0,160,100,72],"stops":[[0,"rgba(0,200,255,0.8)"],[1,"rgba(0,0,20,0)"]]}"#;
    let brush = paint(style, 1., "source-over");
    let mut builder = PathBuilder::new();
    builder.push_circle(160., 100., 72.);
    let path = builder.finish().unwrap();
    let mut full = blank();
    full.fill_path(&path, &brush, FillRule::Winding, Transform::identity(), None);
    let mut tile = Pixmap::new(1, 1).unwrap();
    for y in 27..174 {
        for x in 87..234 {
            tile.fill(Color::TRANSPARENT);
            tile.fill_path(
                &path,
                &brush,
                FillRule::Winding,
                Transform::from_translate(-(x as f32), -(y as f32)),
                None,
            );
            assert_eq!(tile.pixels()[0], full.pixels()[y * 320 + x], "at {x},{y}");
        }
    }
}

// Test a conservative pixel-centre radius, including extra antialiasing margin.
// Only simple, untransformed line segments can use this shortcut.
fn line_misses_sites(path: &[f32], width: f32, points: &models::Points) -> bool {
    if path.len() != 6 || path[0] != 0. || path[3] != 1. || !width.is_finite() {
        return false;
    }
    let (x0, y0, x1, y1) = (path[1], path[2], path[4], path[5]);
    let radius = width.min(2048.) / 2. + 2.;
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len2 = dx * dx + dy * dy;
    points.iter().all(|&[x, y]| {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        if x < x0.min(x1) - radius
            || x > x0.max(x1) + radius
            || y < y0.min(y1) - radius
            || y > y0.max(y1) + radius
        {
            return true;
        }
        let t = if len2 > 0. {
            (((x - x0) * dx + (y - y0) * dy) / len2).clamp(0., 1.)
        } else {
            0.
        };
        let (ex, ey) = (x - (x0 + t * dx), y - (y0 + t * dy));
        ex * ex + ey * ey > radius * radius
    })
}
#[test]
fn line_culling_is_conservative_at_led_pixels_and_endpoints() {
    let path = [0., 10., 10., 1., 30., 10.];
    assert!(line_misses_sites(&path, 2., &vec![[100, 100]]));
    assert!(!line_misses_sites(&path, 2., &vec![[20, 10]]));
    assert!(!line_misses_sites(&path, 2., &vec![[8, 10]]));
    assert!(!line_misses_sites(&path, 2., &vec![[20, 12]]));
}
#[test]
fn culled_lines_never_cover_sampled_pixels() {
    let mut seed = 0x1234_5678u32;
    let mut random = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        seed
    };
    let mut checked = 0;
    for _ in 0..2000 {
        let x0 = (random() % 440) as f32 - 60.;
        let y0 = (random() % 320) as f32 - 60.;
        let x1 = (random() % 440) as f32 - 60.;
        let y1 = (random() % 320) as f32 - 60.;
        let width = (random() % 200 + 1) as f32 / 10.;
        let point = [(random() % 320) as u16, (random() % 200) as u16];
        let path_data = [0., x0, y0, 1., x1, y1];
        if !line_misses_sites(&path_data, width, &vec![point]) {
            continue;
        }
        let mut path = PathBuilder::new();
        path.move_to(x0, y0);
        path.line_to(x1, y1);
        let mut paint = Paint::default();
        paint.set_color_rgba8(255, 0, 0, 255);
        let mut map = blank();
        map.stroke_path(
            &path.finish().unwrap(),
            &paint,
            &Stroke {
                width,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
        assert_eq!(
            map.pixels()[point[1] as usize * 320 + point[0] as usize].alpha(),
            0
        );
        checked += 1;
    }
    assert!(checked > 1000);
}
fn color(s: &str, alpha: f32) -> Color {
    let [r, g, b, a] = s
        .parse::<csscolorparser::Color>()
        .unwrap_or_default()
        .to_rgba8();
    Color::from_rgba8(r, g, b, (a as f32 * alpha.clamp(0., 1.)) as u8)
}
fn paint(s: &str, alpha: f32, op: &str) -> Paint<'static> {
    let mut p = Paint::default();
    p.blend_mode = match op {
        "clear" => BlendMode::Clear,
        "lighter" => BlendMode::Plus,
        "multiply" => BlendMode::Multiply,
        "screen" => BlendMode::Screen,
        "destination-out" => BlendMode::DestinationOut,
        "copy" => BlendMode::Source,
        _ => BlendMode::SourceOver,
    };
    if let Some(v) = s
        .starts_with('{')
        .then(|| serde_json::from_str::<Value>(s).ok())
        .flatten()
    {
        let num = |n: usize| v["args"][n].as_f64().unwrap_or_default() as f32;
        let stops: Vec<_> = v["stops"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| {
                GradientStop::new(
                    t[0].as_f64().unwrap_or_default() as f32,
                    color(t[1].as_str().unwrap_or(""), alpha),
                )
            })
            .collect();
        let shader = if v["args"].as_array().is_some_and(|a| a.len() == 6) {
            RadialGradient::new(
                tiny_skia::Point::from_xy(num(0), num(1)),
                tiny_skia::Point::from_xy(num(3), num(4)),
                num(5),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            )
        } else {
            LinearGradient::new(
                tiny_skia::Point::from_xy(num(0), num(1)),
                tiny_skia::Point::from_xy(num(2), num(3)),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            )
        };
        if let Some(shader) = shader {
            p.shader = shader
        }
    } else {
        p.set_color(color(s, alpha));
    }
    p
}
fn blank() -> Pixmap {
    Pixmap::new(320, 200).unwrap()
}
fn sparse_gradient(map: &mut Pixmap, path: &Path, paint: &Paint<'_>, points: &models::Points) {
    #[cfg(test)]
    SPARSE_FILL_CALLS.with(|calls| calls.set(calls.get() + 1));
    // Sample each LED once: duplicate sites must not blend the gradient twice.
    let mut tile = Pixmap::new(1, 1).unwrap();
    let mut unique = points.clone();
    unique.sort_unstable();
    unique.dedup();
    let bounds = path.bounds();
    for [x, y] in unique {
        if x >= 320
            || y >= 200
            || (x as f32) + 1. < bounds.left()
            || (x as f32) > bounds.right() + 1.
            || (y as f32) + 1. < bounds.top()
            || (y as f32) > bounds.bottom() + 1.
        {
            continue;
        }
        let index = y as usize * 320 + x as usize;
        tile.pixels_mut()[0] = map.pixels()[index];
        tile.fill_path(
            path,
            paint,
            FillRule::Winding,
            Transform::from_translate(-(x as f32), -(y as f32)),
            None,
        );
        map.pixels_mut()[index] = tile.pixels()[0];
    }
}
#[test]
fn sparse_gradient_preserves_existing_pixels_and_duplicate_sites() {
    let style = r#"{"args":[160,100,0,160,100,72],"stops":[[0,"rgba(0,200,255,0.8)"],[1,"rgba(0,0,20,0)"]]}"#;
    let points: models::Points = (0..1000)
        .map(|i| [((i * 97) % 320) as u16, ((i * 43) % 200) as u16])
        .chain([[160, 100], [160, 100], [232, 100], [0, 0]])
        .collect();
    let mut builder = PathBuilder::new();
    builder.push_circle(160., 100., 72.);
    let path = builder.finish().unwrap();
    let mut full = blank();
    full.fill(Color::from_rgba8(30, 50, 80, 255));
    let mut sparse = full.clone();
    for mode in ["lighter", "source-over", "screen"] {
        let brush = paint(style, 0.8, mode);
        full.fill_path(&path, &brush, FillRule::Winding, Transform::identity(), None);
        sparse_gradient(&mut sparse, &path, &brush, &points);
        for &[x, y] in &points {
            let i = y as usize * 320 + x as usize;
            assert_eq!(sparse.pixels()[i], full.pixels()[i], "{mode} at {x},{y}");
        }
    }
}
pub fn bind(ctx: &Ctx<'_>, surface: &Surface, sites: Option<RasterSites>) -> rquickjs::Result<()> {
    let g = ctx.globals();
    let images = surface.clone();
    g.set(
        "__image",
        Func::from(move |id: usize, data: String| {
            use base64::Engine;
            if id >= 12 || data.len() > 2000000 {
                return;
            }
            let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(data) else {
                return;
            };
            if bytes.len() < 24
                || bytes[16..24]
                    .chunks_exact(4)
                    .any(|b| u32::from_be_bytes(b.try_into().unwrap()) > 1024)
            {
                return;
            }
            if let Ok(img) = Pixmap::decode_png(&bytes) {
                let mut all = images.borrow_mut();
                while all.len() <= id {
                    all.push(blank())
                }
                all[id].draw_pixmap(
                    0,
                    0,
                    img.as_ref(),
                    &PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
            }
        }),
    )?;
    let images = surface.clone();
    g.set(
        "__draw",
        Func::from(
            move |id: usize,
                  path: Vec<f32>,
                  s: String,
                  a: f32,
                  width: f32,
                  op: String,
                  m: Vec<f32>| {
                if id >= 12
                    || m.len() != 6
                    || path.len() > 200000
                    || !m
                        .iter()
                        .chain(&path)
                        .all(|x| x.is_finite() && x.abs() < 1e7)
                {
                    return;
                }
                if id == 0 && width > 0. && m == [1., 0., 0., 1., 0., 0.] {
                    if let Some(sites) = &sites {
                        if let Some(points) = sites.borrow().as_ref() {
                            if line_misses_sites(&path, width, points) {
                                return;
                            }
                        }
                    }
                }
                let mut all = images.borrow_mut();
                while all.len() <= id {
                    all.push(blank())
                }
                let map = &mut all[id];
                let p = paint(&s, a, &op);
                let tr = Transform::from_row(m[0], m[1], m[2], m[3], m[4], m[5]);
                let mut b = PathBuilder::new();
                let mut i = 0;
                while i < path.len() {
                    let v = &path[i..];
                    i += match v[0] as u8 {
                        0 if v.len() >= 3 => {
                            b.move_to(v[1], v[2]);
                            3
                        }
                        1 if v.len() >= 3 => {
                            b.line_to(v[1], v[2]);
                            3
                        }
                        2 if v.len() >= 5 => {
                            b.quad_to(v[1], v[2], v[3], v[4]);
                            5
                        }
                        3 if v.len() >= 7 => {
                            b.cubic_to(v[1], v[2], v[3], v[4], v[5], v[6]);
                            7
                        }
                        4 => {
                            b.close();
                            1
                        }
                        5 if v.len() >= 5 => {
                            if let Some(r) = Rect::from_xywh(
                                v[1] + v[3].min(0.),
                                v[2] + v[4].min(0.),
                                v[3].abs(),
                                v[4].abs(),
                            ) {
                                if width == 0. {
                                    map.fill_rect(r, &p, tr, None);
                                    return;
                                }
                                b.push_rect(r)
                            }
                            5
                        }
                        _ => return,
                    };
                }
                if let Some(path) = b.finish() {
                    if width > 0. {
                        map.stroke_path(
                            &path,
                            &p,
                            &Stroke {
                                width: width.min(2048.),
                                ..Default::default()
                            },
                            tr,
                            None,
                        )
                    } else {
                        if id == 0 && s.starts_with('{') && m == [1., 0., 0., 1., 0., 0.] {
                            if let Some(sites) = &sites {
                                if let Some(points) = sites.borrow().as_ref() {
                                    if points.len() <= 512 {
                                        sparse_gradient(map, &path, &p, points);
                                        return;
                                    }
                                }
                            }
                        }
                        map.fill_path(&path, &p, FillRule::Winding, tr, None)
                    }
                }
            },
        ),
    )?;
    let images = surface.clone();
    g.set(
        "__write",
        Func::from(
            move |id: usize, bytes: TypedArray<u8>, x: i32, y: i32, w: i32| {
                if w <= 0 || id >= 12 || x.unsigned_abs() > 8192 || y.unsigned_abs() > 8192 {
                    return;
                }
                let mut all = images.borrow_mut();
                while all.len() <= id {
                    all.push(blank())
                }
                let dst = all[id].pixels_mut();
                if let Some(data) = bytes.as_bytes() {
                    for (i, c) in data.chunks_exact(4).enumerate().take(2073600) {
                        let (u, v) = (x + i as i32 % w, y + i as i32 / w);
                        if (0..320).contains(&u) && (0..200).contains(&v) {
                            dst[(v * 320 + u) as usize] =
                                ColorU8::from_rgba(c[0], c[1], c[2], c[3]).premultiply();
                        }
                    }
                }
            },
        ),
    )?;
    let images = surface.clone();
    g.set(
        "__read",
        Func::from(move |id: usize, x: i32, y: i32, w: i32, h: i32| {
            let all = images.borrow();
            let mut out = Vec::new();
            if let Some(map) = all.get(id) {
                for v in y..y.saturating_add(h.clamp(0, 200)) {
                    for u in x..x.saturating_add(w.clamp(0, 320)) {
                        if (0..320).contains(&u) && (0..200).contains(&v) {
                            let c = map.pixels()[(v * 320 + u) as usize].demultiply();
                            out.extend([c.red(), c.green(), c.blue(), c.alpha()]);
                        } else {
                            out.extend([0u8; 4])
                        }
                    }
                }
            }
            out
        }),
    )?;
    let images = surface.clone();
    g.set(
        "__copy",
        Func::from(move |id: usize, src: usize, args: Vec<f32>, opacity: f32| {
            let mut all = images.borrow_mut();
            if id >= 12 || args.len() < 2 {
                return;
            }
            let Some(image) = all.get(src).cloned() else {
                return;
            };
            while all.len() <= id {
                all.push(blank())
            }
            let d = if args.len() == 8 { 4 } else { 0 };
            let sx = args.get(d + 2).copied().unwrap_or(320.) / 320.;
            let sy = args.get(d + 3).copied().unwrap_or(200.) / 200.;
            all[id].draw_pixmap(
                0,
                0,
                image.as_ref(),
                &PixmapPaint {
                    opacity: opacity.clamp(0., 1.),
                    ..Default::default()
                },
                Transform::from_row(sx, 0., 0., sy, args[d], args[d + 1]),
                None,
            );
        }),
    )?;
    let images = surface.clone();
    g.set(
        "__text",
        Func::from(
            move |id: usize,
                  text: String,
                  x: f32,
                  y: f32,
                  s: String,
                  font: String,
                  align: String| {
                static FONT: OnceLock<Option<fontdue::Font>> = OnceLock::new();
                let Some(face) = FONT.get_or_init(|| {
                    fontdue::Font::from_bytes(
                        fs::read(if cfg!(target_os = "macos") {
                            "/System/Library/Fonts/Supplemental/Arial.ttf"
                        } else {
                            "C:/Windows/Fonts/segoeui.ttf"
                        })
                        .ok()?,
                        Default::default(),
                    )
                    .ok()
                }) else {
                    return;
                };
                let size = font
                    .split("px")
                    .next()
                    .and_then(|v| v.split_whitespace().last()?.parse::<f32>().ok())
                    .unwrap_or(14.)
                    .clamp(1., 200.);
                let mut all = images.borrow_mut();
                let Some(map) = all.get_mut(id) else { return };
                let chars: Vec<_> = text.chars().take(128).collect();
                let total: f32 = chars
                    .iter()
                    .map(|&c| face.metrics(c, size).advance_width)
                    .sum();
                let mut left = x - match align.as_str() {
                    "center" => total / 2.,
                    "right" | "end" => total,
                    _ => 0.,
                };
                let col = color(&s, 1.).to_color_u8();
                for ch in chars {
                    let (m, alpha) = face.rasterize(ch, size);
                    for (i, &a) in alpha.iter().enumerate() {
                        let u = left as i64 + m.xmin as i64 + (i % m.width) as i64;
                        let v = y as i64 - m.ymin as i64 - m.height as i64 + (i / m.width) as i64;
                        if a > 0 && (0..320).contains(&u) && (0..200).contains(&v) {
                            map.pixels_mut()[(v * 320 + u) as usize] =
                                ColorU8::from_rgba(col.red(), col.green(), col.blue(), a)
                                    .premultiply()
                        }
                    }
                    left += m.advance_width;
                }
            },
        ),
    )?;
    Ok(())
}
pub fn surface() -> Surface {
    Rc::new(RefCell::new(vec![blank()]))
}
pub fn sample(images: &Surface, points: &models::Points) -> models::Preview {
    let all = images.borrow();
    points
        .iter()
        .map(|&[x, y]| {
            let c = all[0].pixels()[320 * y as usize + x as usize];
            [c.red(), c.green(), c.blue()]
        })
        .collect()
}

#[test]
fn animation_tracks_key_centers() {
    let image = surface();
    for (i, c) in image.borrow_mut()[0].pixels_mut().iter_mut().enumerate() {
        let x = i % 320;
        *c =
            PremultipliedColorU8::from_rgba((x % 256) as u8, (i / 320) as u8, (x / 256) as u8, 255)
                .unwrap();
    }
    let mut p = Profile::default();
    for (id, _, _) in models::items() {
        let keys = models::shape(&id, layout());
        let frame = sample(&image, &models::centers(&keys, &p));
        for (i, k) in keys.iter().enumerate().filter(|(_, k)| k.w > 0) {
            let x = (k.x + k.w / 2) * 320 / 840;
            let y = (k.y + k.h / 2) * 200 / 252;
            assert_eq!(frame[i], [x as u8, y as u8, (x / 256) as u8], "{id} {i}");
        }
    }
    let keys = models::shape("ortho", layout());
    let [x, y, _] = sample(&image, &models::centers(&keys, &p))[0];
    p.offsets[0] = (84, 63);
    assert_eq!(
        sample(&image, &models::centers(&keys, &p))[0],
        [x + 32, y + 50, 0]
    );
}
