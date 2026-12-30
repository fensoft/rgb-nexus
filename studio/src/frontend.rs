//! Slint window events and retained scene updates.
use super::*;
use crate::platform;
use slint::{
    Color, ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, Timer, TimerMode,
    VecModel,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[path = "window.rs"]
mod window;
use window::*;

// Slint 1.12's software renderer opens and maps file-backed fonts for every
// text measurement and paint. Cache just the two weights used in the scene,
// before any Slint component has retained a face ID. Leave large collections
// and explicit font overrides to Slint.
fn cache_ui_fonts() {
    use i_slint_common::sharedfontdb::{fontdb, FONT_DB};
    FONT_DB.with_borrow_mut(|db| {
        if !db.default_font_family_ids.is_empty() {
            return;
        }
        for weight in [fontdb::Weight::NORMAL, fontdb::Weight::SEMIBOLD] {
            let query = fontdb::Query {
                weight,
                ..Default::default()
            };
            let Some(id) = db.query_with_family(query, None) else {
                continue;
            };
            let Some(mut face) = db.face(id).cloned() else {
                continue;
            };
            if !matches!(face.source, fontdb::Source::File(_)) {
                continue;
            }
            let Some(Some(bytes)) = db.with_face_data(id, |data, _| {
                (data.len() <= 2 * 1024 * 1024).then(|| data.to_vec())
            }) else {
                continue;
            };
            face.source = fontdb::Source::Binary(Arc::new(bytes));
            let fonts = db.make_mut();
            fonts.remove_face(id);
            fonts.push_face_info(face);
        }
    });
}

#[derive(Default)]
pub(super) struct Canvas {
    pub(super) app_icon: Image,
    pub(super) pixels_per_unit: f32,
    items: RefCell<Vec<Node>>,
    previous: Option<Rc<VecModel<Node>>>,
    effect_preview: Cell<Option<(usize, usize)>>,
    animated_nodes: RefCell<Vec<usize>>,
}
fn color(value: u32) -> Color {
    Color::from_argb_encoded(0xff000000 | value)
}
// Do not rely on Segoe symbol glyphs or platform emoji substitution.
pub(super) fn symbol(s: &str) -> &'static str {
    match s {
        "🚀"=>"M7 12 Q11 3 22 2 Q21 13 12 17 Z M9 9 H6 L2 13 L7 12 M15 15 V18 L11 22 L12 17 M17 9 A2 2 0 1 1 13 9 A2 2 0 1 1 17 9 Z M7 16 Q4 16 3 21 Q8 20 8 17",
        "🐢"=>"M2 15 Q3 5 10 5 Q16 5 18 15 Z M17 12 Q22 6 23 12 Q23 16 18 15 M5 15 L4 19 H7 L9 15 M13 15 L14 19 H17 L16 15 M6 7 L8 11 H12 L14 7 M8 11 L6 15 M12 11 L14 15",
        "⏳"=>"M4 3 H20 M4 21 H20 M6 3 Q6 9 12 12 Q18 15 18 21 M18 3 Q18 9 12 12 Q6 15 6 21 M8 7 H16 M9 18 H15",
        "⚡"=>"M14 2 L4 14 H11 L10 22 L20 10 H13 Z",
        "✧"=>"M10 3 Q11 12 20 13 Q11 14 10 23 Q9 14 1 13 Q9 12 10 3 Z M19 1 V9 M15 5 H23",
        "▱"=>"M2 7 L12 2 L22 7 L12 12 Z M2 12 L12 17 L22 12 M2 17 L12 22 L22 17",
        "◷"=>"M12 2 A10 10 0 1 1 11.99 2 Z M12 6 V12 L16 14",
        "◉"=>"M2 12 Q12 -2 22 12 Q12 26 2 12 Z M15 12 A3 3 0 1 1 9 12 A3 3 0 1 1 15 12",
        "◌"=>"M3 3 L21 21 M3 12 Q6 8 8 8 M11 5 Q18 6 22 12 L20 15 M3 12 Q9 21 16 17",
        "🔒"=>"M5 10 H19 V21 H5 Z M8 10 V7 A4 4 0 0 1 16 7 V10 M12 14 V17",
        "🔓"=>"M5 10 H19 V21 H5 Z M8 10 V7 A4 4 0 0 1 16 7 M12 14 V17",
        "↶"=>"M3 11 L9 5 M3 11 L9 17 M4 11 H15 Q21 11 21 17 V19",
        "↷"=>"M21 11 L15 5 M21 11 L15 17 M20 11 H9 Q3 11 3 17 V19",
        "⌄"=>"M6 9 L12 15 L18 9",
        "🖱"=>"M5 9 A7 7 0 0 1 19 9 V15 A7 7 0 0 1 5 15 Z M12 2 V9 M5 10 H19",
        "🌡"=>"M9 14 V5 A3 3 0 0 1 15 5 V14 A5 5 0 1 1 9 14 M12 8 V19 M17 6 H21 M17 10 H20",
        "🎮"=>"M8 5 H16 Q20 5 21 12 L22 18 Q21 22 17 18 L15 15 H9 L7 18 Q3 22 2 18 L3 12 Q4 5 8 5 Z M5 10 H11 M8 7 V13 M15 11 H17 M17 9 H19",
        "♫"=>"M9 17 V5 L20 3 V15 M9 17 A3 3 0 1 1 8.99 17 M20 15 A3 3 0 1 1 19.99 15",
        "■"=>"M4 4 H20 V20 H4 Z M7 7 H17 V17 H7 Z",
        "↻"=>"M20 6 V12 H14 M20 12 A8 8 0 1 0 17 18",
        "★"|"☆"=>"M12 2 L15 8.6 L22 9.5 L16.8 14.5 L18 22 L12 18.4 L6 22 L7.2 14.5 L2 9.5 L9 8.6 Z",
        "⚙"=>"M10 2 H14 L15 5 L17 6 L20 5 L22 9 L19.7 11 V13 L22 15 L20 19 L17 18 L15 19 L14 22 H10 L9 19 L7 18 L4 19 L2 15 L4.3 13 V11 L2 9 L4 5 L7 6 L9 5 Z M12 8 A4 4 0 1 1 11.99 8 Z",
        "⌨"=>"M1 5 H23 V19 H1 Z M4 9 H6 M9 9 H11 M14 9 H16 M18 9 H20 M4 12 H6 M9 12 H11 M14 12 H16 M18 12 H20 M7 15 H17",
        "◈"=>"M12 1 L23 12 L12 23 L1 12 Z M12 7 L17 12 L12 17 L7 12 Z",
        "▦"=>"M3 3 H21 V21 H3 Z M3 9 H21 M3 15 H21 M9 3 V21 M15 3 V21",
        "▣"=>"M2 4 H22 V18 H2 Z M8 21 H16 M12 18 V21 M6 13 L10 9 L14 13 L18 9",
        "☼"=>"M12 7 A5 5 0 1 1 11.99 7 Z M12 1 V5 M12 19 V23 M1 12 H5 M19 12 H23 M4 4 L7 7 M17 17 L20 20 M4 20 L7 17 M17 7 L20 4",
        _=>""
    }
}

impl Canvas {
    pub(super) fn begin_effect_preview(&self) {
        let start = self.items.borrow().len();
        self.effect_preview.set(Some((start, start)));
    }

    pub(super) fn end_effect_preview(&self) {
        if let Some((start, _)) = self.effect_preview.get() {
            self.effect_preview
                .set(Some((start, self.items.borrow().len())));
        }
    }
    pub(super) fn clipped(&self, bounds: (i32, i32, i32, i32), draw: impl FnOnce()) {
        let start = self.items.borrow().len();
        draw();
        let mut nodes = self.items.borrow_mut();
        let (x, y, w, h) = bounds;
        for node in &mut nodes[start..] {
            let left = x.max(node.x);
            let top = y.max(node.y);
            let right = (x + w).min(node.x + node.w);
            let bottom = (y + h).min(node.y + node.h);
            if left >= right || top >= bottom {
                *node = Node::default();
                continue;
            }
            if (right - left, bottom - top) != (node.w, node.h) {
                node.crop_x = left - node.x;
                node.crop_y = top - node.y;
                node.crop_w = right - left;
                node.crop_h = bottom - top;
            }
        }
    }

    pub(super) fn image_asset(&self, x: i32, y: i32, w: i32, h: i32, bitmap: Image) {
        self.items.borrow_mut().push(Node {
            x,
            y,
            w,
            h,
            size: -1,
            bitmap,
            ..Default::default()
        });
    }
    pub(super) fn rgba(&self, x: i32, y: i32, w: i32, h: i32, map: &tiny_skia::Pixmap) {
        let mut pixels = SharedPixelBuffer::<slint::Rgba8Pixel>::new(map.width(), map.height());
        pixels.make_mut_bytes().copy_from_slice(map.data());
        self.items.borrow_mut().push(Node {
            x,
            y,
            w,
            h,
            size: -1,
            bitmap: Image::from_rgba8_premultiplied(pixels),
            ..Default::default()
        });
    }
    pub(super) fn rect(&self, x: i32, y: i32, w: i32, h: i32, radius: i32, c: u32) {
        self.items.borrow_mut().push(Node {
            x,
            y,
            w,
            h,
            radius,
            ink: color(c),
            ..Default::default()
        });
    }

    pub(super) fn text(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        size: i32,
        c: u32,
        s: &str,
        center: bool,
    ) {
        let path = symbol(s);
        if !path.is_empty() {
            // Software renderer 1.12 has no Path support. Parse each small SVG once.
            thread_local! { static ICONS:RefCell<std::collections::HashMap<(char,u32),Image>>=RefCell::new(Default::default()); }
            let bitmap=ICONS.with_borrow_mut(|icons|icons.entry((s.chars().next().unwrap(),c)).or_insert_with(||{
                let fill=if s=="★"{format!("#{c:06x}")}else{"none".into()};
                let svg=format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24"><path d="{path}" fill="{fill}" stroke="#{c:06x}" stroke-width="1.8" stroke-linejoin="round"/></svg>"##);
                Image::load_from_svg_data(svg.as_bytes()).expect("valid icon")
            }).clone());
            self.items.borrow_mut().push(Node {
                x: x + (w - size) / 2,
                y: y + (h - size) / 2,
                w: size,
                h: size,
                size: -1,
                bitmap,
                ..Default::default()
            });
        } else {
            self.literal_text(x, y, w, h, size, c, tr(s), center);
        }
    }
    // Physical key legends already belong to the selected keyboard layout.
    pub(super) fn literal_text(
        &self, x: i32, y: i32, w: i32, h: i32, size: i32, c: u32, s: &str, center: bool,
    ) {
        self.items.borrow_mut().push(Node {
            x, y, w, h, size,
            ink: color(c),
            label: s.into(),
            center,
            ..Default::default()
        });
    }
    pub(super) fn label(&self, x: i32, y: i32, w: i32, size: i32, c: u32, s: &str) {
        self.text(x, y, w, 32, size, c, s, false);
    }
    pub(super) fn button(&self, x: i32, y: i32, w: i32, s: &str, on: bool) {
        self.rect(x, y, w, 36, 13, if on { MINT } else { 0x272d37 });
        self.text(x, y, w, 36, 15, if on { BG } else { WHITE }, s, true);
    }
    pub(super) fn bitmap(&self, x: i32, y: i32, w: i32, h: i32, iw: i32, ih: i32, pixels: &[u32]) {
        // Keep only the visible page. A new Image handle would invalidate
        // every thumbnail on every preview tick, even with identical pixels.
        let slot = self.items.borrow().len();
        if let Some(old) = self
            .previous
            .as_ref()
            .and_then(|model| model.row_data(slot))
        {
            if old.size < 0
                && (old.x, old.y, old.w, old.h) == (x, y, w, h)
                && old.bitmap.to_rgb8().is_some_and(|buf| {
                    buf.width() == iw as u32
                        && buf.height() == ih as u32
                        && buf.as_slice().iter().zip(pixels).all(|(p, &v)| {
                            [p.r, p.g, p.b] == [(v >> 16) as u8, (v >> 8) as u8, v as u8]
                        })
                })
            {
                self.items.borrow_mut().push(old);
                return;
            }
        }
        let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(iw as u32, ih as u32);
        for (dst, src) in buf.make_mut_slice().iter_mut().zip(pixels) {
            *dst = Rgb8Pixel::new((src >> 16) as u8, (src >> 8) as u8, *src as u8);
        }
        self.items.borrow_mut().push(Node {
            x,
            y,
            w,
            h,
            size: -1,
            bitmap: Image::from_rgb8(buf),
            ..Default::default()
        });
    }

    pub(super) fn animated_bitmap(
        &self, x: i32, y: i32, w: i32, h: i32, iw: i32, ih: i32, pixels: &[u32],
    ) {
        self.animated_nodes
            .borrow_mut()
            .push(self.items.borrow().len());
        self.bitmap(x, y, w, h, iw, ih, pixels);
    }
}
pub(super) fn about_logo(c: &Canvas) {
    let (w, h, pixels) = about_pixels();
    c.bitmap(236, 451, 56 * w / h, 56, *w, *h, pixels);
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[path = "dialog.rs"]
mod dialog;
use dialog::Edit;

struct Session {
    app: App,
    model: Rc<VecModel<Node>>,
    parts: Rc<VecModel<ScenePart>>,
    layers: Vec<SceneLayer>,
    use_layers: bool,
    edit: Edit,
    last_draw: Instant,
    last_preview: models::Preview,
    last_scroll: Option<Instant>,
}

struct SceneLayer {
    start: usize,
    end: usize,
    cached: bool,
    model: Rc<VecModel<Node>>,
}

impl SceneLayer {
    fn part(&self) -> ScenePart {
        ScenePart {
            items: self.model.clone().into(),
            cached: self.cached,
        }
    }
}

thread_local! {
    static PLATFORM_TIMER: RefCell<std::rc::Weak<Timer>> = const { RefCell::new(std::rc::Weak::new()) };
}

fn install_platform_waker(timer: &Rc<Timer>) {
    PLATFORM_TIMER.with_borrow_mut(|slot| *slot = Rc::downgrade(timer));
}

pub(crate) fn wake_platform_events() {
    PLATFORM_TIMER.with_borrow(|slot| {
        if let Some(timer) = slot.upgrade() {
            timer.set_interval(Duration::from_millis(1));
        }
    });
}

fn scene_size(w: i32, h: i32) -> (i32, i32) {
    if w < W || h < H {
        (W, H)
    } else {
        // Keep the same coordinate system for rendering and hit testing.
        let zoom = (w as f64 / 1440.).min(h as f64 / 900.).max(1.);
        (
            (w as f64 / zoom).round() as i32,
            (h as f64 / zoom).round() as i32,
        )
    }
}

fn preview_interval(visible: bool, animated: bool, focused: bool) -> Duration {
    Duration::from_millis(if !visible {
        500
    } else if animated && !focused {
        66
    } else if animated {
        33
    } else {
        80
    })
}

fn experimental_layers_allowed(requested: bool, partial_rendering: bool) -> bool {
    // Slint 1.12 can cache an incomplete layer when its first paint is clipped
    // by the partial renderer. Keep the existing renderer for that combination.
    requested && !partial_rendering
}

fn same_scene_node(a: &Node, b: &Node) -> bool {
    // Slint's empty Image does not compare equal even to another empty Image.
    // Rectangles and text never draw that field, so do not invalidate them.
    (a.x, a.y, a.w, a.h, a.radius, a.crop_x, a.crop_y, a.crop_w, a.crop_h)
        == (b.x, b.y, b.w, b.h, b.radius, b.crop_x, b.crop_y, b.crop_w, b.crop_h)
        && a.size == b.size
        && a.ink == b.ink
        && a.label == b.label
        && a.center == b.center
        && (a.size >= 0 || a.bitmap == b.bitmap)
}

fn scene_segments(
    total: usize,
    preview: (usize, usize),
    animated: &[usize],
) -> Option<Vec<(usize, usize, bool)>> {
    if preview.0 > preview.1 || preview.1 > total || animated.iter().any(|&i| i >= total) {
        return None;
    }
    let mut spans = Vec::with_capacity(animated.len() + 1);
    if preview.0 != preview.1 {
        spans.push(preview);
    }
    spans.extend(animated.iter().map(|&i| (i, i + 1)));
    spans.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(spans.len());
    for (start, end) in spans {
        if let Some(last) = merged.last_mut().filter(|last| start <= last.1) {
            last.1 = last.1.max(end);
        } else {
            merged.push((start, end));
        }
    }
    let mut result = Vec::with_capacity(merged.len() * 2 + 1);
    let mut start = 0;
    for (left, right) in merged {
        if start < left {
            result.push((start, left, true));
        }
        result.push((left, right, false));
        start = right;
    }
    if start < total {
        result.push((start, total, true));
    }
    Some(result)
}

fn sync_full_scene(model: &VecModel<Node>, nodes: Vec<Node>, images_only: bool) {
    if model.row_count() != nodes.len() {
        model.set_vec(nodes);
        return;
    }
    for (i, node) in nodes.into_iter().enumerate() {
        if images_only && node.size >= 0 {
            continue;
        }
        if model
            .row_data(i)
            .as_ref()
            .is_none_or(|old| !same_scene_node(old, &node))
        {
            model.set_row_data(i, node);
        }
    }
}

impl Session {
    fn new(ui: &Studio, app: App) -> Self {
        let session = Self::detached(app);
        session.bind(ui);
        session
    }

    fn bind(&self, ui: &Studio) {
        ui.set_cache_text(cfg!(target_os = "macos"));
        ui.set_scene(self.model.clone().into());
        ui.set_scene_parts(self.parts.clone().into());
        ui.set_logical_w(self.app.layout.w);
        ui.set_logical_h(self.app.layout.h);
    }

    fn detached(app: App) -> Self {
        Self {
            app,
            model: Rc::new(VecModel::default()),
            parts: Rc::new(VecModel::default()),
            layers: Vec::new(),
            use_layers: experimental_layers_allowed(
                std::env::var_os("NEXUS_STATIC_LAYERS").is_some(),
                cfg!(target_os = "macos")
                    && std::env::var_os("SLINT_SKIA_PARTIAL_RENDERING").is_some(),
            ),
            edit: Edit::None,
            last_draw: Instant::now(),
            last_preview: Vec::new(),
            last_scroll: None,
        }
    }

    fn draw(&mut self, ui: &Studio) {
        let app = &mut self.app;
        if app.editing_stage() && ui.window().is_fullscreen() != app.stage.full {
            ui.window().set_fullscreen(app.stage.full);
        }
        let (w, h) = scene_size(ui.get_client_w(), ui.get_client_h());
        if (w, h) != (app.layout.w, app.layout.h) {
            let p = &app.shared.lock().unwrap().p;
            let first = app.page * app.layout.count();
            let anchor = app
                .ids(p)
                .iter()
                .position(|&i| app.selected_id(p, i))
                .filter(|i| i / app.layout.count() == app.page)
                .unwrap_or(first);
            let field = app.field_page * app.fields_per_page();
            app.layout = Layout { w, h };
            app.page = anchor / app.layout.count();
            app.field_page = field / app.fields_per_page();
            app.hover = -1;
            ui.set_logical_w(w);
            ui.set_logical_h(h);
        }
        if app.tab == 0 {
            app.sync_fields();
        }
        let search = {
            let state = app.shared.lock().unwrap();
            let p = &state.p;
            if app.tab == 2 && app.games.open {
                Some((&app.games.query, false))
            } else if app.tab != 0 || app.picker.is_some() || app.palette.active {
                None
            } else if app.typing_active(p) {
                Some((&app.search.typing, false))
            } else if !app.layers.open {
                // Manual editing and macOS audio have their own header action.
                let footer = p.is_manual();
                #[cfg(target_os = "macos")]
                let footer = footer || app.audio_button(p);
                Some((&app.search.effects, footer))
            } else {
                None
            }
        };
        ui.set_filters_open(app.filters.open);
        if let Some((query, footer)) = search {
            let l = app.layout;
            let (x, y, width) = if app.tab == 2 {
                (635, 19, l.w - 900)
            } else if footer {
                (212 + l.width() / 2 + 110, l.h - 94, l.width() / 2 - 110)
            } else {
                let x = l.header_search_x();
                (x, 19, l.panel() - 30 - x)
            };
            ui.set_search_x(x);
            ui.set_search_y(y);
            ui.set_search_width(width);
            ui.set_search_hint(tr(if app.tab == 2 { "Jeu ou API RGB" } else { "Rechercher" }).into());
            if ui.get_search_query().as_str() != query.as_str() {
                ui.set_search_query(query.as_str().into());
            }
        } else {
            ui.set_search_width(0);
        }
        let physical = ui.window().size();
        let canvas = Canvas {
            app_icon: ui.get_app_icon(),
            pixels_per_unit: (physical.width as f32 / w as f32)
                .min(physical.height as f32 / h as f32).max(1.),
            previous: Some(self.model.clone()),
            items: RefCell::new(Vec::with_capacity(self.model.row_count())),
            effect_preview: Cell::new(None),
            animated_nodes: RefCell::new(Vec::new()),
        };
        app.badges.borrow_mut().clear();
        app.draw(&canvas);
        app.cache_tip(&canvas);
        let range = canvas.effect_preview.get();
        let animated = canvas.animated_nodes.into_inner();
        let nodes = canvas.items.into_inner();
        let segments = range
            .filter(|_| self.use_layers)
            .and_then(|preview| scene_segments(nodes.len(), preview, &animated));
        let split = segments.is_some();
        let images_only = split && ui.get_split_scene();
        if let Some(segments) = segments {
            let changed = self.layers.len() != segments.len()
                || self.layers.iter().zip(&segments).any(|(layer, &(start, end, cached))| {
                    (layer.start, layer.end, layer.cached) != (start, end, cached)
                });
            if changed {
                self.layers = segments
                    .into_iter()
                    .map(|(start, end, cached)| SceneLayer {
                        start,
                        end,
                        cached,
                        model: Rc::new(VecModel::from(nodes[start..end].to_vec())),
                    })
                    .collect();
                self.parts
                    .set_vec(self.layers.iter().map(SceneLayer::part).collect::<Vec<_>>());
            } else {
                for layer in &self.layers {
                    for (i, node) in nodes[layer.start..layer.end].iter().enumerate() {
                        if layer
                            .model
                            .row_data(i)
                            .as_ref()
                            .is_none_or(|old| !same_scene_node(old, node))
                        {
                            layer.model.set_row_data(i, node.clone());
                        }
                    }
                }
            }
        } else if ui.get_split_scene() {
            self.layers.clear();
            self.parts.set_vec(Vec::new());
        }
        if ui.get_split_scene() != split {
            ui.set_split_scene(split);
        }
        sync_full_scene(&self.model, nodes, images_only);
        self.last_draw = Instant::now();
        // A window restored from the macOS menu can retain a pending winit
        // redraw from before it was hidden; explicitly wake presentation.
        ui.window().request_redraw();
    }

    fn press(&mut self, ui: &Studio, x: i32, y: i32, group: bool) {
        let app = &mut self.app;
        if app.picker.is_none() && !app.filters.open {
            match app.tab {
                #[cfg(target_os = "macos")]
                0 if (app.layout.panel() - 238..app.layout.panel() - 30).contains(&x) && (19..55).contains(&y)
                    && app.audio_button(&app.shared.lock().unwrap().p) =>
                {
                    self.edit.audio(ui);
                    return;
                }
                0 if (!app.layers.open || app.layer_settings)
                    && y >= app.field_top()
                    && x >= app.layout.panel() =>
                {
                    if self.edit.parameter(app, ui, x, y) {
                        return;
                    }
                }
                #[cfg(target_os = "macos")]
                2 if !app.games.open && (644..828).contains(&x) && (19..55).contains(&y) => {
                    self.edit.audio(ui);
                    return;
                }
                3 if (362..398).contains(&y)
                    && ((796..916).contains(&x) || (928..1048).contains(&x)) =>
                {
                    self.edit.transfer(app, ui, x >= 928);
                    return;
                }
                3 if (820..1048).contains(&x) && (461..497).contains(&y) => {
                    platform::open_url("https://github.com/fensoft");
                    return;
                }
                5 if app.firmware.open => {}
                5 if app.lamp_device.is_some() => {
                    if lamp_devices::mapping_hit(x, y) {
                        if let Some(f) = keyboards::FAMILIES.iter().find(|f| f.id == "hid") {
                            self.edit.output(ui, f);
                        }
                        return;
                    }
                }
                5 if !app.diagnostics => {
                    let family = {
                        let s = app.shared.lock().unwrap();
                        let rows = keyboards::visible(
                            app.output_page,
                            app.show_all,
                            &s.detected,
                            &s.p.outputs,
                        );
                        output_gear(app.layout, &rows, x, y)
                    };
                    if let Some(f) = family {
                        if f.id == "hid" && app.open_lamps() {
                            return;
                        }
                        self.edit.output(ui, f);
                        return;
                    }
                }
                _ => {}
            }
        }
        let before = app.shared.lock().unwrap().p.clone();
        #[cfg(target_os = "macos")]
        let was_typing = app.typing_active(&before) && before.auto_typing_enabled();
        let access = (app.keyboard_enabled, app.screen_enabled);
        if app.click(x, y, group) {
            let _ = slint::quit_event_loop();
            return;
        }
        app.sync_access(access);
        #[cfg(target_os = "macos")]
        if !was_typing {
            let request = {
                let state = app.shared.lock().unwrap();
                app.typing_active(&state.p) && state.p.auto_typing_enabled()
            };
            if request {
                // macOS still decides whether switch positions are available.
                crate::platform::request_keyboard_access();
            }
        }
        #[cfg(target_os = "macos")]
        {
            let selected_audio = {
                let state = app.shared.lock().unwrap();
                (before.mode != state.p.mode || before.script != state.p.script)
                    && app.audio_button(&state.p)
            };
            if selected_audio && audio::selection().is_none() {
                self.edit.audio(ui);
            }
        }
        if app.drag >= 0 {
            app.moving(x, y);
        } else if app.tab != 6 && app.shared.lock().unwrap().p != before {
            app.save();
        }
    }

    fn key(&mut self, ui: &Studio, text: &str) {
        use slint::platform::Key as K;
        let app = &mut self.app;
        for ch in text.chars() {
            if app.tab == 2 && app.games.open {
                app.games.key(ch);
                continue;
            }
            if app.tab==5 && app.firmware.open {
                app.firmware.key(ch);
                continue;
            }
            if app.tab == 5 && app.lamp_device.is_some() && ch == char::from(K::Escape) {
                app.lamp_device = None;
                continue;
            }
            if app.filters.open {
                if ch == char::from(K::Escape) || ch == char::from(K::Return) {
                    app.filters.open = false;
                }
                continue;
            }
            if app.tab == 6 && app.routines_key(ch) {
                continue;
            }
            if app.tab == 0 && app.layers.open && app.picker.is_none() {
                let before = app.shared.lock().unwrap().p.clone();
                let handled = if app.layer_settings {
                    if ch == char::from(K::Escape) {
                        app.layer_settings = false;
                    }
                    true
                } else if app.palette.active {
                    app.palette_key(ch)
                } else {
                    app.layers_key(ch)
                };
                if app.refresh_screens {
                    app.sync_access((app.keyboard_enabled, app.screen_enabled));
                }
                if before != app.shared.lock().unwrap().p {
                    app.save();
                }
                if !handled && ch == char::from(K::Escape) {
                    if app.shared.lock().unwrap().p.is_manual() {
                        hide(ui);
                    } else {
                        app.layers.close();
                    }
                }
                if !handled && ch == ' ' {
                    toggle_pause(app);
                }
                continue;
            }
            if app.editing_stage() && app.stage_key(ch, false, false) {
                continue;
            }
            let is = |key: K| ch == char::from(key);
            if is(K::Escape) {
                if app.tab == 0 && app.shared.lock().unwrap().p.is_manual() {
                    app.layers.show_stack();
                } else if app.tab == 1 && app.stage.open {
                    app.stage.open = false;
                    app.shared.lock().unwrap().preview_scene = false;
                } else if app.cal.editing {
                    app.end_calibration();
                } else if app.picker.is_some() {
                    app.picker = None;
                } else if app.tab == 4 && app.market.editing {
                    app.market.editing = false;
                } else {
                    hide(ui);
                }
            } else if is(K::Return) {
                if app.picker.is_some() {
                    app.pick_choice(0);
                } else if app.tab == 4 {
                    app.market.editing = false;
                }
            } else if is(K::LeftArrow) || is(K::PageUp) || is(K::RightArrow) || is(K::PageDown) {
                if app.picker.is_some() || matches!(app.tab, 0 | 4) {
                    app.turn(if is(K::LeftArrow) || is(K::PageUp) {
                        -1
                    } else {
                        1
                    });
                }
            } else if is(K::Backspace)
                || (!ch.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&ch))
            {
                let code = if is(K::Backspace) { 8 } else { ch as u32 };
                if let Some(list) = &mut app.picker {
                    list.input(code);
                } else if app.tab == 4 && app.market.editing {
                    app.market.input(code);
                } else if ch == ' ' {
                    toggle_pause(app);
                }
            }
        }
    }
}

fn toggle_pause(app: &App) {
    let mut s = app.shared.lock().unwrap();
    s.paused = !s.paused;
}
fn hide(ui: &Studio) {
    let _ = ui.hide();
    #[cfg(target_os = "macos")]
    platform::hide();
}
fn show(ui: &Studio) -> Result<(), slint::PlatformError> {
    ui.show()?;
    ui.window().set_minimized(false);
    #[cfg(windows)]
    platform::focus(ui.window());
    #[cfg(target_os = "macos")]
    platform::focus();
    Ok(())
}

fn connect(ui: &Studio, session: &Rc<RefCell<Session>>) {
    let state = session.clone();
    let weak = ui.as_weak();
    ui.on_search_edited(move |query| {
        let Some(ui) = weak.upgrade() else { return };
        let mut s = state.borrow_mut();
        if s.app.tab == 2 && s.app.games.open {
            s.app.games.search(query.as_str());
        } else if s.app.layers.open {
            s.app.search_typing(query.as_str());
        } else {
            s.app.search_effects(query.as_str());
        }
        s.draw(&ui);
    });
    let state = session.clone();
    let weak = ui.as_weak();
    ui.on_pointer(move |kind, x, y, group| {
        let Some(ui) = weak.upgrade() else { return };
        if !ui.get_dialog().is_empty() {
            return;
        }
        let Ok(mut s) = state.try_borrow_mut() else {
            return;
        };
        match kind {
            1 => s.press(&ui, x, y, group),
            3 if s.app.editing_stage() => s.app.pan_start(x, y),
            4 if s.app.editing_stage() => s.app.context_stage(x, y),
            2 if s.app.editing_stage() && s.app.drag >= 0 => s.app.stage_release(),
            2 if s.app.drag >= 0 => {
                s.app.drag = -1;
                s.app.save();
            }
            0 => {
                let old = s.app.hover;
                s.app.moving(x, y);
                let redraw = s.app.stage_hover(x, y) | s.app.move_badge(x, y);
                if s.app.drag < 0 && s.app.hover == old && !redraw {
                    return;
                }
            }
            _ => return,
        }
        s.draw(&ui);
    });
    let state = session.clone();
    let weak = ui.as_weak();
    ui.on_typed(move |text| {
        if let Some(ui) = weak.upgrade() {
            let mut s = state.borrow_mut();
            s.key(&ui, &text);
            s.draw(&ui);
        }
    });
    let state = session.clone();
    let weak = ui.as_weak();
    ui.on_wheel(move |x, y, dy| {
        if let Some(ui) = weak.upgrade() {
            let mut s = state.borrow_mut();
            if !ui.get_dialog().is_empty() {
                return;
            }
            if s.app.editing_stage() && dy != 0. {
                s.app
                    .zoom_stage(x, y, if dy > 0. { 1.15 } else { 1. / 1.15 });
                s.draw(&ui);
                return;
            }
            if dy == 0.
                || s.last_scroll
                    .is_some_and(|t| t.elapsed() < Duration::from_millis(110))
            {
                return;
            }
            s.last_scroll = Some(Instant::now());
            let app = &mut s.app;
            let step = if dy > 0. { -1 } else { 1 };
            if app.tab == 2 && app.games.open {
                app.games.turn(step);
            } else if app.tab == 0 && app.layers.open
                && !(app.layer_settings && x >= app.layout.panel())
            {
                if !app.search.typing.trim().is_empty()
                    && app.typing_active(&app.shared.lock().unwrap().p)
                {
                    app.search.turn(step);
                } else {
                    return;
                }
            } else if app.picker.is_none()
                && app.tab == 0
                && x >= app.layout.panel()
                && (app.layer_settings || app.shared.lock().unwrap().p.mode == 2)
            {
                let pages = app.fields.len().div_ceil(app.fields_per_page()).max(1);
                app.field_page = (app.field_page as i32 + step).clamp(0, pages as i32 - 1) as usize;
            } else if app.tab==5 && app.firmware.open {
                app.firmware.scroll(step);
            } else if app.picker.is_some() || matches!(app.tab, 0 | 4) {
                app.turn(step);
            }
            s.draw(&ui);
        }
    });
    let state = session.clone();
    let weak = ui.as_weak();
    ui.on_shortcut(move |key, shift| {
        if let (Some(ui), Some(ch)) = (weak.upgrade(), key.chars().next()) {
            let mut s = state.borrow_mut();
            if s.app.editing_stage() && s.app.stage_key(ch, true, shift) {
                s.draw(&ui);
            }
        }
    });
    let state = session.clone();
    let weak = ui.as_weak();
    ui.on_change(move |i, v| {
        if let Some(ui) = weak.upgrade() {
            state
                .borrow_mut()
                .edit
                .change(&ui, i as usize, v.to_string());
        }
    });
    let state = session.clone();
    let weak = ui.as_weak();
    ui.on_respond(move |ok| {
        if let Some(ui) = weak.upgrade() {
            let mut s = state.borrow_mut();
            if ok {
                let Session { app, edit, .. } = &mut *s;
                if let Err(e) = edit.accept(app, &ui) {
                    ui.set_problem(e.into());
                    return;
                }
            }
            s.edit = Edit::None;
            ui.set_dismiss_label(Default::default());
            ui.set_dialog(Default::default());
            ui.set_color_mode(false);
            ui.set_fields(Default::default());
            ui.set_preview(Default::default());
            s.draw(&ui);
        }
    });
    let weak = ui.as_weak();
    let owner = session.clone();
    ui.window().on_close_requested(move || {
        if owner
            .try_borrow()
            .is_ok_and(|s| !s.app.automation.config.close_to_tray)
        {
            let _ = slint::quit_event_loop();
        } else if let Some(ui) = weak.upgrade() {
            hide(&ui);
        }
        slint::CloseRequestResponse::KeepWindowShown
    });
}

fn headless_window() -> Result<
    (
        Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
        Studio,
    ),
    slint::PlatformError,
> {
    use slint::platform::{
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        Platform, WindowAdapter,
    };
    struct Headless(Rc<MinimalSoftwareWindow>);
    impl Platform for Headless {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }
    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    slint::platform::set_platform(Box::new(Headless(adapter.clone()))).unwrap();
    let ui = Studio::new()?;
    adapter.set_size(slint::PhysicalSize::new(W as u32, H as u32));
    Ok((adapter, ui))
}

// Offline demonstration: use the same masks, samples, layer controls and
// packet builder as the live engine. No profile writes or hardware probes.
fn layer_demo(app: &mut App) {
    app.click(73, app.layout.tab_tops(false)[3] + 22, false);
    app.keys = models::shape("full", layout());
    {
        let mut g = app.shared.lock().unwrap();
        g.p = Profile::default();
        g.p.switch_model("full".into());
        g.p.auto_model = false;
        g.p.level = 100;
        g.rig = Default::default();
        let live = [workspace::fixture("hid", 104, 9)];
        let leds: Vec<_> = CELLS
            .iter()
            .chain(&scene::PAD)
            .copied()
            .enumerate()
            .collect();
        g.apply_status(json!({"active":"rust","outputActive":true,"effectsVersion":2,"surfaces":live,
            "keyboards":[{"device":9,"revision":1,"name":"Full 104","stable":null,"model":"full","leds":leds,"zones":0}]}));
        Arc::make_mut(&mut g.rig.boards)[0].keys = (0..104).map(Some).collect();
        let scene = Arc::make_mut(&mut g.p.scene);
        scene.enabled = true;
        scene.items[0].rect = scene::Placement {
            x: 55,
            y: 214,
            w: 890,
            h: 572,
            ..Default::default()
        };
        g.tiles = Arc::new(workspace::compile(
            &g.p.scene,
            &g.surfaces,
            &g.rig.boards,
            &mut Vec::new(),
        ));
    }
    app.click(970, 266, false);
    app.click(73, app.layout.tab_tops(true)[sidebar::LAYERS] + 22, false);
    assert!(app.layers.open);
    let p = app.shared.lock().unwrap().p.clone();
    assert!(p.is_manual());
    let sites: Vec<_> = app.lighting_sites(&p).collect();
    let bar = app.layout.bar();
    for (name, pad) in [("ZQSD", false), ("Numpad", true)] {
        app.click(744, bar + 18, false);
        for &((_, k), (x, y)) in &sites {
            if if pad {
                k >= 87
            } else {
                ["Z", "Q", "S", "D"].contains(&app.keys[k].name.as_str())
            } {
                app.click(x, y, true);
            }
        }
        assert_eq!(app.layers.selection.len(), if pad { 17 } else { 4 });
        app.click(350, 671, false);
        for ch in name
            .chars()
            .chain([char::from(slint::platform::Key::Return)])
        {
            assert!(app.layers_key(ch));
        }
        if pad {
            app.click(964, 186, false);
            app.click(550, bar + 18, false);
            app.click(500, bar + 122, false);
        } else {
            app.click(851, 222, false);
        }
    }
    let mut g = app.shared.lock().unwrap();
    Arc::make_mut(&mut g.p.mix).fade_ms = 450;
    let p = &g.p;
    assert!(p.mix.valid());
    let mut points = models::centers(&app.keys, p);
    let legacy = points.len();
    let mut tiles = workspace::compile(&p.scene, &g.surfaces, &g.rig.boards, &mut points);
    let plan = Plan::new(&p.mix, &p.scene, &mut tiles, legacy, points.len());
    let mut frame: Vec<_> = points
        .iter()
        .enumerate()
        .map(|(i, &[x, y])| EFFECTS[p.effect].at(1., i, x as f32 / 320., y as f32 / 200.))
        .collect();
    let original = frame.clone();
    plan.render(&points, &mut frame, 1.);
    let packet = tiles[0].frame(&frame, None).unwrap();
    for (k, &rgb) in packet.colors.iter().enumerate() {
        let i = legacy + k;
        let [x, y] = points[i];
        let expected = if p.scene.zones.named["ZQSD"].contains(&(0, k)) {
            [255; 3]
        } else if k >= 87 {
            EFFECTS[0].at(1., i, x as f32 / 320., y as f32 / 200.)
        } else {
            original[i]
        };
        assert_eq!(rgb, expected, "LED {k}");
        assert_eq!(tiles[0].samples[k].color(&frame, 100), rgb);
    }
    g.tiles = Arc::new(tiles);
    g.frame = frame;
    g.preview_points = Arc::new(points);
    g.plan = Some(Arc::new(plan));
    g.backdrop.clear();
}

fn self_test() -> Result<(), slint::PlatformError> {
    let (adapter, ui) = headless_window()?;
    let state = initial(Profile::default());
    state.lock().unwrap().frame = models::expand(EFFECTS[20].render(1.));
    let session = Rc::new(RefCell::new(Session::new(&ui, App::with_state(state))));
    connect(&ui, &session);
    ui.show()?;
    #[cfg(target_os = "macos")]
    {
        let mut pending = true;
        session.borrow_mut().edit.input_guide(&ui, &mut pending, || false, || panic!("no HID use"));
        assert!(pending && ui.get_dialog().is_empty());
        session.borrow_mut().edit.input_guide(&ui, &mut pending, || true, || true);
        assert!(ui.get_dialog().is_empty() && !pending);
        pending = true;
        session.borrow_mut().edit.input_guide(&ui, &mut pending, || true, || false);
        assert!(!ui.get_dialog().is_empty() && !ui.get_dismiss_label().is_empty());
        ui.invoke_respond(false);
        session.borrow_mut().edit.input_guide(&ui, &mut pending, || true, || false);
        assert!(ui.get_dialog().is_empty() && ui.get_dismiss_label().is_empty());
    }
    for tab in (0..3).chain([57, 58]).chain(3..45).chain([48, 49, 52, 53, 50, 51, 56, 54, 55]).chain(45..48) {
        if tab == 57 {
            ui.invoke_pointer(1, 505, 35, false);
            assert!(session.borrow().app.games.open && ui.get_search_width() > 0);
        } else if tab == 58 {
            ui.invoke_search_edited("Diablo IV".into());
            assert_eq!(ui.get_search_query().as_str(), "Diablo IV");
        } else if tab == 56 || tab == 54 || tab == 55 {
            let mut s=session.borrow_mut();
            if tab==56 {
                s.press(&ui,531,33,false);
                assert!(s.app.firmware.open);
            } else if tab==54 {
                s.press(&ui,510,190,false);
            } else {
                s.press(&ui,310,242,false);
                assert!(!s.app.firmware.running());
            }
            s.draw(&ui);
            if tab==55 {
                s.app.firmware.dismiss();
                s.app.firmware.dismiss();
                s.app.firmware.dismiss();
                assert!(!s.app.firmware.open);
            }
        } else if tab == 52 || tab == 53 {
            let mut s = session.borrow_mut();
            if tab == 52 {
                assert!(s.app.capture_x51(10));
                s.app.click(950, 180, false);
                assert!(matches!(s.app.picker.as_ref().map(|list| list.kind), Some(Kind::Preset(10))));
            } else {
                for ch in "plasma".chars() {
                    s.app.picker.as_mut().unwrap().input(ch as u32);
                }
                s.app.click(420, 154, false);
                assert_eq!(s.app.automation.config.fn_action(10), automation::FnAction::Preset("plasma".into()));
            }
            s.draw(&ui);
        } else if tab == 50 || tab == 51 {
            let mut s = session.borrow_mut();
            if tab == 50 {
                s.app.tab = 5;
                s.app.diagnostics = false;
                s.app.show_all = false;
                s.app.output_page = 0;
                let mut g = s.app.shared.lock().unwrap();
                let leds: Vec<_> = CELLS.iter().enumerate().map(|(i,c)| (i,*c)).collect();
                g.apply_status(json!({"active":"rust","effectsVersion":2,"detected":["hid"],
                    "outputActive":true,"outputs":{"hid":1},"autonomousHid":[],"surfaces":[workspace::fixture("hid",87,1)],
                    "keyboards":[{"device":1,"revision":7,"name":"SMK Keyboard · 258A:0016","stable":null,
                    "model":"tkl:smk-x51","leds":leds,"zones":0}]}));
                g.x51_inputs = 1;
                g.connected = true;
                g.native_channel = true;
                g.visible = true;
            } else {
                s.press(&ui, 215 + (W-234)/2 - 107, 114, false);
                assert!(s.app.lamp_device.is_some());
            }
            s.draw(&ui);
        } else if tab == 48 || tab == 49 {
            let mut s = session.borrow_mut();
            s.app.routines_click(if tab == 48 { 840 } else { 995 }, 145);
            if tab == 49 {
                assert!(s.app.capture_x51(4));
            }
            s.draw(&ui);
        } else if tab >= 46 {
            let mut s = session.borrow_mut();
            let app = &mut s.app;
            if tab == 46 {
                // The layer demo reduced the catalog to one fake row. Show only
                // built-in cards here, never the user's imported scripts.
                app.market = market::Market::for_profile(&Profile::default());
                app.market.rows.retain(|row| row.native);
                app.click(73, 112, false);
                app.search_effects("");
            }
            let l = app.layout;
            app.click(l.filter_bounds(if tab == 46 { 3 } else { 5 }).0 + 10, l.bar() + 18, false);
            assert_eq!(app.filter, 3);
            assert_eq!(app.filters.open, tab == 47);
            assert!(!app.ids(&Profile::default()).is_empty());
            s.draw(&ui);
        } else if tab == 45 {
            let mut s = session.borrow_mut();
            let app = &mut s.app;
            app.click(73, 166, false);
            app.click(500, app.layout.bar() + 186, false);
            assert!(app.typing_active(&app.shared.lock().unwrap().p));
            s.draw(&ui);
        } else if tab >= 40 {
            use automation::Action;
            let mut s = session.borrow_mut();
            let app = &mut s.app;
            if tab == 40 {
                app.click(65, app.layout.tab_tops(false)[6] + 22, false);
                assert_eq!(app.tab, 6);
                for (i, name) in ["Daylight", "Gaming", "Moonlight"].into_iter().enumerate() {
                    {
                        let mut g = app.shared.lock().unwrap();
                        g.p = Profile::default();
                        g.p.effect = i + 3;
                        g.p.level = [75, 100, 20][i];
                    }
                    app.automate(Action::Save(name.into()));
                }
                app.automation.minute = 620;
                app.automate(Action::Bind("game.exe".into(), "Gaming".into()));
                app.automate(Action::Schedule {
                    day: Some("Daylight".into()),
                    night: Some("Moonlight".into()),
                    day_start: 480,
                    night_start: 1320,
                });
                app.automate(Action::Idle(power::Policy {
                    dim_minutes: 5,
                    off_minutes: 20,
                    dim_percent: 25,
                }));
                app.automate(Action::Shortcut(
                    3,
                    automation::Hotkey {
                        modifiers: 3,
                        key: b'P',
                    },
                ));
                assert_eq!(app.automation.current.as_deref(), Some("Daylight"));
            }
            app.click(
                212 + (W - 234) * (1 + 2 * (tab as i32 - 40)) / 10,
                94,
                false,
            );
            s.draw(&ui);
        } else if tab == 6 {
            let f = &keyboards::FAMILIES[0];
            session
                .borrow_mut()
                .edit
                .configure(&ui, f, output_form::defaults(f.id));
        } else if tab == 7 {
            ui.invoke_respond(false);
            ui.invoke_pointer(1, 715, 35, false);
            let mut s = session.borrow_mut();
            assert!(s.app.diagnostics);
            {
                let mut g = s.app.shared.lock().unwrap();
                g.apply_status(json!({"active":"rust","outputActive":true,"delivered":3215,"failures":1,"diagnostics":[
                    {"id":"lamp","instance":1,"online":true,"fps":57.5,"p50Us":4512,"p95Us":15992,"ageMs":9,"errors":0,"replaced":80,"reconnects":1},
                    {"id":"wled","instance":2,"online":true,"fps":30,"p50Us":11000,"p95Us":27912,"ageMs":22,"errors":0,"replaced":406,"reconnects":0},
                    {"id":"hid","instance":3,"online":false,"fps":0,"ageMs":12000,"errors":1,"replaced":0,"reconnects":0}
                ]}));
                g.connected = true;
                g.native_channel = true;
                let now = Instant::now();
                for _ in 0..120 {
                    g.render.record(now, Some(Duration::from_micros(450)));
                    g.sent.record(now, Some(Duration::from_micros(80)));
                }
            }
            s.draw(&ui);
        } else if tab >= 26 {
            let mut s = session.borrow_mut();
            if tab == 26 {
                layer_demo(&mut s.app);
            } else if tab == 27 {
                s.app.click(940, 332, false);
                assert!(s.app.palette.active);
                s.app.click(1023, 627, false);
                s.app.click(989, 208, false);
            } else if tab == 28 {
                s.app.click(550, 662, false);
                // Do not expose the user's installed scripts in screenshots.
                s.app.market.rows.truncate(1);
                let row = &mut s.app.market.rows[0];
                row.title = "Audio Spectrum".into();
                row.local = Some("AudioSpectrum.html".into());
                row.category = market::Category::Audio;
                row.preview =
                    Some(native::probe(&store::load("AudioSpectrum.html").unwrap()).unwrap());
                s.app.click(964, 186, false);
            } else if tab == 29 {
                let app = &mut s.app;
                for ch in "AudioSpectrum.html"
                    .chars()
                    .chain([char::from(slint::platform::Key::Return)])
                {
                    assert!(app.layers_key(ch));
                }
                let mut g = app.shared.lock().unwrap();
                let p = g.p.clone();
                let compositor::Source::Script { id, params, .. } = &p.mix.layers[2].source else {
                    panic!("Script not assigned")
                };
                assert_eq!(id, "AudioSpectrum.html");
                assert_eq!(p.mix.layers[2].zone.as_deref(), Some("Numpad"));
                let mut sites = models::centers(&app.keys, &p);
                let legacy = sites.len();
                let mut tiles =
                    workspace::compile(&p.scene, &g.surfaces, &g.rig.boards, &mut sites);
                let plan = Plan::new(&p.mix, &p.scene, &mut tiles, legacy, sites.len());
                let html = store::load(id).unwrap();
                let renderer = native::Renderer::load_at(&html, params, Some(&sites)).unwrap();
                let signal = json!({"freq":vec![200;200],"level":-12,"density":0.55});
                let colors = renderer.tick_at(500., &signal, None, &sites).unwrap();
                let mut frame = g.frame.clone();
                g.layer_frames.colors = vec![None, None, Some(Arc::new(colors.clone()))];
                plan.render_with(&sites, &mut frame, 1., &g.layer_frames);
                let packet = tiles[0].frame(&frame, None).unwrap();
                assert_eq!(packet.colors[87..], colors[legacy + 87..]);
                assert_eq!(frame[legacy..legacy + 87], g.frame[legacy..legacy + 87]);
                g.frame = frame;
                g.tiles = Arc::new(tiles);
                g.plan = Some(Arc::new(plan));
                drop(g);
                app.fields = native::metadata(&html, &Value::Null).0;
                app.schema = id.clone();
            } else if tab == 30 {
                s.app.click(885, 333, false);
                assert!(s.app.layer_settings);
                s.press(&ui, 990, 365, false);
                assert_eq!(s.app.drag, 12);
                s.app.drag = -1;
                let g = s.app.shared.lock().unwrap();
                let (_, values, _) = s.app.field_target(&g.p).unwrap();
                assert!(values["sensitivity"].is_number());
                assert!(g.p.params["AudioSpectrum.html"].is_null());
            } else {
                // Direct editor actions exercise only synthetic data. Never
                // request OS permissions, enumerate displays or read switches here.
                let app = &mut s.app;
                let y = app.layout.bar();
                if tab >= 35 {
                    // Visit every new family using only simulated presses.
                    if tab == 35 {
                        app.click(73, app.layout.tab_tops(false)[sidebar::TYPING] + 22, false);
                    }
                    let group = tab - 34;
                    app.click(212 + 97 * group as i32 + 46, y + 138, false);
                    let card = [4, 7, 5, 0, 9][group - 1];
                    let (x, y, w, h) = layers::panel::reaction_card(app.layout, card + 1, true);
                    app.click(x + w / 2, y + h / 2, false);
                    let mut g = app.shared.lock().unwrap();
                    let p = g.p.clone();
                    let selected = app.layers.selected;
                    assert_eq!(
                        p.mix.layers[selected].source,
                        compositor::Source::Reactive(
                            compositor::Reaction::ALL[15 + 10 * (group - 1) + card]
                        )
                    );
                    let mut sites = models::centers(&app.keys, &p);
                    let legacy = sites.len();
                    let mut tiles =
                        workspace::compile(&p.scene, &g.surfaces, &g.rig.boards, &mut sites);
                    let plan = Plan::new(&p.mix, &p.scene, &mut tiles, legacy, sites.len());
                    let points = Arc::new(sites);
                    let mut frames = inputs::LayerFrames::default();
                    frames.colors.resize(p.mix.layers.len(), None);
                    let mut engine = inputs::reactive::Engine::default();
                    engine.update_timed(
                        &plan.reactions,
                        Duration::ZERO,
                        &points,
                        &[(points[legacy + 36], 0.35), (points[legacy + 59], 0.22)],
                        &mut frames,
                    );
                    let mut frame = vec![[8, 13, 35]; points.len()];
                    plan.render_with(&points, &mut frame, 0., &frames);
                    g.frame = frame;
                    g.tiles = Arc::new(tiles);
                    g.plan = Some(Arc::new(plan));
                } else if tab == 34 {
                    app.click(742, y + 18, false);
                    app.click(73, app.layout.tab_tops(true)[3] + 22, false);
                    app.click(745, 266, false);
                    app.click(73, 112, false);
                    app.search_effects("light rail");
                    app.click(250, app.layout.grid() + 10, false);
                    let mut g = app.shared.lock().unwrap();
                    let p = g.p.clone();
                    assert_eq!(EFFECTS[p.effect].id, "light-rail");
                    let mut points = models::centers(&app.keys, &p);
                    let legacy = points.len();
                    let mut tiles =
                        workspace::compile(&p.scene, &g.surfaces, &g.rig.boards, &mut points);
                    let plan =
                        Plan::new(p.playback_mix(), &p.scene, &mut tiles, legacy, points.len());
                    let mut frame = points
                        .iter()
                        .enumerate()
                        .map(|(i, &[x, y])| {
                            EFFECTS[p.effect].at(1.35, i, x as f32 / 320., y as f32 / 200.)
                        })
                        .collect();
                    plan.render(&points, &mut frame, 1.35);
                    g.frame = frame;
                    g.tiles = Arc::new(tiles);
                    g.plan = Some(Arc::new(plan));
                } else if tab == 31 {
                    app.click(744, y + 18, false);
                    app.click(964, 186, false);
                } else if tab == 32 {
                    app.click(500, y + 72, false);
                    app.click(65, app.layout.tab_tops(true)[5] + 22, false);
                    app.click(74, app.layout.tab_tops(true)[sidebar::LAYERS] + 22, false);
                    app.click(885, 333, false);
                    assert_eq!(app.tab, 0);
                    assert_eq!(app.layers.selected, 3);
                    assert_eq!(app.shared.lock().unwrap().p.mix.layers.len(), 4);
                    let mut g = app.shared.lock().unwrap();
                    let p = g.p.clone();
                    assert_eq!(
                        p.mix.layers[3].source,
                        compositor::Source::Reactive(compositor::Reaction::Ripple)
                    );
                    let mut points = models::centers(&app.keys, &p);
                    let legacy = points.len();
                    let mut tiles =
                        workspace::compile(&p.scene, &g.surfaces, &g.rig.boards, &mut points);
                    let plan = Plan::new(&p.mix, &p.scene, &mut tiles, legacy, points.len());
                    let points = Arc::new(points);
                    let mut frames = g.layer_frames.clone();
                    frames.colors.resize(4, None);
                    let mut animation = inputs::reactive::Engine::default();
                    let origins = [points[legacy + 35], points[legacy + 59]];
                    animation.update(
                        &plan.reactions,
                        Duration::ZERO,
                        &points,
                        &origins,
                        &mut frames,
                    );
                    assert_eq!(frames.colors[3].as_ref().unwrap()[legacy + 35][2], 255);
                    animation.update(
                        &plan.reactions,
                        Duration::from_millis(170),
                        &points,
                        &[],
                        &mut frames,
                    );
                    let mut frame = vec![[12, 21, 49]; points.len()];
                    plan.render_with(&points, &mut frame, 1., &frames);
                    assert!(tiles[0]
                        .frame(&frame, None)
                        .unwrap()
                        .colors
                        .iter()
                        .any(|c| c[1] > 100));
                    g.frame = frame;
                } else {
                    app.click(964, 186, false);
                    app.click(300, y + 122, false);
                    assert!(std::mem::take(&mut app.refresh_screens));
                    app.click(725, y + 143, false);
                    let mut g = app.shared.lock().unwrap();
                    let p = g.p.clone();
                    assert!(
                        matches!(&p.mix.layers[3].source,compositor::Source::Screen(config) if config.edges && config.valid())
                    );
                    let mut frame: Vec<_> = g
                        .preview_points
                        .iter()
                        .enumerate()
                        .map(|(i, &[x, y])| {
                            EFFECTS[p.effect].at(1., i, x as f32 / 320., y as f32 / 200.)
                        })
                        .collect();
                    g.plan.as_ref().unwrap().render_with(
                        &g.preview_points,
                        &mut frame,
                        1.,
                        &g.layer_frames,
                    );
                    g.frame = frame;
                }
                assert!(!app.screen_enabled && !app.keyboard_enabled);
            }
            s.draw(&ui);
        } else if tab >= 17 {
            let mut s = session.borrow_mut();
            let app = &mut s.app;
            match tab {
                17 => {
                    app.click(35, app.layout.tab_tops(false)[1] + 22, false);
                    if !app.stage.open {
                        app.click(715, 35, false);
                    }
                    app.fit_stage();
                    let mut g = app.shared.lock().unwrap();
                    let scene = Arc::make_mut(&mut g.p.scene);
                    for item in &mut scene.items {
                        let (x, y, w, h) = match item.family.as_str() {
                            "hid" => (135, 574, 535, 346),
                            "kone" => (749, 640, 92, 246),
                            _ => (160, 115, 685, 313),
                        };
                        item.rect = scene::Placement {
                            x,
                            y,
                            w,
                            h,
                            ..Default::default()
                        };
                    }
                    drop(g);
                    app.click(350, 137, false);
                    assert!(app.stage.tool == stage::Tool::Devices);
                }
                18 => {
                    app.click(450, 139, false);
                    assert!(app.stage.tool == stage::Tool::Strips);
                    app.click(1001, 227, false);
                }
                19 => {
                    app.click(550, 137, false);
                    assert!(app.stage.tool == stage::Tool::Zones);
                    app.click(869, 224, false);
                    app.click(877, 458, false);
                    app.click(860, 543, false);
                    for ch in "Gaming".chars() {
                        app.stage_key(ch, false, false);
                    }
                    app.click(1027, 540, false);
                    assert!(!app.shared.lock().unwrap().p.scene.zones.named.is_empty());
                }
                20 => {
                    app.click(652, 140, false);
                    assert!(app.stage.tool == stage::Tool::Desk);
                    app.click(1001, 156, false);
                    app.click(1001, 277, false);
                }
                21 => {
                    app.click(452, 136, false);
                    app.click(921, 349, false);
                }
                23 => {
                    app.click(300, 180, false);
                    assert!(app.stage.tool == stage::Tool::Arrange);
                }
                24 => {
                    app.click(700, 180, false);
                    assert!(app.stage.tool == stage::Tool::Check);
                    let mut g = app.shared.lock().unwrap();
                    g.preview_scene = true;
                    g.rig.probe = None;
                }
                25 => {
                    app.click(501, 180, false);
                    assert!(app.stage.tool == stage::Tool::Custom);
                    app.click(891, 200, false);
                    app.fit_stage();
                    for n in 0..12 {
                        let angle = std::f64::consts::TAU * n as f64 / 12.;
                        app.click(
                            510 + (60. * angle.cos()) as i32,
                            418 + (44. * angle.sin()) as i32,
                            false,
                        );
                        assert_eq!(app.drag, 11);
                        app.finish_stage_drag();
                    }
                    let g = app.shared.lock().unwrap();
                    assert_eq!(
                        g.p.scene
                            .items
                            .last()
                            .unwrap()
                            .custom
                            .as_ref()
                            .unwrap()
                            .points
                            .len(),
                        13
                    );
                }
                _ => {
                    app.click(753, 140, false);
                    assert!(app.stage.tool == stage::Tool::Layouts);
                    app.click(905, 409, false);
                    for ch in "Studio".chars() {
                        app.stage_key(ch, false, false);
                    }
                    app.click(1001, 491, false);
                }
            }
            {
                let mut g = app.shared.lock().unwrap();
                let mut points = models::centers(&app.keys, &g.p);
                g.tiles = Arc::new(workspace::compile(
                    &g.p.scene,
                    &g.surfaces,
                    &g.rig.boards,
                    &mut points,
                ));
                workspace::append_backdrop(&mut points);
                g.preview_points = Arc::new(points.clone());
                g.frame = points
                    .iter()
                    .enumerate()
                    .map(|(i, &[x, y])| EFFECTS[20].at(1., i, x as f32 / 320., y as f32 / 200.))
                    .collect();
                g.backdrop = g.frame[g.frame.len() - workspace::BACKDROP_LEN..].to_vec();
            }
            s.draw(&ui);
        } else if tab >= 13 {
            let mut s = session.borrow_mut();
            if tab == 13 {
                s.app.click(715, 35, false);
                s.app.fit_stage();
                let mut g = s.app.shared.lock().unwrap();
                let scene = Arc::make_mut(&mut g.p.scene);
                scene.background = true;
                let strip = scene.items.iter_mut().find(|i| i.family == "aura").unwrap();
                strip.rect = scene::Placement {
                    x: 130,
                    y: 650,
                    w: 764,
                    h: 220,
                    ..Default::default()
                };
                strip.bend = 82;
                let mut points = models::centers(&s.app.keys, &g.p);
                g.tiles = Arc::new(workspace::compile(
                    &g.p.scene,
                    &g.surfaces,
                    &g.rig.boards,
                    &mut points,
                ));
                workspace::append_backdrop(&mut points);
                g.preview_points = Arc::new(points.clone());
                g.frame = points
                    .iter()
                    .enumerate()
                    .map(|(i, &[x, y])| EFFECTS[20].at(1., i, x as f32 / 320., y as f32 / 200.))
                    .collect();
                g.backdrop = g.frame[g.frame.len() - workspace::BACKDROP_LEN..].to_vec();
                drop(g);
                s.app.click(1034, 147, false);
            } else if tab == 14 {
                s.app.zoom_stage(475, 305, 1.8);
            } else if tab == 16 {
                s.app.hover = 1;
            } else {
                s.app.click(64, 106, false);
            }
            s.draw(&ui);
        } else if tab == 12 {
            let mut s = session.borrow_mut();
            s.draw(&ui);
        } else if tab == 10 || tab == 11 {
            let mut s = session.borrow_mut();
            s.app.end_calibration();
            s.app.click(715, 35, false);
            assert!(s.app.stage.open);
            {
                let mut g = s.app.shared.lock().unwrap();
                let live = vec![
                    workspace::fixture("hid", 87, 1),
                    workspace::fixture("kone", 1, 2),
                    workspace::fixture("aura", 16, 3),
                ];
                let leds: Vec<_> = CELLS
                    .iter()
                    .enumerate()
                    .map(|(i, &cell)| (i, cell))
                    .collect();
                g.apply_status(json!({"active":"rust","outputActive":true,"effectsVersion":2,"surfaces":live,
                    "keyboards":[{"device":1,"revision":7,"name":"SMK X51","stable":null,"model":"tkl:smk-x51","leds":leds,"zones":0}]}));
                Arc::make_mut(&mut g.p.scene).enabled = true;
                if tab == 11 {
                    g.p.auto_model = false;
                    g.p.switch_model("mini:ansi-61-fn-right".into());
                    g.p.keyboard = "00000409".into();
                    g.p.language = "en".into();
                    use_language("en");
                    for item in &mut Arc::make_mut(&mut g.p.scene).items {
                        let (x, y, w, h) = match item.family.as_str() {
                            "hid" => (215, 318, 300, 223),
                            "kone" => (540, 378, 36, 88),
                            _ => (410, 935, 356, 38),
                        };
                        item.rect = scene::Placement {
                            x,
                            y,
                            w,
                            h,
                            ..Default::default()
                        };
                    }
                }
            }
            if tab == 11 {
                s.app.keys = models::shape("mini:ansi-61-fn-right", legends("00000409"));
            }
            s.app.sync_hardware();
            {
                let mut g = s.app.shared.lock().unwrap();
                let mut points = models::centers(&s.app.keys, &g.p);
                g.tiles = Arc::new(workspace::compile(
                    &g.p.scene,
                    &g.surfaces,
                    &g.rig.boards,
                    &mut points,
                ));
                g.frame = points
                    .iter()
                    .enumerate()
                    .map(|(i, &[x, y])| EFFECTS[20].at(1., i, x as f32 / 320., y as f32 / 200.))
                    .collect();
            }
            s.draw(&ui);
            s.app.click(73, 220, false);
        } else if tab >= 8 {
            let mut s = session.borrow_mut();
            if tab == 8 {
                s.app.tab = 1;
                let leds: Vec<_> = CELLS
                    .iter()
                    .chain(&scene::PAD)
                    .chain(&[90])
                    .enumerate()
                    .map(|(i, &cell)| (i, cell))
                    .collect();
                s.app.shared.lock().unwrap().apply_status(json!({"active":"rust","outputActive":true,"effectsVersion":2,
                    "keyboards":[{"device":1,"revision":7,"name":"ISO 105 · USB","stable":null,"model":"full:iso-105","leds":leds,"zones":0}]}));
                s.app.sync_hardware();
                assert_eq!(s.app.keys.len(), 105);
                let mut g = s.app.shared.lock().unwrap();
                g.frame = models::centers(&s.app.keys, &g.p)
                    .iter()
                    .enumerate()
                    .map(|(i, &[x, y])| EFFECTS[20].at(1., i, x as f32 / 320., y as f32 / 200.))
                    .collect();
                g.frame[17] = [0, 0, 255];
                g.frame[98] = [255, 0, 0];
            } else {
                s.app.click(995, 630, false);
                let k = &s.app.keys[98];
                let (x, y) = (228 + k.x, 94 + k.y);
                s.app.click(x, y, false);
                assert_eq!(s.app.shared.lock().unwrap().rig.probe.unwrap().1, 98);
            }
            s.draw(&ui);
        } else {
            let y = session.borrow().app.layout.tab_tops(false)[tab] + 22;
            let position = slint::LogicalPosition::new(72., y as f32);
            let button = slint::platform::PointerEventButton::Left;
            ui.window()
                .dispatch_event(slint::platform::WindowEvent::PointerPressed { position, button });
            ui.window()
                .dispatch_event(slint::platform::WindowEvent::PointerReleased { position, button });
            assert_eq!(session.borrow().app.tab, tab);
            session.borrow_mut().app.show_all = true;
            session.borrow_mut().draw(&ui);
        }
        let image = ui.window().take_snapshot()?;
        assert_eq!((image.width(), image.height()), (W as u32, H as u32));
        assert!(
            image
                .as_slice()
                .iter()
                .filter(|pixel| pixel.g > 150)
                .count()
                > 500,
            "empty screen {tab}"
        );
        assert!(
            tab == 6
                || image
                    .as_slice()
                    .iter()
                    .filter(|pixel| pixel.r == 16 && pixel.g == 18 && pixel.b == 23)
                    .count()
                    > 25000,
            "missing background {tab}"
        );
        if let Some(dir) = std::env::var_os("NEXUS_SCREENSHOTS") {
            // Slint 1.12's software snapshot copies RGB but leaves alpha at zero.
            let mut opaque = image.as_bytes().to_vec();
            for pixel in opaque.chunks_exact_mut(4) {
                pixel[3] = 255;
            }
            let map = tiny_skia::Pixmap::from_vec(
                opaque,
                tiny_skia::IntSize::from_wh(image.width(), image.height()).unwrap(),
            )
            .unwrap();
            map.save_png(PathBuf::from(dir).join(format!("studio-{tab}.png")))
                .unwrap();
        }
    }
    ui.invoke_typed(char::from(slint::platform::Key::Escape).to_string().into());
    assert!(!session.borrow().app.filters.open);
    assert!(!session.borrow().app.layer_settings);
    // Exercise both rows of tools at minimum size, then the single-row
    // toolbar and scaled pointer coordinates on a high-resolution display.
    for (width, height) in [(770, 504), (3840, 2160), (W, H)] {
        adapter.set_size(slint::PhysicalSize::new(width as u32, height as u32));
        let mut s = session.borrow_mut();
        s.draw(&ui);
        assert_eq!((s.app.layout.w, s.app.layout.h), scene_size(width, height));
        let image = ui.window().take_snapshot()?;
        assert_eq!(
            (image.width(), image.height()),
            (width as u32, height as u32)
        );
    }
    session.borrow_mut().app.end_calibration();
    session.borrow_mut().app.hover = -1;
    session.borrow_mut().app.stage.open = false;
    // Exercise live key routing and the searchable layout picker without writing a profile.
    ui.invoke_pointer(1, 40, 220, false);
    ui.invoke_pointer(1, 275, 399, false);
    ui.invoke_typed("wooting 60".into());
    assert_eq!(
        session
            .borrow()
            .app
            .picker
            .as_ref()
            .unwrap()
            .pick(0)
            .as_deref(),
        Some("mini:wooting-60he")
    );
    ui.invoke_typed(char::from(slint::platform::Key::Escape).to_string().into());
    assert!(session.borrow().app.picker.is_none());
    let html = store::load("AudioSpectrum.html").expect("bundled audio effect");
    native::probe(&html).expect("bundled effect must render");
    ui.hide()
}

// A brief trip to the tray should not force a new graphics context.
fn release_due(since: &mut Option<Instant>, eligible: bool, now: Instant) -> bool {
    if !eligible {
        *since = None;
        return false;
    }
    now.duration_since(*since.get_or_insert(now)) >= Duration::from_secs(3)
}

#[derive(Default)]
struct TrayWindow {
    ui: Option<Studio>,
    hidden_since: Option<Instant>,
    bounds: Option<(slint::PhysicalPosition, slint::PhysicalSize)>,
    maximized: bool,
}

impl TrayWindow {
    fn reveal(&mut self, session: &Rc<RefCell<Session>>) -> Result<(), slint::PlatformError> {
        self.hidden_since = None;
        if let Some(ui) = &self.ui {
            return show(ui);
        }
        let ui = Studio::new()?;
        session.borrow().bind(&ui);
        connect(&ui, session);
        if let Some((pos, size)) = self.bounds {
            ui.window().set_position(pos);
            ui.window().set_size(size);
        }
        if self.maximized {
            ui.window().set_maximized(true);
        }
        show(&ui)?;
        self.ui = Some(ui);
        Ok(())
    }

    fn collect(&mut self, now: Instant) -> bool {
        let Some(ui) = &self.ui else { return false };
        let w = ui.window();
        // A minimized window still belongs to the taskbar. An open dialog
        // owns unsaved field contents that are not in the session model.
        if !release_due(
            &mut self.hidden_since,
            !w.is_visible() && ui.get_dialog().is_empty(),
            now,
        ) {
            return false;
        }
        if !w.is_minimized() && !w.is_fullscreen() {
            self.maximized = w.is_maximized();
            if !self.maximized {
                self.bounds = Some((w.position(), w.size()));
            }
        }
        self.ui = None;
        self.hidden_since = None;
        true
    }
}

pub fn run() -> Result<(), slint::PlatformError> {
    // On Windows the GL driver retains its pools even after the last
    // context is destroyed. Keep explicit backend choices intact.
    #[cfg(windows)]
    if std::env::var_os("SLINT_BACKEND").is_none() {
        std::env::set_var("SLINT_BACKEND", "winit-software");
    }
    // Slint 1.12's Metal backend otherwise redraws every text on every frame.
    // Set this before creating the platform or any worker threads, while
    // preserving an explicitly configured Slint renderer option.
    #[cfg(target_os = "macos")]
    if std::env::var_os("SLINT_SKIA_PARTIAL_RENDERING").is_none()
        && std::env::var_os("NEXUS_STATIC_LAYERS").is_none()
    {
        std::env::set_var("SLINT_SKIA_PARTIAL_RENDERING", "1");
    }
    cache_ui_fonts();
    if std::env::args_os().any(|a| a == "--self-test") {
        return self_test();
    }
    let smoke = std::env::args_os().any(|a| a == "--smoke-window");
    #[cfg(target_os = "macos")]
    let mut input_guide_pending = !smoke;
    #[cfg(target_os = "macos")]
    let ui = Studio::new()?;
    if !platform::install() {
        return Ok(());
    }
    struct PlatformGuard;
    impl Drop for PlatformGuard {
        fn drop(&mut self) {
            rgb_hub::output::stop();
            platform::cleanup();
        }
    }
    let _guard = PlatformGuard;
    // Real winit/tray lifecycle smoke test, without opening devices or a bridge.
    let app = if smoke {
        App::with_state(initial(Profile::default()))
    } else {
        App::new().map_err(|error| {
            #[cfg(windows)]
            platform::output_error(&error);
            slint::PlatformError::Other(error)
        })?
    };
    let session = Rc::new(RefCell::new(Session::detached(app)));
    let mut window = TrayWindow::default();
    #[cfg(target_os = "macos")]
    {
        session.borrow().bind(&ui);
        connect(&ui, &session);
        window.ui = Some(ui);
    }
    let direct = std::env::args_os().any(|a| a == "--marketplace" || a == "--play-effect");
    if smoke
        || direct
        || (!session.borrow().app.automation.config.hidden
            && !std::env::args_os().any(|a| a == "--tray"))
    {
        window.reveal(&session)?;
        session.borrow_mut().draw(window.ui.as_ref().unwrap());
    } else {
        #[cfg(target_os = "macos")]
        platform::hide();
    }
    let lifecycle = Timer::default();
    if smoke {
        let weak = window.ui.as_ref().unwrap().as_weak();
        let phase = std::cell::Cell::new(0);
        lifecycle.start(TimerMode::Repeated, Duration::from_secs(1), move || {
            let ui = weak.unwrap();
            match phase.get() {
                0 => {
                    assert!(ui.window().is_visible());
                    hide(&ui);
                }
                1 => {
                    assert!(!ui.window().is_visible());
                    show(&ui).unwrap();
                }
                _ => {
                    assert!(ui.window().is_visible());
                    slint::quit_event_loop().unwrap();
                }
            }
            phase.set(phase.get() + 1);
        });
    }
    let timer = Rc::new(Timer::default());
    let shortcuts = (!smoke).then(|| x51::listen(session.borrow().app.shared.clone()));
    let shutdown = session.clone();
    let clock = Rc::downgrade(&timer);
    timer.start(
        TimerMode::Repeated,
        preview_interval(true, true, true),
        move || {
            let Ok(state) = session.try_borrow() else { return };
            let paused = state.app.shared.lock().unwrap().paused;
            drop(state);
            let command = platform::poll(paused);
            if matches!(command, 1 | 100) {
                let _ = window.reveal(&session);
            }
            let mut s = session.borrow_mut();
            #[cfg(target_os = "macos")]
            if let Some(ui) = &window.ui {
                s.edit.input_guide(
                    ui,
                    &mut input_guide_pending,
                    rgb_hub::output::take_hid_open_failure,
                    platform::has_keyboard_access,
                );
            }
            let dialog = window.ui.as_ref().is_some_and(|ui| !ui.get_dialog().is_empty());
            s.app.firmware.poll();
            let busy = dialog || s.app.drag >= 0 || s.app.importing.is_some() || s.app.firmware.running();
            let mut shortcut_changed = false;
            let mut captured = false;
            if let Some(rx) = &shortcuts {
                for id in rx.try_iter().take(32) {
                    if !busy {
                        let editing = window.ui.as_ref().is_some_and(|ui| {
                            ui.window().is_visible() && !ui.window().is_minimized()
                        });
                        #[cfg(windows)]
                        let editing = editing && platform::focused();
                        if editing && s.app.capture_x51(id) {
                            captured = true;
                        } else {
                            shortcut_changed |= s.app.x51_command(id);
                        }
                    }
                }
                if shortcut_changed {
                    s.app.save();
                }
            }
            match command {
                2 | 101 => toggle_pause(&s.app),
                3 if !busy => {
                    s.app.automation.manual = true;
                    s.app.step_effect(false);
                    s.app.save();
                }
                5 | 103 | 104 if !busy => {
                    let action = s.app.automation.cycle(if command == 104 { -1 } else { 1 });
                    s.app.automate(action);
                }
                6 | 105 if !busy => s.app.automate(automation::Action::Auto),
                100.. if !busy => {
                    if let Some((action, _, _)) = automation::rgb_shortcuts()
                        .find(|row| row.2 == (command - 100) as usize)
                    {
                        s.app.rgb_command(action);
                        s.app.save();
                    }
                }
                4 => {
                    let _ = slint::quit_event_loop();
                    return;
                }
                _ => {}
            }
            let visible = window.ui.as_ref().is_some_and(|ui| {
                if s.app.automation.config.minimize_to_tray
                    && ui.window().is_visible()
                    && ui.window().is_minimized()
                {
                    hide(ui);
                }
                ui.window().is_visible() && !ui.window().is_minimized()
            });
            if !busy
                && !(visible && (s.app.palette.active || s.app.layer_settings || s.app.cal.editing))
            {
                s.app.tick_automation();
            }
            #[cfg(target_os = "macos")]
            if s.app.screen_enabled && capture::cancelled() {
                s.app.screen_enabled = false;
                s.app.shared.lock().unwrap().access.screen = interaction::Grant::Denied;
            }
            let stage_changed = s.app.stage_tick(visible && !dialog);
            let (animated, preview_changed) = {
                let Session {
                    app, last_preview, ..
                } = &mut *s;
                let mut g = app.shared.lock().unwrap();
                g.visible = visible;
                g.preview_scene = visible && (app.editing_stage() || app.tab == 0);
                let hover = app.tab == 0 && app.hover >= 0;
                let animated = !dialog
                    && app.tab <= 1
                    && app.picker.is_none()
                    && !app.palette.active
                    && ((!g.paused
                        && (g.p.mode != 1 || g.plan.as_ref().is_some_and(|p| p.animated)))
                        || g.fading
                        || g.wled_active
                        || g.game_frame.is_some()
                        || hover);
                // A script can send identical frames indefinitely. Do not
                // rerasterize unchanged devices, but keep input, status and
                // the independent effect-hover clock responsive.
                let changed =
                    visible && g.preview_scene && !app.palette.active && *last_preview != g.frame;
                if changed {
                    last_preview.clone_from(&g.frame);
                }
                (
                    animated,
                    changed || animated && (!g.preview_scene || hover || g.game_frame.is_some()),
                )
            };
            s.app.sync_hardware();
            if let Some(clock) = clock.upgrade() {
                // Drain queued native actions promptly, then return to the
                // normal cadence when the queue is empty.
                let interval = if command != 0 {
                    Duration::from_millis(1)
                } else {
                    #[cfg(windows)]
                    let focused = visible && platform::focused();
                    #[cfg(not(windows))]
                    let focused = true;
                    preview_interval(visible, animated, focused)
                };
                if clock.interval() != interval {
                    clock.set_interval(interval);
                }
            }
            let pending = s.app.market.pending.is_some();
            let marketplace_open = visible && s.app.tab == 4;
            if s.app.market.poll_lightscripts(marketplace_open) {
                s.app.library_changed();
            }
            if visible && s.app.market.poll_plugins() {
                s.app.library_changed();
            }
            let imported = s.app.poll_import();
            if pending {
                if s.app.market.poll().is_some() {
                    s.app.library_changed();
                }
            }
            if !visible {
                if s.model.row_count() > 0 {
                    s.model.set_vec(Vec::new());
                    s.layers.clear();
                    s.parts.set_vec(Vec::new());
                    if let Some(ui) = &window.ui {
                        ui.set_split_scene(false);
                    }
                }
                if cfg!(windows) && window.collect(Instant::now()) {
                    s.last_preview = Default::default();
                    device_art::clear_shells();
                    s.app.stage.clear_artwork();
                    #[cfg(windows)]
                    platform::window_released();
                }
                return;
            }
            window.hidden_since = None;
            let Some(ui) = &window.ui else { return };
            if dialog && s.model.row_count() > 0 {
                return;
            }
            if stage_changed
                || captured
                || shortcut_changed
                || imported
                || s.model.row_count() == 0
                || preview_changed
                || command != 0
                || (pending && s.app.tab == 4)
                || s.last_draw.elapsed()
                    >= Duration::from_millis(if s.app.editing_stage() { 1000 } else { 500 })
                || scene_size(ui.get_client_w(), ui.get_client_h())
                    != (s.app.layout.w, s.app.layout.h)
            {
                s.draw(ui);
            }
        },
    );
    install_platform_waker(&timer);
    let result = slint::run_event_loop_until_quit();
    timer.stop();
    // Wait for the maintenance worker even if a platform callback still owns a session.
    drop(std::mem::take(&mut shutdown.borrow_mut().app.firmware));
    result
}
