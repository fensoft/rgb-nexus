//! Offline devices use normal scene transforms, but their LED addresses are
//! placed individually, not regenerated from a grid or a strip.
use super::*;
use scene::{Custom, Item, Scene};
use std::sync::Weak;
use tiny_skia::Point;

mod asset;
mod render;
pub(super) use render::clear_images;
#[cfg(test)]
mod tests;
pub(crate) use render::draw_virtual;

#[derive(Default)]
pub(super) struct CustomEditor {
    // Index alone is not an identity: deleting an object or applying a layout
    // can put a different LED at the same address.
    owner: Weak<Scene>,
    selected: Option<(usize, usize)>,
    grab: (i32, i32),
    message: &'static str,
}

#[derive(Clone, Copy)]
enum Command {
    New,
    Import,
    Export,
    Artwork,
    Clear,
    Delete,
    Next(i32),
    Led(i32),
}

fn fresh() -> Item {
    Item {
        family: "virtual".into(),
        name: tr("Objet virtuel").into(),
        custom: Some(Custom {
            points: vec![[500; 2]],
            ..Default::default()
        }),
        rect: Placement {
            x: 350,
            y: 260,
            w: 300,
            h: 480,
            ..Default::default()
        },
        shape: scene::Shape::Grid,
        count: 1,
        columns: 1,
        brightness: 100,
        custom_shape: true,
        binding: String::new(),
        strip: Default::default(),
        group: 0,
        hidden: false,
        locked: false,
        aspect: None,
        unrotated: None,
        bend: 0,
        corner: false,
    }
}

fn set_size(item: &mut Item, size: [u32; 2]) {
    item.aspect = Some(size);
    item.unrotated = Some(size);
    edit::fit(item, edit::Size::Physical(1.));
}

fn pointer(item: &Item, bounds: Box2, x: i32, y: i32, clamp: bool) -> Option<[i32; 2]> {
    let mut pt = Point::from_xy(x as f32, y as f32);
    render::pose(item, bounds).invert()?.map_point(&mut pt);
    let point = [pt.x, pt.y].map(|n| (1000. * n).round() as i32);
    (clamp || point.iter().all(|n| (0..=1000).contains(n))).then(|| point.map(|n| n.clamp(0, 1000)))
}

fn led(item: &Item, bounds: Box2, index: usize) -> (i32, i32) {
    let [u, v] = item.custom.as_ref().unwrap().point(index);
    let [a, b] = item.local(u, v);
    (
        bounds.0 + (a * bounds.2 as f32).round() as i32,
        bounds.1 + (b * bounds.3 as f32).round() as i32,
    )
}

fn visible(item: &Item) -> bool {
    item.custom.is_some() && !item.hidden
}

impl CustomEditor {
    fn select(&mut self, scene: &Arc<Scene>, i: usize, k: usize) {
        self.owner = Arc::downgrade(scene);
        self.selected = Some((i, k));
    }

    fn current(&self, scene: &Arc<Scene>, i: usize) -> Option<usize> {
        let (index, k) = self.selected?;
        (i == index && self.owner.as_ptr() == Arc::as_ptr(scene) && k < scene.items.get(i)?.count)
            .then_some(k)
    }

    fn remove(&mut self, scene: &mut Arc<Scene>, i: usize) -> bool {
        let Some(k) = self.current(scene, i) else {
            return false;
        };
        let item = &scene.items[i];
        if !visible(item) || item.locked {
            return false;
        }
        if item.count == 1 {
            self.message = "Dernière LED : déplace-la.";
            return true;
        }
        let s = Arc::make_mut(scene);
        let item = &mut s.items[i];
        item.custom.as_mut().unwrap().points.remove(k);
        item.count -= 1;
        item.columns = item.columns.min(item.count);
        s.zones.remove_led(i, k);
        self.selected = None;
        true
    }

    fn panel(
        &self,
        c: Option<&Canvas>,
        hit: Option<(i32, i32)>,
        scene: &Arc<Scene>,
        primary: Option<usize>,
        (a, b, width, height): Box2,
    ) -> Option<Command> {
        let (x, w) = (a + 13, width - 26);
        let half = (w - 7) / 2;
        let mut action = None;
        let mut button = |dx, dy, bw, label: &str, on, enabled: bool, cmd| {
            if enabled && hit.is_some_and(|(u, v)| inside((x + dx, b + dy, bw, 36), u, v)) {
                action = Some(cmd);
            }
            if let Some(c) = c {
                if enabled {
                    layout_art::action(c, x + dx, b + dy, bw, tr(label), on);
                } else {
                    c.rect(x + dx, b + dy, bw, 36, 13, 0x20262f);
                    c.text(x + dx, b + dy, bw, 36, 14, 0x697483, tr(label), true);
                }
            }
        };
        let text = |dy, size, color, label: &str| {
            if let Some(c) = c {
                c.text(x, b + dy, w, 24, size, color, tr(label), false);
            }
        };
        let room = scene.items.len() < scene::MAX_DEVICES;
        let any = scene.items.iter().any(visible);
        if let Some(c) = c {
            c.rect(a, b, width, height, 20, PANEL);
            c.label(x, b + 12, w - 83, 16, WHITE, "Objets virtuels");
        }
        button(w - 77, 10, 35, "‹", false, any, Command::Next(-1));
        button(w - 35, 10, 35, "›", false, any, Command::Next(1));
        button(0, 56, half, "Nouveau", true, room, Command::New);
        button(half + 7, 56, half, "Importer", false, room, Command::Import);
        if !self.message.is_empty() {
            text(530, 13, 0xffbc75, self.message);
        } else if !room {
            text(530, 13, DIM, "Limite d’appareils atteinte");
        }
        let Some(i) = primary.filter(|&i| visible(&scene.items[i])) else {
            text(
                118,
                14,
                WHITE,
                if any {
                    "Sélectionne un objet virtuel."
                } else {
                    "Crée ou importe un objet virtuel."
                },
            );
            text(145, 13, DIM, "Aucun matériel nécessaire.");
            return action;
        };
        let item = &scene.items[i];
        let custom = item.custom.as_ref().unwrap();
        text(106, 15, MINT, &device_name(i, scene, &[], &[]));
        button(
            0,
            140,
            w,
            "Exporter le modèle",
            false,
            true,
            Command::Export,
        );
        if item.locked {
            text(196, 14, 0xffbc75, "Appareil verrouillé");
            return action;
        }
        button(
            0,
            188,
            w,
            "Importer PNG / SVG",
            false,
            true,
            Command::Artwork,
        );
        button(
            0,
            230,
            w,
            "Retirer la silhouette",
            false,
            !custom.png.is_empty(),
            Command::Clear,
        );
        let selected = self.current(scene, i);
        button(0, 292, 36, "‹", false, true, Command::Led(-1));
        button(w - 36, 292, 36, "›", false, true, Command::Led(1));
        if let Some(c) = c {
            let label = selected.map_or_else(
                || format!("{} LED", item.count),
                |k| format!("LED {} / {}", k + 1, item.count),
            );
            c.text(x + 37, b + 292, w - 74, 36, 14, WHITE, &label, true);
        }
        button(
            0,
            336,
            w,
            "Supprimer la LED",
            false,
            item.count > 1 && selected.is_some(),
            Command::Delete,
        );
        text(395, 13, DIM, "Clique pour placer une LED.");
        text(420, 13, DIM, "Glisse une LED pour la déplacer.");
        text(445, 13, DIM, "Ctrl + clic : sélection de l’objet");
        if let Some(k) = selected {
            let [u, v] = custom.points[k];
            text(
                484,
                14,
                MINT,
                &format!("X  {:.1} %     Y  {:.1} %", u as f32 / 10., v as f32 / 10.),
            );
        }
        action
    }
}

impl App {
    pub(super) fn custom_panel(&self, c: &Canvas, p: &Profile, _view: View, panel: Box2) {
        self.stage.custom.panel(
            Some(c),
            None,
            &p.scene,
            self.stage.edit.primary(&p.scene),
            panel,
        );
    }

    pub(super) fn custom_overlay(&self, c: &Canvas, p: &Profile, view: View) {
        let Some(i) = self.stage.edit.primary(&p.scene) else {
            return;
        };
        let item = &p.scene.items[i];
        if !visible(item) || item.locked {
            return;
        }
        let Some(k) = self.stage.custom.current(&p.scene, i) else {
            return;
        };
        let (x, y) = led(item, view.bounds(item.rect), k);
        for (dx, dy, w, h) in [
            (-12, -1, 5, 3),
            (8, -1, 5, 3),
            (-1, -12, 3, 5),
            (-1, 8, 3, 5),
        ] {
            c.rect(x + dx, y + dy, w, h, 2, MINT);
        }
        let left = if x + 62 < view.clip.0 + view.clip.2 {
            x + 12
        } else {
            x - 59
        };
        let top = if y - 27 > view.clip.1 { y - 27 } else { y + 8 };
        c.rect(left, top, 46, 20, 8, MINT);
        c.text(left, top, 46, 20, 13, BG, &(k + 1).to_string(), true);
    }

    fn add_virtual(&mut self, mut item: Item) {
        let mut state = self.shared.lock().unwrap();
        let scene = &mut state.p.scene;
        let i = scene.items.len();
        if i >= scene::MAX_DEVICES {
            self.stage.custom.message = "Limite d’appareils atteinte";
            return;
        }
        let name = item.name.clone();
        let mut number = 1;
        while scene.items.iter().any(|other| other.name == item.name) {
            number += 1;
            let suffix = format!(" #{number}");
            item.name = name.chars().take(48 - suffix.len()).collect::<String>() + &suffix;
        }
        let offset = (scene.items.iter().filter(|v| visible(v)).count() % 6) as i32;
        item.rect.x += offset * 21;
        item.rect.y += offset * 35;
        item.rect.constrain();
        Arc::make_mut(scene).items.push(item);
        self.stage.edit = Edit::default();
        self.stage.edit.select(scene, i, false);
        self.stage.custom.select(scene, i, 0);
        self.stage.camera = None;
    }

    fn custom_command(
        &mut self,
        cmd: Command,
        scene: &Arc<Scene>,
        primary: Option<usize>,
    ) -> Result<(), &'static str> {
        // Never hold the shared render mutex across a native file picker.
        match cmd {
            Command::New => self.add_virtual(fresh()),
            Command::Import => {
                if let Some(path) =
                    crate::platform::choose_model(false).map_err(|_| "Import impossible")?
                {
                    self.add_virtual(asset::load(&path)?);
                }
            }
            Command::Next(step) => {
                let len = scene.items.len() as i32;
                let start = primary.unwrap_or_default() as i32;
                for j in 1..=len {
                    let i = (start + step * j).rem_euclid(len) as usize;
                    if visible(&scene.items[i]) {
                        self.stage.edit.selected.clear();
                        self.stage.edit.select(scene, i, false);
                        self.stage.custom.selected = None;
                        break;
                    }
                }
            }
            _ => {
                let Some(i) = primary else { return Ok(()) };
                let item = &scene.items[i];
                match cmd {
                    Command::Export => {
                        if let Some(path) =
                            crate::platform::choose_model(true).map_err(|_| "Export impossible")?
                        {
                            asset::save(&path, item)?;
                            self.stage.custom.message = "Modèle exporté";
                        }
                    }
                    Command::Led(step) => {
                        let k = self
                            .stage
                            .custom
                            .current(scene, i)
                            .map_or(if step > 0 { -1 } else { 0 }, |k| k as i32);
                        self.stage.custom.select(
                            scene,
                            i,
                            (k + step).rem_euclid(item.count as i32) as usize,
                        );
                    }
                    Command::Delete => {
                        self.stage
                            .custom
                            .remove(&mut self.shared.lock().unwrap().p.scene, i);
                    }
                    Command::Artwork | Command::Clear => {
                        let asset = if matches!(cmd, Command::Artwork) {
                            let Some(path) = crate::platform::choose_silhouette()
                                .map_err(|_| "Import impossible")?
                            else {
                                return Ok(());
                            };
                            Some(asset::silhouette(&path)?)
                        } else {
                            None
                        };
                        let mut state = self.shared.lock().unwrap();
                        let current = &mut state.p.scene;
                        if current.items.get(i) != Some(item) {
                            return Ok(());
                        }
                        let item = &mut Arc::make_mut(current).items[i];
                        if let Some((png, [w, h])) = asset {
                            let [a, b] = item.dimensions();
                            let factor = a.max(b) as f32 / w.max(h) as f32;
                            set_size(
                                item,
                                [w, h].map(|n| (n as f32 * factor).round().max(1.) as u32),
                            );
                            item.custom.as_mut().unwrap().png = png;
                            self.stage.camera = None;
                        } else {
                            item.custom.as_mut().unwrap().png = Default::default();
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }

    pub(super) fn custom_click(
        &mut self,
        x: i32,
        y: i32,
        ctrl: bool,
        view: View,
        panel: Box2,
    ) -> bool {
        self.stage.custom.message = "";
        let shared = self.shared.clone();
        let mut state = shared.lock().unwrap();
        let scene = &mut state.p.scene;
        let primary = self.stage.edit.primary(scene);
        let editor = &mut self.stage.custom;
        if inside(panel, x, y) {
            if let Some(cmd) = editor.panel(None, Some((x, y)), scene, primary, panel) {
                let snapshot = scene.clone();
                drop(state);
                if let Err(message) = self.custom_command(cmd, &snapshot, primary) {
                    self.stage.custom.message = message;
                }
            }
            return true;
        }
        editor.selected = None;
        let Some(i) = primary else { return false };
        let item = &scene.items[i];
        if ctrl || !inside(view.clip, x, y) || !visible(item) || item.locked {
            return false;
        }
        let bounds = view.bounds(item.rect);
        let nearest = (0..item.count)
            .map(|k| {
                let (a, b) = led(item, bounds, k);
                (k, a - x, b - y)
            })
            .filter(|&(_, a, b)| a.abs() <= 8 && b.abs() <= 8)
            .min_by_key(|&(_, a, b)| a * a + b * b);
        if let Some((k, dx, dy)) = nearest {
            editor.select(scene, i, k);
            editor.grab = (dx, dy);
        } else {
            if (bounds.0 + bounds.2 - x).abs() <= 10 && (bounds.1 + bounds.3 - y).abs() <= 10 {
                return false;
            }
            let Some(pt) = pointer(item, bounds, x, y, false) else {
                return false;
            };
            if item.count >= scene::MAX_PIXELS {
                editor.message = "Limite de LED atteinte";
                return true;
            }
            let k = item.count;
            let item = &mut Arc::make_mut(scene).items[i];
            item.custom.as_mut().unwrap().points.push(pt);
            item.count += 1;
            editor.select(scene, i, k);
            editor.grab = (0, 0);
        }
        self.anchor = (x, y);
        self.drag = 11;
        true
    }

    pub(super) fn custom_move(&mut self, x: i32, y: i32, view: View) {
        // The frontend delivers an initial move at the mouse-down position.
        if self.anchor == (x, y) {
            return;
        }
        self.anchor = (x, y);
        let mut state = self.shared.lock().unwrap();
        let scene = &mut state.p.scene;
        let Some(i) = self.stage.edit.primary(scene) else {
            return;
        };
        let editor = &mut self.stage.custom;
        let Some(k) = editor.current(scene, i) else {
            return;
        };
        let item = &scene.items[i];
        if !visible(item) || item.locked {
            return;
        }
        let (dx, dy) = editor.grab;
        if let Some(pt) = pointer(item, view.bounds(item.rect), x + dx, y + dy, true) {
            Arc::make_mut(scene).items[i]
                .custom
                .as_mut()
                .unwrap()
                .points[k] = pt;
            editor.select(scene, i, k);
        }
    }

    pub(super) fn custom_key(&mut self, ch: char) -> bool {
        use slint::platform::Key;
        if ch != char::from(Key::Delete) && ch != char::from(Key::Backspace) {
            return false;
        }
        let mut state = self.shared.lock().unwrap();
        let scene = &mut state.p.scene;
        let Some(i) = self.stage.edit.primary(scene) else {
            return false;
        };
        self.stage.custom.remove(scene, i)
    }
}
