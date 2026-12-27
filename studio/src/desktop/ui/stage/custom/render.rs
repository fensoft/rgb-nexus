use super::*;
use std::{cell::RefCell, collections::VecDeque, rc::Rc};
use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, Paint, PathBuilder, Pixmap, PixmapPaint, Point,
    RadialGradient, Rect, SpreadMode, Transform,
};

// Dragging a point clones the scene, but shares its immutable PNG. Keep at
// most one full scene of decoded artwork; never decode in the render loop.
type Images = VecDeque<(Arc<str>, Option<Rc<Pixmap>>)>;
thread_local! { static CACHE: RefCell<Images> = RefCell::new(VecDeque::new()); }

pub(in super::super) fn clear_images() {
    CACHE.with_borrow_mut(|cache| cache.clear());
}

fn image(custom: &Custom) -> Option<Rc<Pixmap>> {
    if custom.png.is_empty() {
        return None;
    }
    CACHE.with_borrow_mut(|cache| {
        let entry = if let Some(i) = cache
            .iter()
            .position(|(key, _)| Arc::ptr_eq(key, &custom.png))
        {
            cache.remove(i).unwrap()
        } else {
            (custom.png.clone(), asset::decode(custom).map(Rc::new))
        };
        let result = entry.1.clone();
        cache.push_front(entry);
        cache.truncate(scene::MAX_DEVICES);
        result
    })
}

pub(super) fn pose(item: &Item, (x, y, w, h): Box2) -> Transform {
    let [a, b] = item.local(0., 0.);
    let [u, v] = item.local(1., 0.);
    let [s, t] = item.local(0., 1.);
    let (w, h) = (w as f32, h as f32);
    Transform::from_row(
        (u - a) * w,
        (v - b) * h,
        (s - a) * w,
        (t - b) * h,
        x as f32 + a * w,
        y as f32 + b * h,
    )
}

pub(crate) fn draw_virtual(
    c: &Canvas,
    (x, y, w, h): Box2,
    item: &Item,
    tile: Option<&workspace::Tile>,
    frame: &[[u8; 3]],
    glow: bool,
) {
    if let Some((map, margin)) = raster(w, h, item, tile, frame, glow) {
        c.rgba(x - margin, y - margin, w + 2 * margin, h + 2 * margin, &map);
    }
}

pub(super) fn raster(
    w: i32,
    h: i32,
    item: &Item,
    tile: Option<&workspace::Tile>,
    frame: &[[u8; 3]],
    glow: bool,
) -> Option<(Pixmap, i32)> {
    let custom = item.custom.as_ref()?;
    if w <= 0 || h <= 0 {
        return None;
    }
    let scale = (1600. / w.max(h) as f32)
        .min((560_000. / (w as f32 * h as f32)).sqrt())
        .min(1.);
    let scaled = |v: i32| (v as f32 * scale).round().max(1.) as i32;
    let (bw, bh) = (scaled(w), scaled(h));
    let radius = (0.09 * (bw as f32 * bh as f32 / item.count.max(1) as f32).sqrt()).clamp(1.25, 7.);
    let pad = (radius * if glow { 3. } else { 1. } + 2.).ceil() as i32;
    let mut map = Pixmap::new((bw + 2 * pad) as u32, (bh + 2 * pad) as u32)?;
    let transform = pose(item, (pad, pad, bw, bh));
    let mut paint = Paint::default();
    if let Some(art) = image(custom) {
        map.draw_pixmap(
            0,
            0,
            art.as_ref().as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..Default::default()
            },
            transform.pre_scale(1. / art.width() as f32, 1. / art.height() as f32),
            None,
        );
    } else {
        paint.set_color_rgba8(37, 49, 65, 200);
        map.fill_rect(
            Rect::from_xywh(0., 0., 1., 1.).unwrap(),
            &paint,
            transform,
            None,
        );
    }
    for k in 0..custom.points.len() {
        let [u, v] = custom.point(k);
        let mut pt = Point::from_xy(u, v);
        transform.map_point(&mut pt);
        let [r, g, b] = tile
            .and_then(|t| t.samples.get(k).map(|s| s.color(frame, t.gain)))
            .unwrap_or([68, 87, 109]);
        let core = Color::from_rgba8(r, g, b, 255);
        // Subpixel detail does not justify thousands of unique radial
        // shaders. Keep both the halo and the core in a bounded raster.
        if item.count > 768 {
            let mut spot = |r: f32, ink: Color| {
                if let Some(rect) = Rect::from_xywh(pt.x - r, pt.y - r, r * 2., r * 2.) {
                    paint.set_color(ink);
                    map.fill_rect(rect, &paint, Transform::identity(), None);
                }
            };
            if glow {
                spot(radius * 2., Color::from_rgba8(r, g, b, 55));
            }
            spot(radius, core);
            continue;
        }
        let reach = radius * if glow { 3. } else { 1. } + 0.8;
        if let Some(path) = PathBuilder::from_circle(pt.x, pt.y, reach) {
            // A thin dark bezel keeps dark LEDs visible over pale silhouettes.
            let mut stops = vec![
                GradientStop::new(0., core),
                GradientStop::new(radius * 0.85 / reach, core),
                GradientStop::new(radius / reach, Color::from_rgba8(10, 17, 26, 240)),
            ];
            if glow {
                stops.push(GradientStop::new(0.45, Color::from_rgba8(r, g, b, 110)));
                stops.push(GradientStop::new(1., Color::TRANSPARENT));
            }
            if let Some(shader) =
                RadialGradient::new(pt, pt, reach, stops, SpreadMode::Pad, Transform::identity())
            {
                paint.shader = shader;
                map.fill_path(
                    &path,
                    &paint,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
    }
    let margin = (pad as f32 / scale).round() as i32;
    Some((map, margin))
}
