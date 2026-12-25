//! Zone membership and paint live in the scene. The gesture, current selection
//! and text inputs belong to the editor and never change the hardware layout.
use super::*;
use std::collections::BTreeSet;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

pub(super) type Address = (usize, usize);
pub(super) type Point = (i32, i32);
type Selection = BTreeSet<Address>;
const ROWS: usize = 3;

#[derive(Clone, Copy)]
pub(super) struct Dot(pub(super) Address, pub(super) Point);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tool {
    #[default]
    Rectangle,
    Lasso,
    Brush,
    Erase,
    Pick,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Input {
    Name,
    Hex,
}

#[derive(Default)]
pub(super) struct ZonesEditor {
    tool: Tool,
    selected: Selection,
    // Snapshot once: toggling during a drag must not depend on mouse frequency.
    base: Selection,
    path: Vec<Point>,
    name: String,
    color: Option<u32>,
    input: Option<(Input, String)>,
    page: usize,
    missing_keys: bool,
}

fn parse_hex(text: &str) -> Option<u32> {
    if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}

fn rgb(color: u32) -> [u8; 3] {
    [(color >> 16) as u8, (color >> 8) as u8, color as u8]
}

fn enclosed(path: &[Point], (x, y): Point) -> bool {
    let Some(&(mut a, mut b)) = path.last() else {
        return false;
    };
    let mut inside = false;
    for &(u, v) in path {
        if (b > y) != (v > y) && ((x - a) as f64) < (u - a) as f64 * (y - b) as f64 / (v - b) as f64
        {
            inside = !inside;
        }
        (a, b) = (u, v);
    }
    inside
}

fn on_stroke((x, y): Point, (a, b): Point, (u, v): Point) -> bool {
    let (dx, dy) = ((u - a) as f32, (v - b) as f32);
    let (x, y) = ((x - a) as f32, (y - b) as f32);
    let t = ((x * dx + y * dy) / (dx * dx + dy * dy).max(1.)).clamp(0., 1.);
    (x - dx * t).hypot(y - dy * t) <= 5.
}

pub(super) fn nearest(dots: &[Dot], (x, y): Point) -> Option<Dot> {
    // Primary item is drawn last, so it wins exact overlaps.
    let dist = |d: &Dot| {
        let (a, b) = d.1;
        (a - x).pow(2) + (b - y).pow(2)
    };
    dots.iter()
        .rev()
        .min_by_key(|d| dist(d))
        .filter(|d| dist(d) <= 14 * 14)
        .copied()
}

impl ZonesEditor {
    fn ink(&self) -> u32 {
        self.color.unwrap_or(COLORS[9])
    }
    fn start(&mut self, pos: Point, ctrl: bool) {
        self.path.clear();
        self.path.push(pos);
        self.base.clear();
        if ctrl && matches!(self.tool, Tool::Rectangle | Tool::Lasso) {
            self.base.clone_from(&self.selected);
        } else if !self.selected.is_empty() && matches!(self.tool, Tool::Rectangle | Tool::Lasso) {
            self.name.clear();
        }
        self.missing_keys = false;
    }
    fn select(&mut self, dots: &[Dot], pos: Point) {
        let (a, b) = self.path[0];
        let (x, y) = pos;
        if self.tool == Tool::Rectangle {
            self.path.truncate(1);
        }
        if self.tool == Tool::Lasso && self.path.len() >= 256 {
            // Retain every other vertex, including the start, on long strokes.
            self.path = self.path.iter().step_by(2).copied().collect();
        }
        if self.path.last() != Some(&pos) {
            self.path.push(pos);
        }
        self.selected.clone_from(&self.base);
        let click = self.path.len() <= 2 && (a - x).abs().max((b - y).abs()) < 4;
        let target = click.then(|| nearest(dots, pos)).flatten();
        let mut rows = std::collections::HashMap::<i32, Vec<f64>>::new();
        let (min_x, min_y, max_x, max_y) = self
            .path
            .iter()
            .fold((a, b, a, b), |(l, t, r, d), &(u, v)| {
                (l.min(u), t.min(v), r.max(u), d.max(v))
            });
        for &Dot(addr, p) in dots {
            let hit = if click {
                target.is_some_and(|Dot(key, pt)| key.0 == addr.0 && pt == p)
            } else if self.tool == Tool::Lasso {
                // Scan-convert each distinct LED row once instead of traversing
                // the entire polygon for every LED in a long strip.
                if p.0 < min_x || p.0 > max_x || p.1 < min_y || p.1 > max_y {
                    continue;
                }
                if dots.len() < 256 {
                    enclosed(&self.path, p)
                } else {
                    let xs = rows.entry(p.1).or_insert_with(|| {
                        let mut xs = vec![];
                        let (mut a, mut b) = *self.path.last().unwrap();
                        for &(u, v) in &self.path {
                            if (b > p.1) != (v > p.1) {
                                xs.push(
                                    a as f64 + (u - a) as f64 * (p.1 - b) as f64 / (v - b) as f64,
                                );
                            }
                            (a, b) = (u, v);
                        }
                        xs.sort_unstable_by(f64::total_cmp);
                        xs
                    });
                    xs.partition_point(|&x| x <= p.0 as f64) % 2 == 1
                }
            } else {
                (a.min(x)..=a.max(x)).contains(&p.0) && (b.min(y)..=b.max(y)).contains(&p.1)
            };
            if hit && !self.selected.remove(&addr) {
                self.selected.insert(addr);
            }
        }
    }

    fn finish_input(&mut self) -> bool {
        match self.input.take() {
            Some((Input::Name, text)) => self.name = text.trim().into(),
            Some((Input::Hex, text)) if !text.is_empty() => {
                let Some(color) = parse_hex(&text) else {
                    self.input = Some((Input::Hex, text));
                    return false;
                };
                self.color = Some(color);
            }
            _ => {}
        }
        true
    }

    fn save(&mut self, scene: &mut Arc<scene::Scene>) {
        if self.selected.is_empty() || self.name.is_empty() {
            return;
        }
        let mut members = self.selected.clone();
        // Updating the visible part of a group must not drop a hidden desktop
        // device or a temporarily disconnected strip extension.
        if let Some(old) = scene.zones.named.get(&self.name) {
            members.extend(
                old.iter()
                    .copied()
                    .filter(|&address| !visible(scene, address)),
            );
        }
        let named = &mut Arc::make_mut(scene).zones.named;
        named.insert(self.name.clone(), members);
        self.page = named
            .keys()
            .position(|k| k == &self.name)
            .unwrap_or_default()
            / ROWS;
    }
}

fn visible(scene: &scene::Scene, (i, led): Address) -> bool {
    scene
        .items
        .get(i)
        .is_some_and(|item| !item.hidden && led < item.count)
}

fn paint(
    scene: &mut Arc<scene::Scene>,
    addresses: impl IntoIterator<Item = Address>,
    color: Option<[u8; 3]>,
) {
    for (i, led) in addresses {
        if visible(scene, (i, led)) && scene.zones.color(i, led) != color {
            Arc::make_mut(scene).zones.paint(i, led, color);
        }
    }
}

#[derive(Clone, Copy)]
enum Control {
    Tool(Tool),
    Keys(&'static str),
    All,
    None,
    Color(u32),
    Field(Input),
    Fill(bool),
    Page(usize),
    Recall(usize),
    Delete(usize),
    Save,
}

impl ZonesEditor {
    // Drawing and hit testing use the same positions, including paged rows.
    fn controls(
        &self,
        c: Option<&Canvas>,
        hit: Option<Point>,
        scene: &scene::Scene,
        panel: Box2,
    ) -> Option<Control> {
        use Control as C;
        let (left, top, width, height) = panel;
        let x = left + 13;
        let y = top + 10;
        let named = &scene.zones.named;
        let pages = named.len().div_ceil(ROWS).max(1);
        let page = self.page.min(pages - 1);
        let mut action = None;
        let mut button = |dx, dy, w, text: &str, active: bool, enabled: bool, op: Control| {
            let (a, b) = (x + dx, y + dy);
            if enabled && hit.is_some_and(|(u, v)| inside((a, b, w, 31), u, v)) {
                action = Some(op);
            }
            if let Some(c) = c {
                let field = matches!(op, C::Field(_));
                let edge = if active { MINT } else { 0x343b47 };
                let fill = if field {
                    0x10151c
                } else if active {
                    0x1b3c35
                } else {
                    0x222933
                };
                c.rect(a, b, w, 31, 11, edge);
                c.rect(a + 1, b + 1, w - 2, 29, 10, fill);
                let ink = if !enabled {
                    0x748092
                } else if matches!(op, C::Delete(_)) {
                    0xff9a94
                } else if active {
                    MINT
                } else {
                    WHITE
                };
                c.text(a + 4, b, w - 8, 31, 13, ink, text, true);
            }
        };
        let has_selection = !self.selected.is_empty();
        let name_buf = self
            .input
            .as_ref()
            .filter(|v| v.0 == Input::Name)
            .map(|v| v.1.as_str());
        let hex_buf = self
            .input
            .as_ref()
            .filter(|v| v.0 == Input::Hex)
            .map(|v| v.1.as_str());
        let name = name_buf.unwrap_or(&self.name);
        let hint = if self.missing_keys {
            "Touches indisponibles"
        } else if hex_buf.is_some() {
            "Format : #RRGGBB"
        } else if name_buf.is_some() {
            "Entrée : valider · Échap : annuler"
        } else {
            "Ctrl + geste : ajouter ou retirer"
        };
        if let Some(c) = c {
            c.rect(left, top, width, height, 20, PANEL);
            c.text(
                x,
                y,
                114,
                31,
                13,
                WHITE,
                &format!("{} · {}", tr("Sélection"), self.selected.len()),
                false,
            );
            c.text(x, y + 109, 230, 21, 12, DIM, hint, false);
            c.text(x, y + 137, 230, 25, 15, WHITE, "Peinture", false);
            c.text(
                x,
                y + 351,
                158,
                31,
                14,
                WHITE,
                &format!("{} · {}", tr("Zones enregistrées"), named.len()),
                false,
            );
            for offset in [134, 345] {
                c.rect(x, y + offset, 230, 1, 0, 0x303844);
            }
        }
        button(114, 0, 48, "Tout", false, true, C::All);
        button(168, 0, 62, "Aucune", false, has_selection, C::None);
        for (dx, dy, w, label, tool) in [
            (0, 38, 112, "Rectangle", Tool::Rectangle),
            (118, 38, 112, "Lasso", Tool::Lasso),
            (0, 165, 73, "Pinceau", Tool::Brush),
            (79, 165, 72, "Gomme", Tool::Erase),
            (157, 165, 73, "Pipette", Tool::Pick),
        ] {
            button(dx, dy, w, label, self.tool == tool, true, C::Tool(tool));
        }
        for (k, label) in ["WASD", "ZQSD", "Flèches"].into_iter().enumerate() {
            button(79 * k as i32, 76, 72, label, false, true, C::Keys(label));
        }
        let hex = hex_buf.map_or_else(|| format!("#{:06X}", self.ink()), |s| format!("#{s}│"));
        button(
            0,
            268,
            230,
            &hex,
            hex_buf.is_some(),
            true,
            C::Field(Input::Hex),
        );
        if let Some(c) = c {
            c.rect(x + 9, y + 274, 19, 19, 7, self.ink());
        }
        button(0, 306, 112, "Remplir", false, has_selection, C::Fill(true));
        button(
            118,
            306,
            112,
            "Effacer",
            false,
            has_selection,
            C::Fill(false),
        );
        button(
            160,
            351,
            32,
            "‹",
            false,
            pages > 1,
            C::Page((page + pages - 1) % pages),
        );
        button(
            198,
            351,
            32,
            "›",
            false,
            pages > 1,
            C::Page((page + 1) % pages),
        );
        let display = if name_buf.is_some() {
            format!("{name}│")
        } else if name.is_empty() {
            tr("Nom de la zone").to_owned()
        } else {
            name.to_owned()
        };
        button(
            0,
            389,
            143,
            &display,
            name_buf.is_some(),
            true,
            C::Field(Input::Name),
        );
        let save = if named.contains_key(name.trim()) {
            "Actualiser"
        } else {
            "Créer"
        };
        button(
            149,
            389,
            81,
            save,
            false,
            has_selection && !name.trim().is_empty(),
            C::Save,
        );
        if named.is_empty() {
            if let Some(c) = c {
                c.text(x, y + 440, 230, 24, 14, DIM, "Aucune zone", true);
                c.text(
                    x,
                    y + 465,
                    230,
                    24,
                    12,
                    DIM,
                    "Sélectionne des LED sur la scène.",
                    true,
                );
            }
        }
        for (row, (key, members)) in named.iter().skip(page * ROWS).take(ROWS).enumerate() {
            let i = page * ROWS + row;
            let dy = 429 + 39 * row as i32;
            button(
                0,
                dy,
                143,
                &format!("{key} · {}", members.len()),
                key == &self.name,
                true,
                C::Recall(i),
            );
            button(149, dy, 81, "Supprimer", false, true, C::Delete(i));
        }
        for (k, color) in COLORS.iter().copied().enumerate() {
            let (a, b) = (x + 39 * (k as i32 % 6), y + 204 + 31 * (k as i32 / 6));
            if hit.is_some_and(|(u, v)| inside((a, b, 35, 26), u, v)) {
                action = Some(C::Color(color));
            }
            if let Some(c) = c {
                if color == self.ink() {
                    c.rect(a, b, 35, 26, 10, WHITE);
                }
                c.rect(a + 1, b + 1, 33, 24, 9, BG);
                c.rect(a + 3, b + 3, 29, 20, 7, color);
            }
        }
        action
    }
}

fn key_index(board: Option<&bindings::Board>, led: usize) -> Option<usize> {
    match board {
        Some(b) => b.keys.get(led).copied().flatten(),
        None => Some(led),
    }
}

fn key_selection(g: &State, keys: &[Key], group: &str) -> Selection {
    let labels = match group {
        "WASD" => ["W", "A", "S", "D"],
        "ZQSD" => ["Z", "Q", "S", "D"],
        _ => ["←", "↑", "↓", "→"],
    };
    let mut result = Selection::new();
    for (i, item) in g.p.scene.items.iter().enumerate() {
        if item.hidden || item.shape != scene::Shape::Keys {
            continue;
        }
        let board = workspace::connected(item, &g.surfaces)
            .and_then(|s| g.rig.boards.iter().find(|b| Some(b.t.device) == s.keyboard));
        for led in 0..item.count {
            let Some(k) = key_index(board, led).and_then(|index| keys.get(index)) else {
                continue;
            };
            if k.w > 0
                && labels
                    .iter()
                    .any(|label| k.name.eq_ignore_ascii_case(label))
            {
                result.insert((i, led));
            }
        }
    }
    result
}

impl App {
    // Match the tile order, binding and sample used by the output engine. Only
    // the final projection into screen coordinates depends on camera zoom.
    pub(super) fn zone_dots(&self, p: &Profile, view: View) -> Vec<Dot> {
        let (tiles, surfaces, boards) = {
            let g = self.shared.lock().unwrap();
            (g.tiles.clone(), g.surfaces.clone(), g.rig.boards.clone())
        };
        let mut dots = Vec::new();
        let primary = self.stage.edit.primary(&p.scene);
        for i in (0..p.scene.items.len())
            .filter(|&i| Some(i) != primary)
            .chain(primary)
        {
            let item = &p.scene.items[i];
            if item.hidden {
                continue;
            }
            let Some(tile) = tiles.get(i) else { continue };
            let (left, top, width, height) = view.bounds(item.rect);
            let surface = workspace::connected(item, &surfaces);
            let board =
                surface.and_then(|s| boards.iter().find(|b| Some(b.t.device) == s.keyboard));
            let (bw, bh) = (width as f32, height as f32);
            let [u, v] = item.local(0., 0.);
            let length = |[a, b]: [f32; 2]| ((a - u) * bw).hypot((b - v) * bh).max(0.01);
            let (w, h) = (length(item.local(1., 0.)), length(item.local(0., 1.)));
            let screen = |[a, b]: [f32; 2]| {
                (
                    left + (a * bw).round() as i32,
                    top + (b * bh).round() as i32,
                )
            };
            for (led, sample) in tile.samples.iter().take(item.count).enumerate() {
                if let Some(model) = &item.custom {
                    if led < model.points.len() {
                        let [u, v] = model.point(led);
                        let point = screen(item.local(u, v));
                        if inside(view.clip, point.0, point.1) {
                            dots.push(Dot((i, led), point));
                        }
                    }
                    continue;
                }
                let [x, y] = sample.center;
                let mut address = led;
                let mut point = view.point(i32::from(x) * 1000 / 320, i32::from(y) * 1000 / 200);
                // The artwork insets caps, segments and matrix cells. Use their
                // actual centers, not effect pixels quantized to 320 × 200.
                match item.shape {
                    scene::Shape::Keys => {
                        if let Some(k) = key_index(board, led).filter(|&k| k < self.keys.len()) {
                            let key = &self.keys[k];
                            if key.w <= 0 {
                                continue;
                            }
                            let (dx, dy) = p.offsets.get(k).copied().unwrap_or_default();
                            let edge = (h.min(w) * 0.049).min(w * 0.042);
                            let u = (key.x + dx).clamp(0, 840 - key.w) as f32 + key.w as f32 / 2.;
                            let v = (key.y + dy).clamp(0, 252 - key.h) as f32 + key.h as f32 / 2.;
                            point = screen(item.local(
                                0.5 + (u / 840. - 0.5) * (1. - 2. * edge / w),
                                0.5 + (v / 252. - 0.5) * (1. - 2. * edge / h),
                            ));
                        }
                    }
                    scene::Shape::Line => {
                        if item.strip.custom() || (item.count == 1 && item.strip.single.is_some()) {
                            let (t, _) = scene::site(led, item.count, item.count, false);
                            point = screen(item.line_point(t));
                        } else {
                            // Ordinary strips are drawn as inset segments in rail order.
                            // The segment index is not necessarily the physical address.
                            let inset = (h.min(w * 0.33).clamp(1., 36.) * 0.44 / w).min(0.45);
                            let t = (led as f32 + 0.5) / item.count as f32;
                            address = item.strip.address(led, item.count);
                            point =
                                screen(item.strip.path_point(item, inset + t * (1. - 2. * inset)));
                        }
                    }
                    scene::Shape::Grid => {
                        let n = item.count;
                        let cols = if item.columns == n {
                            (n as f32).sqrt().ceil() as usize
                        } else {
                            item.columns
                        };
                        let size = (w / cols as f32).min(h / n.div_ceil(cols) as f32);
                        let (u, v) =
                            scene::site(led, n, cols, surface.is_some_and(|s| s.serpentine));
                        point = screen(item.local(
                            0.5 + (u - 0.5) * (1. - size / w),
                            0.5 + (v - 0.5) * (1. - size / h),
                        ));
                    }
                    _ => {}
                }
                if inside(view.clip, point.0, point.1) {
                    dots.push(Dot((i, address), point));
                }
            }
        }
        dots
    }

    pub(super) fn zones_panel(&self, c: &Canvas, p: &Profile, _view: View, panel: Box2) {
        self.stage.zones.controls(Some(c), None, &p.scene, panel);
    }

    pub(super) fn zones_click(
        &mut self,
        x: i32,
        y: i32,
        ctrl: bool,
        view: View,
        panel: Box2,
    ) -> bool {
        use Control as C;
        let pos = (x, y);
        if !self.stage.full && inside(panel, x, y) {
            let mut g = self.shared.lock().unwrap();
            let editor = &mut self.stage.zones;
            let Some(op) = editor.controls(None, Some(pos), &g.p.scene, panel) else {
                return true;
            };
            editor.missing_keys = false;
            if matches!(op, C::Color(_)) && matches!(editor.input, Some((Input::Hex, _))) {
                editor.input = None;
            } else if !editor.finish_input() {
                return true;
            }
            match op {
                C::Tool(tool) => editor.tool = tool,
                C::Color(color) => editor.color = Some(color),
                C::Field(field) => editor.input = Some((field, String::new())),
                C::Save => editor.save(&mut g.p.scene),
                C::Fill(fill) => paint(
                    &mut g.p.scene,
                    editor.selected.iter().copied(),
                    fill.then(|| rgb(editor.ink())),
                ),
                C::None => {
                    editor.selected.clear();
                    editor.name.clear();
                }
                C::All => {
                    editor.selected =
                        g.p.scene
                            .items
                            .iter()
                            .enumerate()
                            .filter(|(_, item)| !item.hidden)
                            .flat_map(|(i, item)| (0..item.count).map(move |led| (i, led)))
                            .collect();
                    editor.name.clear();
                }
                C::Keys(group) => {
                    let keys = key_selection(&g, &self.keys, group);
                    if keys.is_empty() {
                        editor.missing_keys = true;
                    } else if ctrl {
                        editor.selected = editor
                            .selected
                            .symmetric_difference(&keys)
                            .copied()
                            .collect();
                    } else {
                        editor.selected = keys;
                        editor.name = tr(group).into();
                    }
                }
                C::Page(page) => editor.page = page,
                C::Recall(i) | C::Delete(i) => {
                    if let Some(key) = g.p.scene.zones.named.keys().nth(i).cloned() {
                        if matches!(op, C::Delete(_)) {
                            Arc::make_mut(&mut g.p.scene).zones.named.remove(&key);
                            if editor.name == key {
                                editor.name.clear();
                            }
                        } else {
                            let members = &g.p.scene.zones.named[&key];
                            editor.selected = members
                                .iter()
                                .copied()
                                .filter(|&a| visible(&g.p.scene, a))
                                .collect();
                            editor.name = key;
                        }
                    }
                }
            }
            return true;
        }
        if !inside(view.clip, x, y) {
            return false;
        }
        if !self.stage.zones.finish_input() {
            return true;
        }
        self.stage.zones.start(pos, ctrl);
        self.drag = 8;
        self.zones_move(x, y, view);
        true
    }

    pub(super) fn zones_move(&mut self, x: i32, y: i32, view: View) {
        let p = self.shared.lock().unwrap().p.clone();
        let dots = self.zone_dots(&p, view);
        let editor = &mut self.stage.zones;
        let Some(&last) = editor.path.last() else {
            return;
        };
        let pos = (x, y);
        match editor.tool {
            Tool::Rectangle | Tool::Lasso => editor.select(&dots, pos),
            Tool::Pick => {
                if let Some(Dot((i, led), _)) = nearest(&dots, pos) {
                    let g = self.shared.lock().unwrap();
                    let color = p.scene.zones.color(i, led).or_else(|| {
                        let sample = g.tiles.get(i)?.samples.get(led)?;
                        let level = p.level.max(1);
                        Some(
                            sample
                                .color(&g.frame, 100)
                                .map(|v| ((i32::from(v) * 100 + level / 2) / level).min(255) as u8),
                        )
                    });
                    if let Some(rgb) = color {
                        editor.color = Some(tone(rgb, 1.));
                    }
                }
            }
            Tool::Brush | Tool::Erase => {
                editor.path[0] = pos;
                if !inside(view.clip, x, y) {
                    return;
                }
                let near = nearest(&dots, pos);
                let mut g = self.shared.lock().unwrap();
                let addresses = dots.iter().filter_map(|&Dot(addr, pt)| {
                    let direct =
                        near.is_some_and(|Dot(target, center)| target.0 == addr.0 && pt == center);
                    let crossed = last != pos
                        && inside(view.clip, last.0, last.1)
                        && on_stroke(pt, last, pos);
                    (direct || crossed).then_some(addr)
                });
                paint(
                    &mut g.p.scene,
                    addresses,
                    (editor.tool == Tool::Brush).then(|| rgb(editor.ink())),
                );
            }
        }
    }

    pub(super) fn zones_release(&mut self) {
        self.stage.zones.path.clear();
        self.stage.zones.base.clear();
    }

    pub(super) fn zones_key(&mut self, ch: char) -> bool {
        use slint::platform::Key as K;
        let editor = &mut self.stage.zones;
        let Some((field, text)) = &mut editor.input else {
            return false;
        };
        if ch == char::from(K::Escape) {
            editor.input = None;
        } else if ch == char::from(K::Return) || ch == char::from(K::Tab) {
            let save = *field == Input::Name && ch == char::from(K::Return);
            if editor.finish_input() && save {
                editor.save(&mut self.shared.lock().unwrap().p.scene);
            }
        } else if ch == char::from(K::Backspace) {
            text.pop();
        } else if *field == Input::Hex {
            if ch.is_ascii_hexdigit() && text.len() < 6 {
                text.push(ch.to_ascii_uppercase());
            }
        } else if !ch.is_control()
            && !('\u{e000}'..='\u{f8ff}').contains(&ch)
            && text.chars().count() < 32
        {
            text.push(ch);
        }
        true
    }
}

impl App {
    pub(in super::super) fn lighting_sites(
        &self,
        p: &Profile,
    ) -> impl Iterator<Item = ((usize, usize), (i32, i32))> {
        self.zone_dots(p, self.lighting_view(&p.scene))
            .into_iter()
            .map(|Dot(address, pos)| (address, pos))
    }

    pub(in super::super) fn lighting_select(&mut self, x: i32, y: i32, ctrl: bool) -> bool {
        let p = {
            let mut g = self.shared.lock().unwrap();
            if g.wled_active || g.game_frame.is_some() {
                return false;
            }
            if g.p.scene.items.is_empty() {
                if self.typing_active(&g.p) {
                    let bx = (x - self.layout.board_x()) * 866 / self.layout.board() - 14;
                    let by = (y - 76) * 866 / self.layout.board() - 16;
                    for (i, key) in self.keys.iter().enumerate() {
                        let (dx, dy) = g.p.offsets[i];
                        let left = key.x + dx;
                        let top = key.y + dy;
                        if (left..left + key.w).contains(&bx) && (top..top + key.h).contains(&by) {
                            let point = models::pixel(left + key.w / 2, top + key.h / 2);
                            g.pulses.push(Instant::now(), point);
                            return true;
                        }
                    }
                }
                return false;
            }
            g.p.clone()
        };
        let view = self.lighting_view(&p.scene);
        if !inside(view.clip, x, y) {
            return false;
        }
        let hit = nearest(&self.zone_dots(&p, view), (x, y));
        if p.playback_mix()
            .layers
            .iter()
            .any(|l| matches!(l.source, compositor::Source::Reactive(_)))
        {
            let mut s = self.shared.lock().unwrap();
            let point = hit
                .as_ref()
                .and_then(|Dot((i, k), _)| s.tiles.get(*i)?.samples.get(*k).map(|d| d.center))
                .unwrap_or_else(|| view.tap(x, y));
            s.pulses.push(Instant::now(), point);
        }
        if !p.is_manual() {
            return true;
        }
        let selection = &mut self.layers.selection;
        if !ctrl {
            selection.clear();
        }
        if let Some(Dot(addr, _)) = hit {
            if !selection.insert(addr) {
                selection.remove(&addr);
            }
        }
        true
    }

    pub(in super::super) fn lighting_rings(&self, c: &Canvas, p: &Profile) {
        self.zones_overlay(c, p, self.lighting_view(&p.scene));
    }

    pub(super) fn zones_overlay(&self, c: &Canvas, p: &Profile, view: View) {
        let editor = &self.stage.zones;
        let (left, top, w, h) = view.clip;
        let (selection, gesture) = if self.tab == 0 {
            (&self.layers.selection, &[][..])
        } else {
            (&editor.selected, editor.path.as_slice())
        };
        if selection.is_empty() && gesture.len() < 2 {
            return;
        }
        // A single clipped texture instead of thousands of Slint nodes on strips.
        let Some(mut map) = Pixmap::new(w as u32, h as u32) else {
            return;
        };
        let mut ink = Paint::default();
        ink.anti_alias = true;
        let [r, g, b] = rgb(MINT);
        if gesture.len() >= 2 {
            let mut path = PathBuilder::new();
            let (x, y) = gesture[0];
            path.move_to((x - left) as f32, (y - top) as f32);
            if editor.tool == Tool::Rectangle {
                let (u, v) = gesture[1];
                path.line_to((u - left) as f32, (y - top) as f32);
                path.line_to((u - left) as f32, (v - top) as f32);
                path.line_to((x - left) as f32, (v - top) as f32);
            } else {
                for &(u, v) in &gesture[1..] {
                    path.line_to((u - left) as f32, (v - top) as f32);
                }
            }
            path.close();
            if let Some(path) = path.finish() {
                ink.set_color_rgba8(r, g, b, 28);
                map.fill_path(&path, &ink, FillRule::EvenOdd, Transform::identity(), None);
                ink.set_color_rgba8(r, g, b, 245);
                map.stroke_path(
                    &path,
                    &ink,
                    &Stroke {
                        width: 1.5,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
        }
        let mut rings = PathBuilder::new();
        for Dot(addr, (x, y)) in self.zone_dots(p, view) {
            if selection.contains(&addr) {
                rings.push_circle((x - left) as f32, (y - top) as f32, 5.);
            }
        }
        if let Some(path) = rings.finish() {
            for (width, [a, d, e]) in [(3.5, rgb(BG)), (1.7, [r, g, b])] {
                ink.set_color_rgba8(a, d, e, 255);
                map.stroke_path(
                    &path,
                    &ink,
                    &Stroke {
                        width,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
        }
        c.rgba(left, top, w, h, &map);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dots() -> [Dot; 4] {
        [
            Dot((0, 3), (0, 0)),
            Dot((1, 0), (12, 4)),
            Dot((1, 1), (12, 12)),
            Dot((1, 2), (25, 0)),
        ]
    }

    #[test]
    fn rectangle_drag_is_direction_independent_and_ctrl_toggles_from_the_original_set() {
        let mut editor = ZonesEditor::default();
        editor.selected.insert((0, 3));
        editor.start((14, 6), true);
        editor.select(&dots(), (-1, -1));
        assert_eq!(editor.selected, [(1, 0)].into());
        editor.select(&dots(), (10, 1));
        assert_eq!(editor.selected, [(0, 3), (1, 0)].into());
    }

    #[test]
    fn concave_lasso_closes_its_last_edge_without_selecting_the_cutout() {
        let path = [(-1, -1), (17, -1), (17, 7), (7, 7), (7, 17), (-1, 17)];
        assert!(enclosed(&path, (0, 0)));
        assert!(enclosed(&path, (12, 4)));
        assert!(!enclosed(&path, (12, 12)));
        assert!(!enclosed(&path, (-2, 0)));
    }

    #[test]
    fn a_fast_stroke_hits_intermediate_leds_but_not_its_infinite_extension() {
        assert!(on_stroke((12, 4), (0, 0), (20, 6)));
        assert!(!on_stroke((12, 12), (0, 0), (20, 6)));
        assert!(!on_stroke((25, 0), (0, 0), (16, 0)));
    }

    #[test]
    fn hex_entry_rejects_partial_colors_and_preserves_leading_zeroes() {
        assert_eq!(parse_hex("0133cA"), Some(0x0133ca));
        assert_eq!(parse_hex("123"), None);
        assert_eq!(parse_hex("ABCDEG"), None);
    }

    #[test]
    fn calibrated_shortcuts_follow_labels_and_physical_wiring_not_model_order() {
        let shared = initial(Profile::default());
        let mut g = shared.lock().unwrap();
        let live = vec![workspace::fixture("hid", 4, 17)];
        workspace::reconcile(&mut g.p.scene, &live);
        g.surfaces = Arc::new(live);
        g.rig.update(vec![scene::Topology {
            device: 17,
            revision: 1,
            name: "test".into(),
            stable: None,
            model: None,
            zones: 0,
            leds: vec![(0, 24), (1, 25), (2, 26), (3, 27)],
        }]);
        let keys = layout();
        // A, up arrow, W, unmapped on the default AZERTY keyboard.
        Arc::make_mut(&mut g.rig.boards)[0].keys = vec![Some(34), Some(75), Some(64), None];
        assert_eq!(key_selection(&g, &keys, "WASD"), [(0, 0), (0, 2)].into());
        assert_eq!(key_selection(&g, &keys, "Flèches"), [(0, 1)].into());
        Arc::make_mut(&mut g.p.scene).items[0].hidden = true;
        assert!(key_selection(&g, &keys, "WASD").is_empty());
    }

    #[test]
    fn reversed_strip_selects_the_correct_end_and_fill_skips_hidden_devices() {
        let mut p = Profile::default();
        let live = [
            workspace::fixture("aura", 6, 1),
            workspace::fixture("wled", 3, 2),
        ];
        workspace::reconcile(&mut p.scene, &live);
        let items = &mut Arc::make_mut(&mut p.scene).items;
        items[0].strip.reverse = true;
        items[1].hidden = true;
        let shared = initial(p.clone());
        shared.lock().unwrap().tiles =
            Arc::new(workspace::compile(&p.scene, &live, &[], &mut Vec::new()));
        let mut app = App::with_state(shared.clone());
        let view = app.stage_view(&p.scene);
        let dots = app.zone_dots(&p, view);
        assert_eq!(dots.len(), 6);
        let Dot(address, (x, y)) = *dots.iter().min_by_key(|dot| (dot.1).0).unwrap();
        assert_eq!(address, (0, 5));
        assert!(app.zones_click(x, y, false, view, (821, 126, 257, 570)));
        app.zones_release();
        assert_eq!(app.stage.zones.selected, [(0, 5)].into());
        app.stage.zones.name = "Bord".into();
        app.stage.zones.save(&mut p.scene);
        paint(&mut p.scene, [(0, 5), (1, 0)], Some([1, 2, 3]));
        let scene = Profile::parse(&p.encode()).scene;
        assert_eq!(scene.zones.named["Bord"], [(0, 5)].into());
        assert_eq!(scene.zones.color(0, 5), Some([1, 2, 3]));
        assert_eq!(scene.zones.color(1, 0), None);
    }

    #[test]
    fn panel_saves_and_recalls_across_devices_and_erase_restores_effects() {
        let mut p = Profile::default();
        let live = [
            workspace::fixture("hid", 87, 1),
            workspace::fixture("kone", 1, 2),
        ];
        workspace::reconcile(&mut p.scene, &live);
        let shared = initial(p.clone());
        let mut app = App::with_state(shared.clone());
        let view = app.stage_view(&p.scene);
        let panel = (821, 126, 257, 570);
        let click = |app: &mut App, dx, dy| {
            assert!(app.zones_click(panel.0 + 13 + dx, panel.1 + 10 + dy, false, view, panel));
        };
        click(&mut app, 130, 15); // All
        click(&mut app, 30, 400); // Name
        for ch in "Jeu".chars() {
            assert!(app.zones_key(ch));
        }
        click(&mut app, 175, 400); // Save
        click(&mut app, 200, 15); // None
        assert!(app.stage.zones.selected.is_empty());
        click(&mut app, 33, 440); // Recall
        assert_eq!(app.stage.zones.selected.len(), 88);
        click(&mut app, 90, 280); // Custom color
        for ch in "03A100".chars() {
            assert!(app.zones_key(ch));
        }
        click(&mut app, 32, 315); // Fill
        let scene = shared.lock().unwrap().p.scene.clone();
        assert_eq!(scene.zones.color(0, 86), Some([3, 161, 0]));
        assert_eq!(scene.zones.color(1, 0), Some([3, 161, 0]));
        click(&mut app, 172, 315); // Erase
        let scene = shared.lock().unwrap().p.scene.clone();
        assert_eq!(scene.zones.color(0, 86), None);
        assert_eq!(scene.zones.named["Jeu"].len(), 88);
        click(&mut app, 175, 440); // Delete
        assert!(shared.lock().unwrap().p.scene.zones.named.is_empty());
    }
}
