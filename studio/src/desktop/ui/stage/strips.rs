//! Edit local control points without changing physical LED addresses.
use super::*;
use scene::{Item, Shape, Strip};

#[derive(Default)]
pub(super) struct Strips {
    selected: Option<(usize, usize)>,
    slider: Option<Box2>,
    grab: (i32, i32),
}

#[derive(Clone, Copy, PartialEq)]
enum Preset {
    Line,
    Free,
    Circle,
    Rectangle,
    U,
    L,
    Monitor,
}

#[derive(Clone, Copy)]
enum Command {
    Next(i32),
    Preset(Preset),
    Reverse,
    Step(i32),
    Slider(Box2),
    Add,
    Remove,
    Close,
}

const U: [[i32; 2]; 4] = [[0, 0], [0, 1000], [1000, 1000], [1000, 0]];

fn preset(item: &Item, desk: &scene::Desk) -> Preset {
    let path = &item.strip;
    if path.circle {
        Preset::Circle
    } else if path.points.is_empty() {
        Preset::Line
    } else if path.closed && path.points == Strip::rectangle().points {
        if desk.show_monitor && item.rect == desk.monitor {
            Preset::Monitor
        } else {
            Preset::Rectangle
        }
    } else if !path.closed && path.points == U {
        Preset::U
    } else if !path.closed && path.points == U[..3] {
        Preset::L
    } else {
        Preset::Free
    }
}

fn apply_preset(scene: &mut scene::Scene, index: usize, shape: Preset) {
    let item = &mut scene.items[index];
    if item.hidden || item.locked || item.custom.is_some() {
        return;
    }
    if shape == Preset::Free && preset(item, &scene.desk) == Preset::Free {
        return;
    }
    item.shape = Shape::Line;
    item.custom_shape = true;
    let mut path = Strip::default();
    match shape {
        Preset::Line => {
            item.bend = 0;
            item.corner = false;
        }
        Preset::Circle => {
            path.circle = true;
            path.closed = true;
        }
        Preset::Free => path.points = vec![[0, 500], [330, 180], [670, 820], [1000, 500]],
        Preset::U => path.points = U.to_vec(),
        Preset::L => path.points = U[..3].to_vec(),
        Preset::Rectangle | Preset::Monitor => path = Strip::rectangle(),
    }
    if shape == Preset::Monitor {
        scene.desk.show_monitor = true;
        item.rect = scene.desk.monitor;
        item.unrotated = None;
        item.aspect = None;
    } else if shape != Preset::Line {
        // A stock strip has an aspect near 22:1. Give it enough height to
        // edit the new path, preserving its centre and rotation where possible.
        let [w, h] = item.dimensions();
        if shape == Preset::Circle || h < w / 4 {
            let size = if shape == Preset::Circle {
                [w.max(h).min(300000); 2]
            } else {
                [w, w / 2]
            };
            item.aspect = Some(size);
            item.unrotated = Some(size);
            edit::fit(item, edit::Size::Scale(1.));
        }
    }
    path.first = item.strip.first;
    path.reverse = item.strip.reverse;
    path.single = item.strip.single;
    item.strip = path;
}

fn screen((x, y, w, h): Box2, [u, v]: [f32; 2]) -> (i32, i32) {
    (
        x + (u * w as f32).round() as i32,
        y + (v * h as f32).round() as i32,
    )
}

fn handle(item: &Item, bounds: Box2, [x, y]: [i32; 2]) -> (i32, i32) {
    screen(bounds, item.local(x as f32 / 1000., y as f32 / 1000.))
}

// Invert the same affine transform used for physical LED projection, including
// the non-square bounding box used at arbitrary angles.
fn control_at(item: &Item, (x, y, w, h): Box2, px: i32, py: i32) -> [i32; 2] {
    let [a, b] = item.local(0., 0.);
    let [u, v] = item.local(1., 0.);
    let [l, m] = item.local(0., 1.);
    let (u, v, l, m) = (u - a, v - b, l - a, m - b);
    let (dx, dy) = (
        (px - x) as f32 / w as f32 - a,
        (py - y) as f32 / h as f32 - b,
    );
    let det = u * m - v * l;
    [(dx * m - dy * l) / det, (dy * u - dx * v) / det]
        .map(|n| (n.clamp(0., 1.) * 1000.).round() as i32)
}

fn change_point(item: &mut Item, k: usize, pt: [i32; 2]) {
    let Some(p) = item.strip.points.get_mut(k) else {
        return;
    };
    let old = std::mem::replace(p, pt);
    if !item.strip.valid() {
        item.strip.points[k] = old;
    }
}

fn nearest_edge(item: &Item, bounds: Box2, x: i32, y: i32) -> Option<usize> {
    let path = &item.strip;
    let n = path.points.len();
    let distance = |k: usize| {
        let (a, b) = handle(item, bounds, path.points[k]);
        let (c, d) = handle(item, bounds, path.points[(k + 1) % n]);
        let (dx, dy) = ((c - a) as f32, (d - b) as f32);
        let (u, v) = ((x - a) as f32, (y - b) as f32);
        let t = ((u * dx + v * dy) / (dx * dx + dy * dy).max(1.)).clamp(0., 1.);
        (u - t * dx).hypot(v - t * dy)
    };
    (0..n.saturating_sub(usize::from(!path.closed)))
        .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
}

impl Strips {
    fn selected(&self, item: &Item, index: usize) -> Option<usize> {
        self.selected
            .filter(|&(i, k)| i == index && k < item.strip.points.len())
            .map(|(_, k)| k)
    }

    fn insert(&mut self, item: &mut Item, index: usize, edge: usize, pt: [i32; 2]) {
        let path = &mut item.strip;
        if path.points.len() >= Strip::MAX_POINTS {
            return;
        }
        path.points.insert(edge + 1, pt);
        if path.valid() {
            self.selected = Some((index, edge + 1));
        } else {
            path.points.remove(edge + 1);
        }
    }

    fn remove(&mut self, item: &mut Item, index: usize) {
        let Some(k) = self.selected(item, index) else {
            return;
        };
        let path = &mut item.strip;
        let old = path.points.remove(k);
        if path.points.is_empty() || !path.valid() {
            path.points.insert(k, old);
        } else {
            self.selected = Some((index, k.min(path.points.len() - 1)));
        }
    }

    fn position(item: &Item) -> (usize, usize) {
        if item.count == 1 {
            (
                item.strip
                    .single
                    .unwrap_or(if item.strip.closed { 0 } else { 50 }) as usize,
                100,
            )
        } else {
            (item.strip.first % item.count, item.count - 1)
        }
    }

    fn set_position(item: &mut Item, pos: usize) {
        if item.count == 1 {
            item.strip.single = Some(pos.min(100) as u8);
        } else {
            item.strip.first = pos % item.count;
        }
    }

    // Both passes use the same local coordinates and enabled states.
    fn panel(
        &self,
        c: Option<&Canvas>,
        hit: Option<(i32, i32)>,
        scene: &scene::Scene,
        index: Option<usize>,
        (left, top, width, height): Box2,
    ) -> Option<Command> {
        let x = left + 13;
        let w = width - 26;
        let half = (w - 7) / 2;
        let mut action = None;
        let pressed = |rect| hit.is_some_and(|(x, y)| inside(rect, x, y));
        let mut button = |dx, dy, bw, label: &str, on: bool, enabled: bool, cmd| {
            let (a, b) = (x + dx, top + dy);
            if enabled && pressed((a, b, bw, 34)) {
                action = Some(cmd);
            }
            if let Some(c) = c {
                c.rect(a, b, bw, 34, 13, if on { 0x2f6659 } else { 0x343b47 });
                c.rect(
                    a + 1,
                    b + 1,
                    bw - 2,
                    32,
                    12,
                    if on { 0x1b3c35 } else { 0x222933 },
                );
                c.text(
                    a + 2,
                    b,
                    bw - 4,
                    34,
                    if bw < 45 { 19 } else { 14 },
                    if !enabled {
                        0x697483
                    } else if on {
                        MINT
                    } else {
                        WHITE
                    },
                    tr(label),
                    true,
                );
            }
        };
        let text = |dy, size, color, label: &str| {
            if let Some(c) = c {
                c.text(x, top + dy, w, 23, size, color, tr(label), false);
            }
        };
        if let Some(c) = c {
            c.rect(left, top, width, height, 20, PANEL);
            c.text(
                x,
                top + 12,
                w - 85,
                34,
                16,
                WHITE,
                tr("Tracé du ruban"),
                false,
            );
        }
        let any = scene
            .items
            .iter()
            .any(|i| !i.hidden && i.shape == Shape::Line);
        button(w - 77, 12, 35, "‹", false, any, Command::Next(-1));
        button(w - 35, 12, 35, "›", false, any, Command::Next(1));
        let Some(i) = index.filter(|&i| !scene.items[i].hidden) else {
            text(58, 14, DIM, "Sélectionne un ruban.");
            return action;
        };
        let item = &scene.items[i];
        let path = &item.strip;
        let name = device_name(i, scene, &[], &[]);
        text(52, 14, MINT, &format!("{}  ·  {} LED", name, item.count));
        if item.custom.is_some() {
            text(93, 14, DIM, "Objet virtuel");
            return action;
        }
        if item.locked {
            text(93, 14, 0xffbc75, "Ruban verrouillé");
            return action;
        }
        if item.shape != Shape::Line {
            text(93, 14, DIM, "Sélectionne un ruban.");
            button(
                0,
                128,
                w,
                "Convertir en ruban",
                false,
                true,
                Command::Preset(Preset::Line),
            );
            return action;
        }
        let current = preset(item, &scene.desk);
        for (k, (label, shape)) in [
            ("Ligne", Preset::Line),
            ("Tracé libre", Preset::Free),
            ("Cercle", Preset::Circle),
            ("Rectangle", Preset::Rectangle),
            ("Forme en U", Preset::U),
            ("Forme en L", Preset::L),
            ("Entourer l’écran", Preset::Monitor),
        ]
        .into_iter()
        .enumerate()
        {
            let k = k as i32;
            button(
                k % 2 * (half + 7),
                87 + 40 * (k / 2),
                if k == 6 { w } else { half },
                label,
                current == shape,
                true,
                Command::Preset(shape),
            );
        }
        button(
            0,
            254,
            w,
            "Sens inversé",
            path.reverse,
            true,
            Command::Reverse,
        );
        let (pos, max) = Self::position(item);
        text(
            297,
            13,
            DIM,
            if item.count == 1 {
                "Position de la LED"
            } else {
                "Première LED"
            },
        );
        button(0, 323, 38, "−", false, true, Command::Step(-1));
        button(w - 38, 323, 38, "+", false, true, Command::Step(1));
        let bar = (x + 5, top + 361, w - 10, 23);
        if let Some(c) = c {
            let value = if item.count == 1 {
                format!("{pos} %")
            } else {
                format!("{} / {}", pos + 1, item.count)
            };
            c.text(x + 40, top + 323, w - 80, 34, 15, WHITE, &value, true);
            let offset = (bar.2 - 1) * pos as i32 / max as i32;
            c.rect(bar.0, bar.1 + 10, bar.2, 4, 4, 0x394251);
            c.rect(bar.0, bar.1 + 10, offset.max(1), 4, 4, MINT);
            c.rect(bar.0 + offset - 5, bar.1 + 6, 12, 12, 12, MINT);
        }
        let count = path.points.len();
        if count == 0 {
            text(403, 13, DIM, "Choisis un tracé pour le modifier.");
        } else {
            let selected = self.selected(item, i);
            let number =
                selected.map_or_else(|| count.to_string(), |k| format!("{} / {count}", k + 1));
            text(
                390,
                13,
                DIM,
                &format!("{}  ·  {number}", tr("Points de contrôle")),
            );
            button(
                0,
                418,
                half,
                "Ajouter",
                false,
                count < Strip::MAX_POINTS,
                Command::Add,
            );
            button(
                half + 7,
                418,
                half,
                "Supprimer",
                false,
                selected.is_some() && count > if path.closed { 3 } else { 2 },
                Command::Remove,
            );
            button(
                0,
                458,
                w,
                "Fermer le tracé",
                path.closed,
                count >= 3 && path.points.first() != path.points.last(),
                Command::Close,
            );
            text(503, 13, DIM, "Glisse un point pour le déplacer.");
            text(526, 13, DIM, "Ctrl + clic : insérer un point");
        }
        if pressed(bar) {
            return Some(Command::Slider(bar));
        }
        action
    }
}

impl App {
    pub(super) fn strips_panel(&self, c: &Canvas, p: &Profile, _view: View, panel: Box2) {
        let i = self.stage.edit.primary(&p.scene);
        self.stage.strips.panel(Some(c), None, &p.scene, i, panel);
    }

    pub(super) fn strips_overlay(&self, c: &Canvas, p: &Profile, view: View) {
        let Some(i) = self.stage.edit.primary(&p.scene) else {
            return;
        };
        let item = &p.scene.items[i];
        if item.hidden || item.shape != Shape::Line {
            return;
        }
        let bounds = view.bounds(item.rect);
        if !item.locked {
            for (k, &pt) in item.strip.points.iter().enumerate() {
                let (x, y) = handle(item, bounds, pt);
                let selected = self.stage.strips.selected(item, i) == Some(k);
                c.rect(x - 8, y - 8, 17, 17, 17, BG);
                c.rect(
                    x - 6,
                    y - 6,
                    13,
                    13,
                    13,
                    if selected { MINT } else { WHITE },
                );
                c.rect(x - 3, y - 3, 7, 7, 7, if selected { BG } else { 0x536478 });
            }
        }
        let (x, y) = screen(
            bounds,
            item.line_point(if item.count == 1 { 0.5 } else { 0. }),
        );
        c.rect(x - 3, y - 3, 7, 7, 7, 0xffbc75);
        // The first point alone cannot show a direction change on a loop.
        let label = if item.count < 2 {
            "1"
        } else {
            let [a, b] = item.line_point(0.);
            let [u, v] = item.line_point(1. / (item.count - 1) as f32);
            let (dx, dy) = ((u - a) * bounds.2 as f32, (v - b) * bounds.3 as f32);
            if dx.abs() >= dy.abs() {
                if dx < 0. {
                    "1 ←"
                } else {
                    "1 →"
                }
            } else if dy < 0. {
                "1 ↑"
            } else {
                "1 ↓"
            }
        };
        let bx = if x + 50 >= view.clip.0 + view.clip.2 {
            x - 48
        } else {
            x + 10
        };
        let by = if y - 27 < view.clip.1 { y + 9 } else { y - 27 };
        c.rect(bx, by, 38, 20, 8, 0xffbc75);
        c.text(bx, by, 38, 20, 13, BG, label, true);
    }

    pub(super) fn strips_click(
        &mut self,
        x: i32,
        y: i32,
        ctrl: bool,
        view: View,
        panel: Box2,
    ) -> bool {
        let mut state = self.shared.lock().unwrap();
        let scene = &mut state.p.scene;
        let selection = self.stage.edit.primary(scene);
        let editor = &mut self.stage.strips;
        editor.slider = None;
        if inside(panel, x, y) {
            let Some(cmd) = editor.panel(None, Some((x, y)), scene, selection, panel) else {
                return true;
            };
            let Some(i) = selection else { return true };
            match cmd {
                Command::Next(step) => {
                    let len = scene.items.len() as i32;
                    for j in 1..=len {
                        let k = (i as i32 + step * j).rem_euclid(len) as usize;
                        if !scene.items[k].hidden && scene.items[k].shape == Shape::Line {
                            self.stage.edit.selected.clear();
                            self.stage.edit.select(scene, k, false);
                            editor.selected = None;
                            break;
                        }
                    }
                }
                Command::Preset(shape) => {
                    apply_preset(Arc::make_mut(scene), i, shape);
                    editor.selected = None;
                }
                cmd => {
                    let item = &mut Arc::make_mut(scene).items[i];
                    match cmd {
                        Command::Reverse => item.strip.reverse = !item.strip.reverse,
                        Command::Step(step) => {
                            let (pos, max) = Strips::position(item);
                            let pos = (pos as i32 + step).rem_euclid(max as i32 + 1);
                            Strips::set_position(item, pos as usize);
                        }
                        Command::Slider(bar) => {
                            editor.slider = Some(bar);
                            self.drag = 7;
                            slide(item, bar, x);
                        }
                        Command::Close => item.strip.closed = !item.strip.closed,
                        Command::Remove => editor.remove(item, i),
                        Command::Add => {
                            let points = &item.strip.points;
                            let n = points.len();
                            let edge = editor
                                .selected(item, i)
                                .unwrap_or(n - 2)
                                .min(if item.strip.closed { n - 1 } else { n - 2 });
                            let (a, b) = (points[edge], points[(edge + 1) % n]);
                            let pt = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
                            editor.insert(item, i, edge, pt);
                        }
                        _ => unreachable!(),
                    }
                }
            }
            return true;
        }
        let Some(i) = selection else { return false };
        let item = &scene.items[i];
        if !inside(view.clip, x, y) || item.hidden || item.locked || item.shape != Shape::Line {
            return false;
        }
        let bounds = view.bounds(item.rect);
        let nearest = item
            .strip
            .points
            .iter()
            .enumerate()
            .map(|(k, &pt)| {
                let (a, b) = handle(item, bounds, pt);
                (k, a - x, b - y)
            })
            .filter(|&(_, dx, dy)| dx.abs() <= 10 && dy.abs() <= 10)
            .min_by_key(|&(_, dx, dy)| dx * dx + dy * dy);
        if let Some((k, dx, dy)) = nearest {
            editor.selected = Some((i, k));
            editor.grab = (dx, dy);
            self.drag = 7;
            return true;
        }
        if ctrl && inside(bounds, x, y) {
            if let Some(edge) = nearest_edge(item, bounds, x, y) {
                let pt = control_at(item, bounds, x, y);
                editor.insert(&mut Arc::make_mut(scene).items[i], i, edge, pt);
                return true;
            }
        }
        editor.selected = None;
        false
    }

    pub(super) fn strips_move(&mut self, x: i32, y: i32, view: View) {
        let mut state = self.shared.lock().unwrap();
        let scene = &mut state.p.scene;
        let Some(i) = self.stage.edit.primary(scene) else {
            return;
        };
        let item = &mut Arc::make_mut(scene).items[i];
        if item.hidden || item.locked || item.shape != Shape::Line {
            return;
        }
        let editor = &self.stage.strips;
        if let Some(bar) = editor.slider {
            slide(item, bar, x);
        } else if let Some(k) = editor.selected(item, i) {
            let (dx, dy) = editor.grab;
            let pt = control_at(item, view.bounds(item.rect), x + dx, y + dy);
            change_point(item, k, pt);
        }
    }

    pub(super) fn strips_key(&mut self, ch: char) -> bool {
        use slint::platform::Key;
        if ch != char::from(Key::Delete) && ch != char::from(Key::Backspace) {
            return false;
        }
        let mut state = self.shared.lock().unwrap();
        let scene = &mut state.p.scene;
        let Some(i) = self.stage.edit.primary(scene) else {
            return false;
        };
        let item = &scene.items[i];
        if item.hidden
            || item.locked
            || item.shape != Shape::Line
            || self.stage.strips.selected(item, i).is_none()
        {
            return false;
        }
        self.stage
            .strips
            .remove(&mut Arc::make_mut(scene).items[i], i);
        true
    }
}

fn slide(item: &mut Item, (x, _, w, _): Box2, px: i32) {
    let (_, max) = Strips::position(item);
    let t = ((px - x) as f32 / (w - 1) as f32).clamp(0., 1.);
    Strips::set_position(item, (t * max as f32).round() as usize);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> scene::Scene {
        let mut scene = Arc::new(scene::Scene::default());
        workspace::reconcile(&mut scene, &[workspace::fixture("wled", 42, 1)]);
        Arc::unwrap_or_clone(scene)
    }

    #[test]
    fn handle_drag_inverts_the_mirrored_rotation_before_updating_one_point() {
        let mut s = setup();
        let item = &mut s.items[0];
        item.strip = Strip::rectangle();
        item.rect.rotation = 90;
        item.rect.mirror = true;
        let pt = control_at(item, (20, 40, 100, 400), 95, 140);
        assert_eq!(pt, [250, 750]);
        change_point(item, 1, pt);
        assert_eq!(
            item.strip.points,
            [[0, 0], [250, 750], [1000, 1000], [0, 1000]]
        );
        change_point(item, 1, [0, 0]);
        assert_eq!(item.strip.points[1], [250, 750]);
    }

    #[test]
    fn surround_uses_the_monitor_not_the_old_strip_aspect() {
        let mut s = setup();
        s.items[0].unrotated = Some([660000, 4000]);
        s.items[0].aspect = Some([660000, 4000]);
        s.desk.monitor = Placement {
            x: 70,
            y: 120,
            w: 600,
            h: 500,
            ..Placement::default()
        };
        apply_preset(&mut s, 0, Preset::Monitor);
        assert!(s.desk.show_monitor);
        let item = &s.items[0];
        assert_eq!(item.rect, s.desk.monitor);
        assert_eq!(item.dimensions(), [501000, 196000]);
        assert!(item.strip.closed && item.strip.valid());
        assert_eq!(item.strip.path_point(item, 0.5), [1., 1.]);
    }

    #[test]
    fn control_insertion_can_split_the_closing_edge_and_be_removed() {
        let mut s = setup();
        let item = &mut s.items[0];
        item.strip = Strip::rectangle();
        let mut state = Strips::default();
        state.insert(item, 0, 3, [0, 500]);
        assert_eq!(item.strip.points.len(), 5);
        state.remove(item, 0);
        assert_eq!(item.strip, Strip::rectangle());
    }

    #[test]
    fn monitor_preset_undo_restores_the_original_rail_and_backdrop() {
        let mut scene = Arc::new(setup());
        let before = scene.clone();
        let mut edit = Edit::default();
        edit.begin(&scene);
        apply_preset(Arc::make_mut(&mut scene), 0, Preset::Monitor);
        edit.end(&scene);
        assert_ne!(scene, before);
        edit.command(&mut scene, Action::Undo);
        assert_eq!(scene, before);
    }

    #[test]
    fn presets_keep_the_wiring_and_cannot_modify_a_locked_or_hidden_item() {
        let mut s = setup();
        s.items[0].strip.reverse = true;
        s.items[0].strip.first = 19;
        for shape in [
            Preset::U,
            Preset::L,
            Preset::Circle,
            Preset::Free,
            Preset::Rectangle,
            Preset::Line,
        ] {
            apply_preset(&mut s, 0, shape);
            assert!(s.valid());
            let item = &s.items[0];
            assert!(item.strip.reverse);
            assert_eq!(item.strip.first, 19);
            assert!(preset(item, &s.desk) == shape);
        }
        for (hidden, locked) in [(true, false), (false, true)] {
            s.items[0].hidden = hidden;
            s.items[0].locked = locked;
            let before = s.clone();
            apply_preset(&mut s, 0, Preset::Monitor);
            assert_eq!(s, before);
        }
    }
}
