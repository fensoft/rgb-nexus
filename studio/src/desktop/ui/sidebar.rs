//! Effects, Layers and Typing share the preview and profile, but only one
//! sidebar row is selected. The other pages keep their existing tab IDs.
use super::*;

pub(super) const LAYERS: usize = 7;
pub(super) const TYPING: usize = 8;

const PAGES: [(&str, &str); 9] = [
    ("✧", "Effets"),
    ("⌨", "Disposition"),
    ("◈", "Entrées / Jeux"),
    ("⚙", "Réglages"),
    ("▦", "Marketplace"),
    ("▣", "Sortie"),
    ("◷", "Automatisation"),
    ("▱", "Calques"),
    ("", "Frappe"),
];

fn divider(manual: bool) -> i32 {
    if manual {
        262
    } else {
        370
    }
}
impl Layout {
    pub(super) fn tab_tops(self, manual: bool) -> [i32; PAGES.len()] {
        let inputs = divider(manual) + 20;
        let settings = self.h - 72;
        if manual {
            // Hidden rows have no drawing or hit target.
            return [
                -1,
                144,
                inputs,
                settings,
                settings - 54,
                inputs + 54,
                198,
                90,
                -1,
            ];
        }
        [
            90,
            252,
            inputs,
            settings,
            settings - 54,
            inputs + 54,
            306,
            144,
            198,
        ]
    }
}

impl App {
    fn active_row(&self, p: &Profile) -> usize {
        if self.typing_active(p) {
            TYPING
        } else if self.tab == 0 && (self.layers.open || p.is_manual()) {
            LAYERS
        } else {
            self.tab
        }
    }

    pub(super) fn draw_sidebar(&self, c: &Canvas, p: &Profile) {
        let active = self.active_row(p);
        let manual = p.is_manual();
        let tops = self.layout.tab_tops(manual);
        c.rect(0, 0, 190, self.layout.h, 0, 0x15191f);
        for i in 0..3 {
            c.rect(24 + i * 8, 28 - i * 3, 5, 18 + i * 3, 5, MINT);
        }
        c.label(55, 17, 132, 21, WHITE, "RGB Nexus");
        c.rect(24, divider(manual), 142, 1, 0, 0x303740);
        for (i, (icon, name)) in PAGES.into_iter().enumerate() {
            let y = tops[i];
            if y < 0 {
                continue;
            }
            let on = i == active;
            if on {
                c.rect(10, y, 170, 44, 14, 0x203b37);
                c.rect(10, y + 8, 4, 28, 5, MINT);
            }
            let ink = if on { MINT } else { DIM };
            if i == TYPING {
                self.draw_typing_shortcut(c, p, y, ink);
                continue;
            }
            c.label(25, y + 5, 28, 19, ink, icon);
            if i == LAYERS {
                c.text(56, y + 2, 118, 22, 17, ink, name, false);
                let info = if manual {
                    format!("{}  ·  {}", tr("Manuel"), p.mix.layers.len())
                } else {
                    tr("Auto").into()
                };
                c.text(56, y + 22, 118, 18, 12, DIM, &info, false);
            } else {
                c.label(56, y + 5, 120, 17, ink, name);
            }
        }
        if self.screen_enabled {
            let top = tops[4] - 44;
            c.rect(24, top + 14, 6, 6, 6, MINT);
            c.text(37, top, 145, 34, 13, DIM, "Capture d’écran", false);
        }
        let title = if manual && self.tab == 0 && !self.layers.open {
            "Effet de fond"
        } else {
            PAGES[active].1
        };
        c.text(
            220,
            9,
            if self.tab == 0 { 188 } else { 400 },
            52,
            29,
            WHITE,
            title,
            false,
        );
    }

    pub(super) fn sidebar_click(&mut self, x: i32, y: i32) {
        if !(10..180).contains(&x) {
            return;
        }
        let manual = self.shared.lock().unwrap().p.is_manual();
        let Some(row) = self
            .layout
            .tab_tops(manual)
            .into_iter()
            .position(|top| top >= 0 && (top..top + 44).contains(&y))
        else {
            return;
        };
        if self.editing_stage() {
            self.leave_stage();
        }
        self.end_calibration();
        self.picker = None;
        self.palette.active = false;
        self.layer_settings = false;
        self.hover = -1;
        self.routines = Default::default();
        if row != LAYERS || self.tab != 0 {
            self.layers.selection.clear();
        }
        self.tab = match row {
            LAYERS | TYPING => 0,
            _ => row,
        };
        match row {
            0 => {
                self.layers.close();
                self.sync_page();
            }
            LAYERS => {
                self.shared.lock().unwrap().p.solo = false;
                self.layers.show_stack();
            }
            TYPING => self.open_typing(),
            6 => self.automation.refresh_login(),
            _ => {}
        }
    }

    pub(super) fn set_composition_manual(&mut self, manual: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.p.is_manual() == manual {
                return;
            }
            s.p.set_manual(manual);
            s.p.solo = false;
            self.fallback_missing_base(&mut s.p);
            s.pulses = Default::default();
        }
        self.reset_lighting_editor();
        self.layers.show_stack();
    }

    pub(super) fn reset_lighting_editor(&mut self) {
        self.layers = Default::default();
        self.layers.open = self.shared.lock().unwrap().p.is_manual();
        self.layer_settings = false;
        self.import_layer = false;
        self.palette = Default::default();
        self.fields.clear();
        self.schema.clear();
        self.field_page = 0;
        self.hover = -1;
        self.drag = -1;
        self.sync_page();
    }
}
