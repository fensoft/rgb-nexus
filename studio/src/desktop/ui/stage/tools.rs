use super::*;
const TABS: [(Tool, &str); 6] = [
    (Tool::Properties, "Propriétés"),
    (Tool::Devices, "Appareils"),
    (Tool::Strips, "Rubans"),
    (Tool::Zones, "Zones"),
    (Tool::Desk, "Bureau 2D"),
    (Tool::Layouts, "Dispositions"),
];
impl App {
    fn tool_panel(&self) -> Box2 {
        (self.layout.w - 279, 126, 257, self.layout.h - 150)
    }
    fn tab_bounds(&self, i: usize) -> Box2 {
        let width = (self.layout.w - 505).min(850);
        let x = width * i as i32 / 6;
        (212 + x, 122, width * (i + 1) as i32 / 6 - x - 3, 36)
    }
    pub(super) fn dismiss_tools(&mut self) {
        self.stage.layouts.dismiss();
        self.stage.strips = Default::default();
        self.stage.zones = Default::default();
        self.stage.devices = Default::default();
        self.stage.room = Default::default();
    }
    pub(super) fn draw_tools(&self, c: &Canvas, p: &Profile, view: View) {
        let panel = self.tool_panel();
        if !self.stage.full {
            for (i, (tool, label)) in TABS.iter().enumerate() {
                let (x, y, w, h) = self.tab_bounds(i);
                let active = *tool == self.stage.tool;
                if active {
                    c.rect(x, y, w, h, 13, 0x203b37);
                }
                c.text(x, y, w, h, 13, if active { MINT } else { DIM }, label, true);
            }
            match self.stage.tool {
                Tool::Devices => self.devices_panel(c, p, panel),
                Tool::Desk => self.room_panel(c, p, panel),
                Tool::Strips => self.strips_panel(c, p, view, panel),
                Tool::Zones => self.zones_panel(c, p, view, panel),
                Tool::Layouts => self.layouts_panel(c, p, view, panel),
                _ => {}
            }
        }
        c.clipped(view.clip, || match self.stage.tool {
            Tool::Strips => self.strips_overlay(c, p, view),
            Tool::Zones => self.zones_overlay(c, p, view),
            _ => {}
        });
    }
    // Tools edit the live model; take one undo snapshot per gesture. File pickers
    // and text handlers must run outside the render thread's shared mutex.
    pub(super) fn tool_click(
        &mut self,
        x: i32,
        y: i32,
        ctrl: bool,
        view: View,
        p: &Profile,
    ) -> bool {
        if !self.stage.full {
            for (i, (tool, _)) in TABS.iter().enumerate() {
                if inside(self.tab_bounds(i), x, y) {
                    self.stage.dismiss();
                    if self.stage.tool != *tool {
                        self.dismiss_tools();
                    }
                    self.stage.tool = *tool;
                    if *tool == Tool::Strips
                        && !self
                            .stage
                            .edit
                            .primary(&p.scene)
                            .is_some_and(|k| p.scene.items[k].shape == scene::Shape::Line)
                    {
                        if let Some(k) = p
                            .scene
                            .items
                            .iter()
                            .position(|v| v.shape == scene::Shape::Line && !v.hidden)
                        {
                            self.stage.edit.selected.clear();
                            self.stage.edit.select(&p.scene, k, false);
                        }
                    }
                    if matches!(tool, Tool::Desk | Tool::Strips) {
                        self.fit_stage();
                    }
                    return true;
                }
            }
        }
        let panel = if self.stage.full {
            (-2000, -2000, 257, 570)
        } else {
            self.tool_panel()
        };
        let in_panel = inside(panel, x, y);
        if !in_panel && !inside(view.clip, x, y) {
            return false;
        }
        let tool = self.stage.tool;
        if tool == Tool::Properties {
            return false;
        }
        if tool == Tool::Layouts {
            return self.layouts_click(x, y, ctrl, view, panel);
        }
        self.stage.edit.begin(&p.scene);
        let handled = match tool {
            Tool::Devices => in_panel && self.devices_click(x, y, panel),
            Tool::Desk => self.room_click(x, y, view, panel),
            Tool::Strips => self.strips_click(x, y, ctrl, view, panel),
            Tool::Zones => self.zones_click(x, y, ctrl, view, panel),
            _ => false,
        };
        let current = self.shared.lock().unwrap().p.scene.clone();
        if self.drag >= 7 {
            self.stage.camera = Some(view.camera);
            self.stage.changed = current != p.scene;
        } else {
            self.stage.edit.end(&current);
            if in_panel && matches!(tool, Tool::Desk | Tool::Strips) && p.scene != current {
                self.fit_stage();
            }
        }
        handled
    }
    pub(super) fn tool_key(&mut self, ch: char) -> bool {
        if self.stage.tool == Tool::Properties {
            return false;
        }
        let before = self.shared.lock().unwrap().p.clone();
        let library = self.stage.tool == Tool::Layouts;
        if !library {
            self.stage.edit.begin(&before.scene);
        }
        let handled = match self.stage.tool {
            Tool::Devices => self.devices_key(ch),
            Tool::Desk => self.room_key(ch),
            Tool::Strips => self.strips_key(ch),
            Tool::Zones => self.zones_key(ch),
            Tool::Layouts => self.layouts_key(ch),
            _ => false,
        };
        let after = self.shared.lock().unwrap().p.clone();
        if !library {
            self.stage.edit.end(&after.scene);
        }
        if after != before {
            self.save();
        }
        handled
    }
}
