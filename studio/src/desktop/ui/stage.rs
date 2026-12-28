//! Layout editor: separate viewport, device editing and UI-only transient state.
use super::*;
use scene::Placement;
mod arrange;
mod check;
mod custom;
mod devices;
mod edit;
mod hints;
mod layouts;
mod panel;
mod room;
mod strips;
mod tools;
mod view;
mod zones;
use edit::{Action, Edit};
use panel::{Field, Op};
use view::{Camera, View};

type Box2 = (i32, i32, i32, i32);
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Tool {
    #[default]
    Properties,
    Devices,
    Strips,
    Zones,
    Desk,
    Layouts,
    Arrange,
    Custom,
    Check,
}
fn inside((a, b, w, h): Box2, x: i32, y: i32) -> bool {
    (a..a + w).contains(&x) && (b..b + h).contains(&y)
}

#[derive(Default)]
pub(super) struct Stage {
    arrange: arrange::Arrange,
    custom: custom::CustomEditor,
    check: check::Check,
    hints: hints::Hints,
    pub tool: Tool,
    room: room::Room,
    devices: devices::Devices,
    strips: strips::Strips,
    zones: zones::ZonesEditor,
    layouts: layouts::Layouts,
    pub open: bool,
    pub full: bool,
    edit: Edit,
    camera: Option<Camera>,
    pan: Option<Camera>,
    menu: Option<(i32, i32)>,
    input: Option<(Field, String)>,
    slider: Option<(Field, Box2)>,
    changed: bool,
}

fn device_name(
    i: usize,
    s: &scene::Scene,
    live: &[scene::Surface],
    boards: &[bindings::Board],
) -> String {
    let item = &s.items[i];
    if !item.name.is_empty() {
        return item.name.clone();
    }
    let actual = workspace::connected(item, live)
        .and_then(|d| d.keyboard)
        .and_then(|id| boards.iter().find(|b| b.t.device == id))
        .and_then(|b| b.t.model.as_deref())
        .map(models::title);
    let name = actual
        .as_deref()
        .and_then(|t| t.rsplit(" · ").next())
        .unwrap_or_else(|| match item.family.as_str() {
            "aura" => "ASUS Aura",
            "kone" => "ROCCAT Kone",
            id => keyboards::FAMILIES
                .iter()
                .find(|f| f.id == id)
                .map_or(id, |f| f.title),
        });
    if s.items.iter().filter(|v| v.family == item.family).count() > 1 {
        format!("{name} #{}", i + 1)
    } else {
        name.into()
    }
}
impl Stage {
    pub(super) fn focus_device(&mut self, scene: &scene::Scene, index: usize) {
        self.dismiss();
        self.open = true;
        self.tool = Tool::Properties;
        self.edit.selected.clear();
        self.edit.select(scene, index, false);
        self.camera = None;
    }

    pub(super) fn clear_artwork(&mut self) {
        custom::clear_images();
        self.room.clear_image();
        self.layouts.clear_thumbnails();
    }

    fn clip(&self, l: Layout) -> Box2 {
        if self.full {
            (16, 64, l.w - 32, l.h - 136)
        } else {
            let top = if l.w - 505 < 935 { 209 } else { 169 };
            (212, top, l.w - 505, l.h - top - 94)
        }
    }
    fn commit_number(&mut self, scene: &mut Arc<scene::Scene>) {
        if let Some((field, text)) = self.input.take() {
            if let Some(action) = field.parse(&text) {
                self.edit.command(scene, action);
            }
        }
    }
    fn dismiss(&mut self) {
        self.menu = None;
        self.input = None;
        self.slider = None;
    }
}

impl App {
    pub(super) fn draw_lighting_scene(&self, c: &Canvas, p: &Profile, f: &[[u8; 3]]) {
        let view = self.lighting_view(&p.scene);
        self.scene_picture(c, p, f, view, false);
        if !p.scene.enabled {
            let (x, y, _, _) = view.clip;
            c.rect(x + 6, y + 6, 115, 22, 10, 0x151b24);
            c.text(x + 6, y + 6, 115, 22, 12, DIM, "Aperçu scène", true);
        }
    }
    pub(super) fn scene_tap(&self, scene: &scene::Scene, x: i32, y: i32) -> Option<[u16; 2]> {
        let view = self.lighting_view(scene);
        inside(view.clip, x, y).then(|| view.tap(x, y))
    }
    pub(super) fn editing_stage(&self) -> bool {
        self.tab == 1 && self.stage.open && !self.cal.editing && self.picker.is_none()
    }
    pub(super) fn draw_stage(&self, c: &Canvas, p: &Profile, f: &[[u8; 3]]) {
        let view = self.stage_view(&p.scene);
        self.scene_picture(c, p, f, view, true);
        self.draw_tools(c, p, view);
        self.stage_controls(Some(c), None, p, view);
        self.draw_hint(c);
    }
    #[cfg(test)]
    pub(crate) fn stage_center(&self, r: Placement) -> (i32, i32) {
        let (x, y, w, h) = self
            .stage_view(&self.shared.lock().unwrap().p.scene)
            .bounds(r);
        (x + w / 2, y + h / 2)
    }
    pub(super) fn fit_stage(&mut self) {
        self.stage.camera = None;
    }
    pub(super) fn zoom_stage(&mut self, x: i32, y: i32, factor: f64) {
        if self.drag >= 0 || self.stage.menu.is_some() {
            return;
        }
        let view = self.stage_view(&self.shared.lock().unwrap().p.scene);
        if inside(view.clip, x, y) {
            self.stage.camera = Some(view.zoom(x, y, factor));
        }
    }
    pub(super) fn pan_start(&mut self, x: i32, y: i32) {
        if self.drag >= 0 {
            return;
        }
        let view = self.stage_view(&self.shared.lock().unwrap().p.scene);
        if inside(view.clip, x, y) {
            self.stage.menu = None;
            self.stage.pan = Some(view.camera);
            self.drag = 5;
            self.anchor = (x, y);
        }
    }
    pub(super) fn context_stage(&mut self, x: i32, y: i32) {
        if self.drag >= 0 {
            return;
        }
        let shared = self.shared.clone();
        let s = shared.lock().unwrap();
        let scene = &s.p.scene;
        let view = self.stage_view(scene);
        self.stage.dismiss();
        if let Some((i, _)) = view.pick(scene, self.stage.edit.primary(scene), x, y) {
            self.stage.edit.select(scene, i, false);
            self.stage.menu = Some((x.min(self.layout.w - 214), y.min(self.layout.h - 400)));
        }
    }
    pub(super) fn finish_stage_drag(&mut self) {
        if self.drag == 8 {
            self.zones_release();
        }
        let s = self.shared.lock().unwrap();
        if matches!(self.drag, 3 | 4 | 6..=9 | 11 | 12) {
            self.stage.edit.end(&s.p.scene);
        }
        self.drag = -1;
        self.stage.slider = None;
        self.stage.pan = None;
    }
    pub(super) fn stage_release(&mut self) {
        self.finish_stage_drag();
        let save = std::mem::take(&mut self.stage.changed);
        if save {
            self.save();
        }
    }
    pub(super) fn leave_stage(&mut self) {
        self.dismiss_tools();
        self.stage.dismiss();
        self.stage.full = false;
        self.drag = -1;
        let mut g = self.shared.lock().unwrap();
        self.stage.edit.end(&g.p.scene);
        g.identify = None;
        g.preview_scene = false;
    }
    pub(super) fn stage_click(&mut self, x: i32, y: i32, ctrl: bool) {
        self.stage.hints = Default::default();
        let shared = self.shared.clone();
        let p = shared.lock().unwrap().p.clone();
        let view = self.stage_view(&p.scene);
        let hit = self.stage_controls(None, Some((x, y)), &p, view);
        let menu = self.stage.menu.take();
        if menu.is_none() && self.tool_click(x, y, ctrl, view, &p) {
            return;
        }
        if menu.is_some() && hit.is_none() {
            return;
        }
        let mut s = shared.lock().unwrap();
        self.stage.commit_number(&mut s.p.scene);
        let committed = p.scene != s.p.scene;
        if committed
            || matches!(
                hit,
                Some(Op::Slider(..) | Op::Do(Action::Scale(_) | Action::Rotate(_)))
            )
        {
            self.stage.camera = Some(view.camera);
        }
        if let Some(op) = hit {
            match op {
                Op::Do(action) => self.stage.edit.command(&mut s.p.scene, action),
                Op::Field(field) => self.stage.input = Some((field, String::new())),
                Op::Slider(field, rect) => {
                    self.stage.edit.begin(&s.p.scene);
                    self.stage.slider = Some((field, rect));
                    self.stage.changed = committed;
                    self.drag = 6;
                    drop(s);
                    self.move_stage(x, y);
                }
                Op::Next(step) => {
                    let scene = &s.p.scene;
                    if let Some(i) = self.stage.edit.primary(scene) {
                        let index = (i as i32 + step).rem_euclid(scene.items.len() as i32) as usize;
                        self.stage.edit.selected.clear();
                        self.stage.edit.select(scene, index, false);
                    }
                }
                Op::Identify => {
                    if s.native_channel && !s.wled_active && s.game_frame.is_none() && !s.suspended
                    {
                        s.identify = self
                            .stage
                            .edit
                            .primary(&s.p.scene)
                            .and_then(|i| workspace::connected(&s.p.scene.items[i], &s.surfaces))
                            .map(|d| (d.device, Instant::now()));
                    }
                }
                Op::Fit => self.fit_stage(),
                Op::Zoom(k) => {
                    let (l, t, w, h) = view.clip;
                    self.stage.camera = Some(view.zoom(l + w / 2, t + h / 2, k));
                }
                Op::Full => self.stage.full = !self.stage.full,
                Op::Properties(paste) => {
                    self.stage.edit.begin(&s.p.scene);
                    self.stage
                        .arrange
                        .properties(&self.stage.edit, &mut s.p.scene, paste);
                    self.stage.edit.end(&s.p.scene);
                }
                Op::Inspect => {
                    s.identify = None;
                    drop(s);
                    self.dismiss_tools();
                    self.stage.tool = Tool::Check;
                    self.stage.full = false;
                }
                Op::Inert => {}
            }
            return;
        }
        if !inside(view.clip, x, y) {
            return;
        }
        let scene = &s.p.scene;
        if let Some((i, handle)) = view.pick(scene, self.stage.edit.primary(scene), x, y) {
            if ctrl && self.stage.edit.selected.is_empty() && i != 0 {
                self.stage.edit.select(scene, 0, false);
            }
            self.stage.edit.select(scene, i, ctrl);
            if ctrl || scene.items[i].locked {
                return;
            }
            self.stage.camera = Some(view.camera);
            self.stage.edit.begin(scene);
            self.stage.changed = committed;
            self.drag = if handle { 4 } else { 3 };
            self.anchor = (x, y);
        } else {
            self.stage.edit.selected.clear();
        }
    }
    pub(super) fn move_stage(&mut self, x: i32, y: i32) {
        let shared = self.shared.clone();
        if matches!(self.drag, 7..=9 | 11 | 12) {
            let before = shared.lock().unwrap().p.scene.clone();
            let view = self.stage_view(&before);
            match self.drag {
                7 => self.strips_move(x, y, view),
                8 => self.zones_move(x, y, view),
                9 if self.stage.tool == Tool::Devices => self.brightness_move(x),
                9 => self.room_move(x, y, view),
                11 => self.custom_move(x, y, view),
                12 => self.arrange_move(x, y, view),
                _ => {}
            }
            self.stage.changed |= shared.lock().unwrap().p.scene != before;
            return;
        }
        let mut s = shared.lock().unwrap();
        let view = self.stage_view(&s.p.scene);
        let dx = (x - self.anchor.0) as f64 * 1000. / view.w;
        let dy = (y - self.anchor.1) as f64 * 1000. / view.h;
        let before = s.p.scene.clone();
        match self.drag {
            3 | 4 => self.stage.edit.drag(
                &mut s.p.scene,
                dx.round() as i32,
                dy.round() as i32,
                self.drag == 4,
            ),
            5 => {
                if let Some(mut pan) = self.stage.pan {
                    pan.center[0] -= dx;
                    pan.center[1] -= dy;
                    self.stage.camera = Some(pan);
                }
            }
            6 => {
                if let Some((field, (a, _, w, _))) = self.stage.slider {
                    let t = ((x - a) as f64 / (w - 1) as f64).clamp(0., 1.);
                    let action = if field == Field::Angle {
                        Action::Rotate((359. * t).round() as i32)
                    } else {
                        Action::Bend((200. * t).round() as i32 - 100)
                    };
                    self.stage.edit.command(&mut s.p.scene, action);
                }
            }
            _ => {}
        }
        self.stage.changed |= before != s.p.scene;
    }
    pub(super) fn stage_key(&mut self, ch: char, ctrl: bool, shift: bool) -> bool {
        use slint::platform::Key as K;
        let is = |key: K| ch == char::from(key);
        if self.drag < 0 && self.stage.menu.is_none() && self.tool_key(ch, ctrl) {
            return true;
        }
        if is(K::Escape) {
            if self.stage.menu.take().is_some() || self.stage.input.take().is_some() {
                return true;
            }
            if self.stage.full {
                self.stage.full = false;
                return true;
            }
            self.leave_stage();
            self.stage.open = false;
            return true;
        }
        if self.drag >= 0 {
            return true;
        }
        if is(K::F11) {
            self.stage.full = !self.stage.full;
            return true;
        }
        let shared = self.shared.clone();
        if self.stage.input.is_some() && !ctrl {
            if is(K::Return) || is(K::Tab) {
                let mut g = shared.lock().unwrap();
                let before = g.p.scene.clone();
                self.stage.camera = Some(self.stage_view(&before).camera);
                self.stage.commit_number(&mut g.p.scene);
                if before != g.p.scene {
                    drop(g);
                    self.save();
                }
            } else if let Some((_, buf)) = &mut self.stage.input {
                if is(K::Backspace) {
                    buf.pop();
                } else if (ch.is_ascii_digit() || ".,-".contains(ch)) && buf.len() < 8 {
                    buf.push(ch);
                }
            }
            return true;
        }
        let act = if ctrl {
            match ch.to_ascii_lowercase() {
                'z' if !shift => Action::Undo,
                'y' | 'z' => Action::Redo,
                'g' if shift => Action::Ungroup,
                'g' => Action::Group,
                'l' => Action::Lock,
                '0' => {
                    self.fit_stage();
                    return true;
                }
                _ => return false,
            }
        } else if is(K::LeftArrow) {
            Action::Move(-1, 0)
        } else if is(K::RightArrow) {
            Action::Move(1, 0)
        } else if is(K::UpArrow) {
            Action::Move(0, -1)
        } else if is(K::DownArrow) {
            Action::Move(0, 1)
        } else if ch == '0' {
            self.fit_stage();
            return true;
        } else {
            return false;
        };
        self.stage.dismiss();
        let mut g = shared.lock().unwrap();
        let before = g.p.scene.clone();
        self.stage.camera = Some(self.stage_view(&before).camera);
        self.stage.edit.command(&mut g.p.scene, act);
        if before != g.p.scene {
            drop(g);
            self.save();
        }
        true
    }
}
