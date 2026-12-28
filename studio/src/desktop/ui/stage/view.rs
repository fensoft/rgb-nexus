use super::*;

// Rotated devices and bent strips may enclose another device in their empty corners.
fn hit(item: &scene::Item, rect: Box2, x: i32, y: i32) -> bool {
    let (a, b, w, h) = rect;
    let (x, y) = ((x - a) as f32, (y - b) as f32);
    let point = |[u, v]: [f32; 2]| (u * w as f32, v * h as f32);
    let (x0, y0) = point(item.local(0., 0.));
    let (u, v) = point(item.local(1., 0.));
    let (l, m) = point(item.local(0., 1.));
    let (u, v, l, m) = (u - x0, v - y0, l - x0, m - y0);
    let hardware = matches!(
        item.family.as_str(),
        "qck" | "mp750" | "g203" | "kone" | "viper"
    ) && !item.custom_shape;
    if item.shape == scene::Shape::Line && !hardware {
        let tolerance = (l.hypot(m) * 0.46).clamp(7., 19.);
        let points = &item.strip.points;
        let segments = if points.is_empty() {
            48
        } else {
            points.len() - usize::from(!item.strip.closed)
        };
        let vertex = |i: usize| {
            if points.is_empty() {
                point(item.strip.path_point(item, i as f32 / segments as f32))
            } else {
                let [x, y] = points[i % points.len()];
                point(item.local(x as f32 / 1000., y as f32 / 1000.))
            }
        };
        let mut start = vertex(0);
        for i in 1..=segments {
            let end = vertex(i);
            let (dx, dy) = (end.0 - start.0, end.1 - start.1);
            let t = (((x - start.0) * dx + (y - start.1) * dy) / (dx * dx + dy * dy).max(0.0001))
                .clamp(0., 1.);
            if (x - start.0 - t * dx).hypot(y - start.1 - t * dy) <= tolerance {
                return true;
            }
            start = end;
        }
        return false;
    }
    let det = u * m - v * l;
    if det.abs() < 0.0001 {
        return false;
    }
    let unit = |s: f32| (0.0..=1.).contains(&s);
    unit(((x - x0) * m - (y - y0) * l) / det) && unit(((y - y0) * u - (x - x0) * v) / det)
}

#[test]
fn curved_strip_leaves_its_empty_corners_clickable() {
    let mut scene = Arc::new(scene::Scene::default());
    workspace::reconcile(&mut scene, &[workspace::fixture("aura", 16, 1)]);
    let item = &mut Arc::make_mut(&mut scene).items[0];
    item.bend = 96;
    assert!(!hit(item, (10, 10, 480, 100), 250, 19));
    assert!(hit(item, (10, 10, 480, 100), 250, 108));
}

/// A camera changes only the view. Store the centre in thousandths so resizing
/// the window preserves the same focus and never mutates physical positions.
#[derive(Clone, Copy)]
pub(super) struct Camera {
    pub center: [f64; 2],
    pub zoom: f64,
}

#[derive(Clone, Copy)]
pub(super) struct View {
    pub clip: Box2,
    pub camera: Camera,
    pub w: f64,
    pub h: f64,
    pub x: f64,
    pub y: f64,
}

impl View {
    pub fn new(clip: Box2, scene: &scene::Scene, camera: Option<Camera>, editor: bool) -> Self {
        let (x, y, w, h) = clip;
        let margin = if editor { 32. } else { 13. };
        let base = ((w as f64 - 2. * margin) / 835.).min((h as f64 - 2. * margin) / 392.);
        let camera = camera.unwrap_or_else(|| {
            let (mut l, mut t, mut r, mut b) = (1000, 1000, 0, 0);
            for item in &scene.items {
                if item.hidden {
                    continue;
                }
                let p = item.rect;
                l = l.min(p.x);
                t = t.min(p.y);
                r = r.max(p.x + p.w);
                b = b.max(p.y + p.h);
            }
            for frame in [
                scene.desk.show_desk.then(|| scene.desk.bounds()),
                scene.desk.show_monitor.then_some(scene.desk.monitor),
            ]
            .into_iter()
            .flatten()
            {
                l = l.min(frame.x);
                t = t.min(frame.y);
                r = r.max(frame.x + frame.w);
                b = b.max(frame.y + frame.h);
            }
            if l >= r || t >= b {
                return Camera {
                    center: [500.; 2],
                    zoom: 1.,
                };
            }
            let zoom = ((w as f64 - 2. * margin) / ((r - l) as f64 * 0.835))
                .min((h as f64 - 2. * margin) / ((b - t) as f64 * 0.392))
                / base;
            Camera {
                center: [(l + r) as f64 / 2., (t + b) as f64 / 2.],
                zoom: zoom.clamp(1., 6.),
            }
        });
        let (sw, sh) = (base * 835. * camera.zoom, base * 392. * camera.zoom);
        Self {
            clip,
            camera,
            w: sw,
            h: sh,
            x: x as f64 + w as f64 / 2. - sw * camera.center[0] / 1000.,
            y: y as f64 + h as f64 / 2. - sh * camera.center[1] / 1000.,
        }
    }
    pub fn point(self, x: i32, y: i32) -> (i32, i32) {
        (
            (self.x + self.w * x as f64 / 1000.).round() as i32,
            (self.y + self.h * y as f64 / 1000.).round() as i32,
        )
    }
    pub fn bounds(self, p: Placement) -> Box2 {
        let (x, y) = self.point(p.x, p.y);
        let (a, b) = self.point(p.x + p.w, p.y + p.h);
        (x, y, (a - x).max(4), (b - y).max(4))
    }
    pub fn zoom(self, x: i32, y: i32, factor: f64) -> Camera {
        let zoom = (self.camera.zoom * factor).clamp(0.35, 8.);
        let (l, t, w, h) = self.clip;
        let k = 1. - self.camera.zoom / zoom;
        Camera {
            zoom,
            center: [
                self.camera.center[0] + (x - l - w / 2) as f64 * 1000. / self.w * k,
                self.camera.center[1] + (y - t - h / 2) as f64 * 1000. / self.h * k,
            ],
        }
    }
    pub fn pick(
        self,
        scene: &scene::Scene,
        primary: Option<usize>,
        x: i32,
        y: i32,
    ) -> Option<(usize, bool)> {
        if !inside(self.clip, x, y) {
            return None;
        }
        for i in primary
            .into_iter()
            .chain((0..scene.items.len()).rev().filter(|i| Some(*i) != primary))
        {
            let p = &scene.items[i];
            if p.hidden {
                continue;
            }
            let rect = self.bounds(p.rect);
            let handle = Some(i) == primary
                && !p.locked
                && (x - rect.0 - rect.2).abs() <= 10
                && (y - rect.1 - rect.3).abs() <= 10;
            if handle || hit(p, rect, x, y) {
                return Some((i, handle));
            }
        }
        None
    }
    pub fn tap(self, x: i32, y: i32) -> [u16; 2] {
        [
            (((x as f64 - self.x) * 320. / self.w) as u16).min(319),
            (((y as f64 - self.y) * 200. / self.h) as u16).min(199),
        ]
    }
}

impl App {
    pub(super) fn stage_view(&self, scene: &scene::Scene) -> View {
        View::new(self.stage.clip(self.layout), scene, self.stage.camera, true)
    }
    pub(super) fn lighting_view(&self, scene: &scene::Scene) -> View {
        let l = self.layout;
        View::new(
            (l.board_x(), 76, l.board(), 280 * l.board() / 866),
            scene,
            None,
            false,
        )
    }
    pub(super) fn scene_picture(
        &self,
        c: &Canvas,
        p: &Profile,
        f: &[[u8; 3]],
        view: View,
        editor: bool,
    ) {
        let (live, tiles, boards, external, mut backdrop, points, plan, scripts, idle) = {
            let g = self.shared.lock().unwrap();
            (
                g.surfaces.clone(),
                g.tiles.clone(),
                g.rig.boards.clone(),
                g.wled_active || g.game_frame.is_some(),
                g.backdrop.clone(),
                g.preview_points.clone(),
                g.plan.clone(),
                g.layer_frames.clone(),
                g.idle_percent,
            )
        };
        // Hover uses the already compiled points. It never calls a driver or
        // replaces the running effect, including when a script is selected.
        let candidate = (!editor && !self.layers.open && self.hover >= 0 && !points.is_empty())
            .then(|| {
                self.ids(p)
                    .get(self.page * self.layout.count() + self.hover as usize)
                    .copied()
            })
            .flatten()
            .filter(|&id| id <= EFFECTS.len() && !self.selected_id(p, id));
        let mut preview;
        let f = if let Some(id) = candidate {
            static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
            let t = START.get_or_init(Instant::now).elapsed().as_secs_f32() * p.speed as f32 / 100.;
            preview = points
                .iter()
                .enumerate()
                .map(|(i, &[x, y])| {
                    if let Some(effect) = EFFECTS.get(id) {
                        effect.at(t, i, x as f32 / 320., y as f32 / 200.)
                    } else {
                        [(p.fixed >> 16) as u8, (p.fixed >> 8) as u8, p.fixed as u8]
                    }
                })
                .collect::<Vec<_>>();
            if let Some(plan) = plan {
                plan.render_preview(
                    &points,
                    &mut preview,
                    t,
                    &scripts,
                    p.solo || !p.base_visible(),
                );
            }
            brightness(&mut preview, p.level * i32::from(idle) / 100);
            if backdrop.len() == workspace::BACKDROP_LEN && points.len() >= workspace::BACKDROP_LEN
            {
                backdrop.copy_from_slice(
                    &preview[points.len() - workspace::BACKDROP_LEN..points.len()],
                );
            }
            preview.as_slice()
        } else {
            if idle < 100 {
                brightness(&mut backdrop, idle.into());
            }
            f
        };
        let (x, y, w, h) = view.clip;
        c.rect(x - 1, y - 1, w + 2, h + 2, 18, 0x29323e);
        c.rect(x, y, w, h, 17, 0x0b1018);
        let items = &p.scene.items;
        let primary = self.stage.edit.primary(&p.scene);
        c.clipped(view.clip, || {
            let (l, t) = view.point(0, 0);
            let (r, b) = view.point(1000, 1000);
            c.rect(l, t, r - l, b - t, 0, 0x101722);
            if p.scene.background && backdrop.len() == 800 && !external {
                // Smooth the 40x20 preview without asking scripts for more pixels.
                let mut pixels = Vec::with_capacity(160 * 80);
                let at = |xx: usize, yy: usize| tone(backdrop[yy.min(19) * 40 + xx.min(39)], 1.);
                for yy in 0..80usize {
                    for xx in 0..160usize {
                        let (u, v) = (xx.saturating_sub(2), yy.saturating_sub(2));
                        let row = |j| {
                            layout_art::mix(at(u / 4, j), at(u / 4 + 1, j), (u % 4) as u32 * 25)
                        };
                        let color =
                            layout_art::mix(row(v / 4), row(v / 4 + 1), (v % 4) as u32 * 25);
                        pixels.push(layout_art::mix(0x0c1119, color, 50));
                    }
                }
                c.bitmap(l, t, r - l, b - t, 160, 80, &pixels);
            }
            self.room_guides(c, p, view, editor);
            if editor && p.scene.snap {
                // Dim guides in world coordinates, not fixed to the viewport.
                for i in 1..20 {
                    let (u, v) = view.point(i * 50, i * 50);
                    let col = if i % 5 == 0 { 0x283140 } else { 0x1a2330 };
                    if !p.scene.background {
                        c.rect(u, t, 1, b - t, 0, col);
                        c.rect(l, v, r - l, 1, 0, col);
                    }
                }
            }
            for i in (0..items.len())
                .filter(|&i| Some(i) != primary)
                .chain(primary)
            {
                let item = &items[i];
                if item.hidden {
                    continue;
                }
                let bounds = view.bounds(item.rect);
                let (a, d, bw, bh) = bounds;
                if a > x + w + 32 || d > y + h + 32 || a + bw < x - 32 || d + bh < y - 32 {
                    continue;
                }
                let endpoint = workspace::connected(item, &live);
                let board = endpoint
                    .and_then(|s| s.keyboard)
                    .and_then(|id| boards.iter().find(|b| b.t.device == id));
                let selected =
                    editor && (primary == Some(i) || self.stage.edit.selected.contains(&i));
                if item.custom.is_some() {
                    custom::draw_virtual(c, bounds, item, tiles.get(i), f, p.scene.glow);
                } else {
                    device_art::draw(
                        c,
                        bounds,
                        view.clip,
                        item,
                        tiles.get(i),
                        board,
                        &self.keys,
                        p,
                        f,
                        (endpoint.is_some()
                            || self.stage.tool == Tool::Zones && editor
                            || !editor && self.layers.open)
                            && !external,
                    );
                }
                if !editor
                    || matches!(self.stage.tool, Tool::Zones | Tool::Check)
                    || (self.stage.tool == Tool::Custom && item.custom.is_some())
                {
                    continue;
                }
                let edge = if item.locked { 0xffbc75 } else { MINT };
                if selected {
                    for (left, top, ww, hh) in [
                        (a - 4, d - 4, bw + 8, 1),
                        (a - 4, d + bh + 3, bw + 8, 1),
                        (a - 4, d - 4, 1, bh + 8),
                        (a + bw + 3, d - 4, 1, bh + 8),
                    ] {
                        c.rect(left, top, ww, hh, 0, edge);
                    }
                    if !item.locked && primary == Some(i) {
                        c.rect(a + bw - 5, d + bh - 5, 13, 13, 5, 0x101722);
                        c.rect(a + bw - 3, d + bh - 3, 9, 9, 3, MINT);
                    }
                }
                if self.stage.tool == Tool::Strips && primary == Some(i) {
                    continue;
                }
                let name = device_name(i, &p.scene, &live, &boards);
                let label = format!("{}{}", if item.locked { "▣  " } else { "" }, name);
                let width = (label.chars().count() as i32 * 8 + 27).clamp(70, 204);
                let left = a.clamp(x + 4, x + w - width - 4);
                let top = if d - 28 >= y { d - 28 } else { d + bh + 6 };
                if top + 22 < y + h
                    && !items.iter().enumerate().any(|(j, o)| {
                        let (ox, oy, ow, oh) = view.bounds(o.rect);
                        j != i
                            && !o.hidden
                            && left < ox + ow
                            && left + width > ox
                            && top < oy + oh
                            && top + 22 > oy
                    })
                {
                    c.rect(left, top, width, 21, 9, 0x101722);
                    c.rect(
                        left + 6,
                        top + 8,
                        5,
                        5,
                        5,
                        if endpoint.is_some() { MINT } else { DIM },
                    );
                    c.text(
                        left + 16,
                        top,
                        width - 18,
                        21,
                        12,
                        if selected { WHITE } else { DIM },
                        &label,
                        false,
                    );
                }
            }
            if editor {
                if let Some(u) = self.stage.edit.guides[0] {
                    c.rect(view.point(u, 0).0, y, 1, h, 0, MINT);
                }
                if let Some(v) = self.stage.edit.guides[1] {
                    c.rect(x, view.point(0, v).1, w, 1, 0, MINT);
                }
            }
            if let Some(id) = candidate {
                let name = EFFECTS.get(id).map_or(tr("Couleur fixe"), |e| e.id);
                c.rect(x + w - 152, y + 6, 144, 24, 10, 0x151b24);
                c.text(x + w - 152, y + 6, 144, 24, 13, MINT, name, true);
            }
        });
    }
}
