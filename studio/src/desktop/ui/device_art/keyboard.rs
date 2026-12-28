//! Key geometry stays in the same 840×252 space as model calibration.
use super::*;
use i_slint_common::sharedfontdb::{fontdb, ttf_parser, FONT_DB};
use std::{cell::RefCell, collections::HashMap};

// Keep paths and glyph metrics in logical device space. Only the final
// transform depends on display density and on the visible part of the board.
pub(super) fn viewport(
    item: &Item,
    (x, y, bw, bh): Box2d,
    (cx, cy, cw, ch): Box2d,
    density: f32,
    glow: bool,
) -> Option<(Art, Box2d)> {
    let (w, h, pose) = Art::projection(item, bw as f32, bh as f32);
    let step = if glow {
        (w.min(h) * 0.12).round().clamp(2., 9.) as i32
    } else {
        0
    };
    // Include the blur neighbourhood even when the plate crosses a clip edge.
    let margin = step * 4;
    let left = x.max(cx) - margin;
    let top = y.max(cy) - margin;
    let width = (x + bw).min(cx + cw) + margin - left;
    let height = (y + bh).min(cy + ch) + margin - top;
    if width <= margin || height <= margin {
        return None;
    }
    let pixels = |n: i32| (n as f32 * density).ceil() as u32;
    let map = Pixmap::new(pixels(width), pixels(height))?;
    let pose = pose
        .post_translate((x - left) as f32, (y - top) as f32)
        .post_scale(
            map.width() as f32 / width as f32,
            map.height() as f32 / height as f32,
        );
    let art = Art {
        map,
        pose,
        w,
        h,
        pad: 0,
        glow_step: pixels(step),
        scale: density,
    };
    Some((art, (left, top, width, height)))
}

pub(super) fn cap(art: &Art, k: &Key, offset: (i32, i32)) -> [f32; 4] {
    let edge = (art.h.min(art.w) * 0.049).min(art.w * 0.042);
    let sx = (art.w - 2. * edge) / 840.;
    let sy = (art.h - 2. * edge) / 252.;
    [
        edge + (k.x + offset.0).clamp(0, 840 - k.w) as f32 * sx,
        edge + (k.y + offset.1).clamp(0, 252 - k.h) as f32 * sy,
        k.w as f32 * sx,
        k.h as f32 * sy,
    ]
}

pub(super) fn draw(
    art: &mut Art,
    keys: &[Key],
    board: Option<&bindings::Board>,
    offsets: &[(i32, i32)],
    colors: &[u32],
) {
    let (w, h) = (art.w, art.h);
    let r = h.min(w) * 0.07;
    let rim = (r * 0.15).min(2.);
    art.static_layer(1, |art| {
        art.fill(
            &rounded(0., 0., w, h, r),
            gradient((0., 0.), (0., h), &[0x566373, 0x293340, 0x0b0e14, 0x343e4a]),
        );
        art.fill(
            &rounded(rim, rim, w - 2. * rim, h - 2. * rim, r - rim),
            gradient((0., 0.), (w, h), &[0x29313e, 0x10151e, 0x191f2b]),
        );
    });
    let mut addressed = vec![None; keys.len()];
    if let Some(b) = board {
        for (i, key) in b.keys.iter().enumerate() {
            if let Some(slot) = key.and_then(|k| addressed.get_mut(k)) {
                *slot = Some(i);
            }
        }
    }
    for (i, k) in keys.iter().enumerate().filter(|(_, k)| k.w > 0 && k.h > 0) {
        let bounds = cap(art, k, offsets.get(i).copied().unwrap_or_default());
        let index = if board.is_some() {
            addressed[i]
        } else {
            Some(i)
        };
        let light = index.and_then(|j| colors.get(j).copied()).unwrap_or(UNLIT);
        keycap(art, bounds, light, &k.name);
    }
}

fn keycap(art: &mut Art, [x, y, w, h]: [f32; 4], led: u32, name: &str) {
    let size = w.min(h);
    let r = size * 0.19;
    let bezel = size * 0.085;
    let cap = rounded(x, y, w, h, r);
    if size < 5. {
        art.fill(&cap, solid(mix(0x171e29, led, 72)));
        return;
    }
    // Light escapes between the raised cap and the switch plate. The
    // thicker front bevel gives the rows depth even without printed legends.
    let edge = gradient(
        (x, y),
        (x, y + h),
        &[
            mix(0x6a7280, led, 55),
            mix(0x1c2432, led, 64),
            led,
            mix(0x202633, led, 73),
        ],
    );
    art.fill(&cap, edge);
    let face = rounded(
        x + bezel,
        y + bezel * 0.75,
        w - 2. * bezel,
        h - 2.8 * bezel,
        r * 0.74,
    );
    let c = if size < 12. { 35 } else { 23 };
    art.fill(
        &face,
        gradient(
            (x, y),
            (x, y + h),
            &[
                mix(0x424a58, led, c),
                mix(0x222936, led, c),
                mix(0x101620, led, c + 6),
            ],
        ),
    );
    if size >= 13. {
        let ink = mix(0xe4ecf7, led, 21);
        let label = match name {
            "Space" | "Espace" => "",
            "Backspace" | "Retour" => "←",
            "Enter" | "Entrée" if w < 32. => "Ent",
            "Pause" if w < 30. => "Pau",
            "Début" if w < 30. => "Déb",
            _ => name,
        };
        if label.is_empty() {
            art.fill(
                &rounded(x + w * 0.41, y + h * 0.55, w * 0.18, h * 0.055, r),
                solid(mix(led, ink, 40)),
            );
        } else {
            legend(
                art,
                label,
                x + w * 0.5,
                y + h * 0.42,
                w - 3. * bezel,
                h,
                ink,
            );
        }
    }
}

// Store unscaled outlines, not bitmaps per size, per color or per angle.
// This also avoids a separate Slint text node (and clip) for each key.
#[derive(Default)]
struct Outline(PathBuilder);
impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, -y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, -y);
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to(a, -b, x, -y);
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.cubic_to(a, -b, c, -d, x, -y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

fn outline(text: &str) -> Option<Path> {
    FONT_DB.with_borrow(|db| {
        let id = db.query_with_family(
            fontdb::Query {
                weight: fontdb::Weight::SEMIBOLD,
                ..Default::default()
            },
            None,
        )?;
        db.with_face_data(id, |data, index| {
            let face = ttf_parser::Face::parse(data, index).ok()?;
            let mut line = PathBuilder::new();
            let mut left = 0.;
            for ch in text.chars() {
                let id = face.glyph_index(ch)?;
                let mut glyph = Outline::default();
                face.outline_glyph(id, &mut glyph);
                if let Some(path) = glyph.0.finish() {
                    line.push_path(&path.transform(Transform::from_translate(left, 0.))?);
                }
                left += face.glyph_hor_advance(id)? as f32;
            }
            line.finish()?.transform(Transform::from_scale(
                1. / face.units_per_em() as f32,
                1. / face.units_per_em() as f32,
            ))
        })?
    })
}

fn legend(art: &mut Art, text: &str, x: f32, y: f32, w: f32, h: f32, color: u32) {
    thread_local! { static LABELS: RefCell<HashMap<String, Option<Path>>> = RefCell::new(HashMap::new()); }
    LABELS.with_borrow_mut(|labels| {
        if !labels.contains_key(text) {
            labels.insert(text.to_owned(), outline(text));
        }
        let Some(path) = labels[text].as_ref() else {
            return;
        };
        let b = path.bounds();
        // Tall keys should use the row's type size, not a fixed pixel cap.
        let size = (h.min(art.h / 6.) * 0.54).min(w / b.width());
        if size < 6.2 {
            return;
        }
        let tx = x - size * (b.left() + b.right()) * 0.5;
        let ty = y - size * (b.top() + b.bottom()) * 0.5;
        let pose = art.pose.pre_translate(tx, ty).pre_scale(size, size);
        art.map.fill_path(
            path,
            &Paint {
                shader: solid(color),
                ..Default::default()
            },
            FillRule::Winding,
            pose,
            None,
        );
    });
}
