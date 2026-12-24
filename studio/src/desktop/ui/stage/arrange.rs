//! Precision layout tools. All model changes share the ordinary editor history.
use super::*;
mod guides;
use guides::*;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Arrange {
    clipboard: Option<Properties>,
    gesture: Option<Gesture>,
    hide_rulers: bool,
    hide_distances: bool,
}

// Keep an explicit allow-list. Even the temporary clipboard needn't carry
// hardware IDs, LED addresses, artwork, wiring, paths or group membership.
#[derive(Clone, Copy)]
struct Properties {
    rotation: i32,
    mirror: bool,
    brightness: u8,
    shape: Option<scene::Shape>,
    curve: Option<(i32, bool)>,
}

impl Arrange {
    pub(super) fn copied(&self) -> bool {
        self.clipboard.is_some()
    }

    pub(super) fn properties(&mut self, edit: &Edit, s: &mut Arc<scene::Scene>, paste: bool) {
        let Some(i) = edit.primary(s) else { return };
        if !paste {
            let item = &s.items[i];
            let plain = item.custom.is_none() && !item.strip.custom();
            self.clipboard = Some(Properties {
                rotation: item.rect.rotation,
                mirror: item.rect.mirror,
                brightness: item.brightness,
                shape: (plain && item.custom_shape && item.shape != scene::Shape::Keys)
                    .then_some(item.shape),
                curve: (plain && item.shape == scene::Shape::Line)
                    .then_some((item.bend, item.corner)),
            });
            return;
        }
        let Some(props) = self.clipboard else { return };
        let items = &mut Arc::make_mut(s).items;
        for &index in &edit.selected {
            let Some(target) = items.get_mut(index).filter(|t| !t.locked) else {
                continue;
            };
            if target.rect.rotation != props.rotation {
                edit::fit(target, edit::Size::Rotate(props.rotation));
            }
            target.rect.mirror = props.mirror;
            target.brightness = props.brightness;
            if target.custom.is_none() && !target.strip.custom() {
                if let Some(shape) = props.shape {
                    target.shape = shape;
                    target.custom_shape = true;
                }
                if target.shape == scene::Shape::Line {
                    if let Some((bend, corner)) = props.curve {
                        target.bend = bend;
                        target.corner = corner;
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Align(usize),
    Distribute,
}

/// One device or an entire rigid group, projected onto the requested axis.
struct Unit {
    group: u32,
    members: Vec<usize>,
    locked: bool,
    lo: i32,
    hi: i32,
}

fn units(s: &scene::Scene, selected: &[usize], axis: usize) -> Vec<Unit> {
    let mut units: Vec<Unit> = Vec::new();
    for &i in selected {
        let Some(item) = s.items.get(i) else { continue };
        let r = item.rect;
        let (lo, hi) = if axis == 0 {
            (r.x, r.x + r.w)
        } else {
            (r.y, r.y + r.h)
        };
        if let Some(u) = units
            .iter_mut()
            .find(|u| item.group != 0 && u.group == item.group)
        {
            u.members.push(i);
            u.locked |= item.locked;
            u.lo = u.lo.min(lo);
            u.hi = u.hi.max(hi);
        } else {
            units.push(Unit {
                group: item.group,
                members: vec![i],
                locked: item.locked,
                lo,
                hi,
            });
        }
    }
    units
}

fn arrange(s: &mut Arc<scene::Scene>, selected: &[usize], axis: usize, mode: Mode) {
    let mut units = units(s, selected, axis);
    if units.len() < 2 {
        return;
    }
    let mut place = |u: &Unit, start: i32| {
        if u.locked {
            return;
        }
        let delta = start.clamp(0, 1000 - (u.hi - u.lo)) - u.lo;
        for &i in &u.members {
            let r = &mut Arc::make_mut(s).items[i].rect;
            if axis == 0 {
                r.x += delta
            } else {
                r.y += delta
            }
        }
    };
    match mode {
        Mode::Align(edge) => {
            // A locked reference takes precedence over the selection envelope.
            let (lo, hi) = units
                .iter()
                .rev()
                .find(|u| u.locked)
                .map(|u| (u.lo, u.hi))
                .unwrap_or_else(|| {
                    units
                        .iter()
                        .fold((1000, 0), |(l, r), u| (l.min(u.lo), r.max(u.hi)))
                });
            let mark = |a, b| [a, (a + b) / 2, b][edge];
            for u in &units {
                place(u, mark(lo, hi) - mark(0, u.hi - u.lo));
            }
        }
        Mode::Distribute => {
            // Split at fixed anchors. Round each cumulative gap from the
            // original span, not iteratively, so the last gap stays accurate.
            units.sort_by_key(|u| (u.lo, u.hi, u.members[0]));
            let mut first = 0;
            for last in 1..units.len() {
                if !(units[last].locked || last + 1 == units.len()) {
                    continue;
                }
                let middle = &units[first + 1..last];
                let mut cursor = units[first].hi;
                let free =
                    units[last].lo - cursor - middle.iter().map(|u| u.hi - u.lo).sum::<i32>();
                for (j, u) in middle.iter().enumerate() {
                    let t = (j + 1) as f64 / (last - first) as f64;
                    place(u, cursor + (free as f64 * t).round() as i32);
                    cursor += u.hi - u.lo;
                }
                first = last;
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Gesture {
    Map(Box2),
    Rotate(Turn),
}

#[derive(Clone, Copy)]
struct Turn {
    center: (i32, i32),
    offset: f64,
}

impl Turn {
    // Screen Y increases downwards; scene angles increase counterclockwise.
    fn bearing((a, b): (i32, i32), x: i32, y: i32) -> f64 {
        ((b - y) as f64).atan2((x - a) as f64).to_degrees()
    }
    fn start(center: (i32, i32), (x, y): (i32, i32), rotation: i32) -> Self {
        Self {
            center,
            offset: rotation as f64 - Self::bearing(center, x, y),
        }
    }
    fn angle(self, x: i32, y: i32) -> i32 {
        ((self.offset + Self::bearing(self.center, x, y)).round() as i32).rem_euclid(360)
    }
}

#[derive(Clone, Copy)]
enum Button {
    Arrange(usize, Mode),
    Properties(bool),
    Rulers,
    Distances,
}

fn buttons((x, y, _, _): Box2) -> [(Box2, &'static str, Button); 12] {
    use Button::*;
    let align = |axis: usize, edge: usize| {
        (
            (x + 13 + 78 * edge as i32, y + 62 + 38 * axis as i32, 73, 33),
            [["Gauche", "Centre", "Droite"], ["Haut", "Milieu", "Bas"]][axis][edge],
            Arrange(axis, Mode::Align(edge)),
        )
    };
    let pair = |i, dy| (x + 13 + i * 119, y + dy, 111, 33);
    [
        align(0, 0),
        align(0, 1),
        align(0, 2),
        align(1, 0),
        align(1, 1),
        align(1, 2),
        (pair(0, 174), "Horizontal", Arrange(0, Mode::Distribute)),
        (pair(1, 174), "Vertical", Arrange(1, Mode::Distribute)),
        (pair(0, 254), "Copier · Ctrl+C", Properties(false)),
        (pair(1, 254), "Coller · Ctrl+V", Properties(true)),
        (pair(0, 330), "Règles", Rulers),
        (pair(1, 330), "Distances", Distances),
    ]
}

impl App {
    pub(super) fn arrange_panel(&self, c: &Canvas, p: &Profile, view: View, panel: Box2) {
        let (x, y, w, h) = panel;
        let state = &self.stage.arrange;
        let edit = &self.stage.edit;
        let groups = units(&p.scene, &edit.selected, 0);
        let movable = groups.iter().any(|g| !g.locked);
        let primary = edit.primary(&p.scene);
        let can_paste = state.copied()
            && primary
                .into_iter()
                .chain(edit.selected.iter().copied())
                .any(|i| p.scene.items.get(i).is_some_and(|item| !item.locked));
        c.rect(x, y, w, h, 20, PANEL);
        for (dy, label) in [
            (7, "Alignement"),
            (138, "Espacement égal · 3 ou plus"),
            (218, "Propriétés"),
            (395, "Vue d’ensemble"),
        ] {
            c.label(x + 13, y + dy, w - 26, 15, WHITE, tr(label));
        }
        c.text(
            x + 13,
            y + 36,
            w - 26,
            20,
            12,
            DIM,
            tr("Ctrl + clic : sélection multiple"),
            false,
        );
        c.text(
            x + 13,
            y + 291,
            w - 26,
            22,
            12,
            DIM,
            tr("Rotation, miroir et luminosité"),
            false,
        );
        for ((a, b, bw, bh), label, op) in buttons(panel) {
            let (enabled, on) = match op {
                Button::Arrange(_, Mode::Align(_)) => (movable && groups.len() >= 2, false),
                Button::Arrange(_, Mode::Distribute) => (movable && groups.len() >= 3, false),
                Button::Properties(false) => (primary.is_some(), false),
                Button::Properties(true) => (can_paste, false),
                Button::Rulers => (true, !state.hide_rulers),
                Button::Distances => (true, !state.hide_distances),
            };
            c.rect(a, b, bw, bh, 11, if on { 0x203e37 } else { 0x222933 });
            c.text(
                a,
                b,
                bw,
                bh,
                13,
                if on {
                    MINT
                } else if enabled {
                    WHITE
                } else {
                    DIM
                },
                tr(label),
                true,
            );
        }
        if !state.hide_distances {
            if let Some(gap) = measure(&p.scene, edit) {
                c.text(
                    x + 13,
                    y + 367,
                    w - 26,
                    24,
                    13,
                    DIM,
                    &format!("{} · {} mm", tr("Écart entre les bords"), gap.distance),
                    false,
                );
            }
        }
        c.text(
            x + 138,
            y + 395,
            107,
            32,
            12,
            DIM,
            tr("Glisse pour naviguer"),
            true,
        );
        draw_map(c, map_box(panel), &p.scene, edit, view);
    }

    pub(super) fn arrange_overlay(&self, c: &Canvas, p: &Profile, view: View) {
        let edit = &self.stage.edit;
        if self.stage.tool == Tool::Arrange {
            if !self.stage.arrange.hide_distances {
                if let Some(gap) = measure(&p.scene, edit) {
                    gap.draw(c, view);
                }
            }
            if !self.stage.arrange.hide_rulers {
                rulers(c, view, &p.scene.desk);
            }
        }
        if let Some(i) = edit.primary(&p.scene) {
            let item = &p.scene.items[i];
            if let Some((_, (x, y))) = handle(item, view) {
                c.rect(x - 12, y - 12, 24, 24, 24, MINT);
                c.rect(x - 11, y - 11, 22, 22, 22, 0x101722);
                c.text(x - 10, y - 10, 20, 20, 17, MINT, "↻", true);
                if self.drag == 12 && matches!(self.stage.arrange.gesture, Some(Gesture::Rotate(_)))
                {
                    c.rect(x + 15, y - 11, 47, 22, 9, 0x101722);
                    c.text(
                        x + 15,
                        y - 11,
                        47,
                        22,
                        13,
                        MINT,
                        &format!("{}°", item.rect.rotation),
                        true,
                    );
                }
            }
        }
    }

    pub(super) fn arrange_click(
        &mut self,
        x: i32,
        y: i32,
        ctrl: bool,
        view: View,
        panel: Box2,
    ) -> bool {
        if self.stage.tool == Tool::Arrange && inside(panel, x, y) {
            let map = map_box(panel);
            if inside(map, x, y) {
                self.stage.arrange.gesture = Some(Gesture::Map(map));
                self.drag = 12;
                self.arrange_move(x, y, view);
                return true;
            }
            if let Some((_, _, op)) = buttons(panel)
                .into_iter()
                .find(|(r, _, _)| inside(*r, x, y))
            {
                let state = &mut self.stage.arrange;
                let mut shared = self.shared.lock().unwrap();
                let scene = &mut shared.p.scene;
                match op {
                    Button::Arrange(axis, mode) => {
                        self.stage.camera = Some(view.camera);
                        arrange(scene, &self.stage.edit.selected, axis, mode);
                    }
                    Button::Properties(paste) => {
                        if paste {
                            self.stage.camera = Some(view.camera);
                        }
                        state.properties(&self.stage.edit, scene, paste);
                    }
                    Button::Rulers => state.hide_rulers = !state.hide_rulers,
                    Button::Distances => state.hide_distances = !state.hide_distances,
                }
            }
            return true;
        }
        if ctrl || !inside(view.clip, x, y) {
            return false;
        }
        let shared = self.shared.lock().unwrap();
        let s = &shared.p.scene;
        let Some(i) = self.stage.edit.primary(s) else {
            return false;
        };
        let item = &s.items[i];
        let Some((center, (a, b))) = handle(item, view) else {
            return false;
        };
        if (x - a).abs() > 12 || (y - b).abs() > 12 {
            return false;
        }
        self.stage.camera = Some(view.camera);
        self.stage.arrange.gesture = Some(Gesture::Rotate(Turn::start(
            center,
            (x, y),
            item.rect.rotation,
        )));
        self.drag = 12;
        true
    }

    pub(super) fn arrange_move(&mut self, x: i32, y: i32, view: View) {
        match self.stage.arrange.gesture {
            Some(Gesture::Map(map)) => {
                self.stage.camera = Some(map_camera(map, view.camera.zoom, x, y))
            }
            Some(Gesture::Rotate(turn)) if turn.center != (x, y) => {
                let mut shared = self.shared.lock().unwrap();
                self.stage
                    .edit
                    .command(&mut shared.p.scene, Action::Rotate(turn.angle(x, y)));
            }
            _ => {}
        }
    }

    pub(super) fn arrange_key(&mut self, ch: char, ctrl: bool) -> bool {
        if !ctrl || self.stage.input.is_some() {
            return false;
        }
        let paste = match ch.to_ascii_lowercase() {
            'c' => false,
            'v' => true,
            _ => return false,
        };
        let mut shared = self.shared.lock().unwrap();
        if paste {
            self.stage.camera = Some(self.stage_view(&shared.p.scene).camera);
        }
        self.stage
            .arrange
            .properties(&self.stage.edit, &mut shared.p.scene, paste);
        true
    }
}
