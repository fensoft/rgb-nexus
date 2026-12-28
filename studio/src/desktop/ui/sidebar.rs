//! Effect, Layers and Typing share the preview and profile, but only one
//! sidebar row is selected. The other pages keep their existing tab IDs.
use super::*;

pub(super) const LAYERS: usize = 7;
pub(super) const TYPING: usize = 8;

const PAGES: [(&str, &str); 9] = [
    ("✧", "Effet"),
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
        316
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
            198,
            inputs,
            settings,
            settings - 54,
            inputs + 54,
            252,
            -1,
            144,
        ]
    }
}

impl App {
    // Keep consent outside the picker: neither a double click on a card
    // nor switching profiles can turn on a display reader.
    fn screen_button(&self, p: &Profile) -> Option<i32> {
        let base =
            p.mode == 2 && screen_effects::is_screen(&p.script) && (p.solo || p.base_visible());
        let layer = p.playback_mix().layers.iter().any(|layer| {
            layer.visible && layer.opacity > 0
                && matches!(&layer.source, compositor::Source::Script { id, .. } if screen_effects::is_screen(id))
        });
        (base || layer).then(|| self.layout.tab_tops(p.is_manual())[4] - 64)
    }

    fn active_row(&self, p: &Profile) -> usize {
        if self.typing_active(p) {
            TYPING
        } else if self.tab == 0 && p.is_manual() {
            LAYERS
        } else {
            self.tab
        }
    }

    fn current_effect_name(&self, p: &Profile) -> String {
        match p.mode {
            0 => layers::panel::effect_name(EFFECTS[p.effect].id),
            1 => tr("Couleur fixe").into(),
            _ => self
                .market
                .rows
                .iter()
                .find(|row| row.installed_as(&p.script))
                .map_or_else(
                    || "Lightscript".into(),
                    |row| self.filters.variant(row).display_title().into(),
                ),
        }
    }

    pub(super) fn draw_sidebar(&self, c: &Canvas, p: &Profile) {
        let active = self.active_row(p);
        let manual = p.is_manual();
        let tops = self.layout.tab_tops(manual);
        let effect_name = std::cell::LazyCell::new(|| self.current_effect_name(p));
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
            if i == 0 {
                c.text(56, y + 2, 118, 22, 17, ink, name, false);
                c.text(56, y + 24, 118, 18, 12, DIM, &effect_name, false);
            } else {
                c.label(56, y + 5, 120, 17, ink, name);
            }
        }
        if let Some(top) = self.screen_button(p) {
            let (action, ink) = if self.screen_enabled {
                ("Désactiver", MINT)
            } else {
                ("Activer", WHITE)
            };
            c.rect(10, top, 170, 56, 12, 0x272d37);
            c.text(14, top + 2, 162, 18, 14, ink, "Capture d’écran", true);
            c.text(14, top + 19, 162, 15, 11, DIM, "Cette session", true);
            c.text(14, top + 34, 162, 20, 13, MINT, action, true);
        } else if self.screen_enabled {
            let top = tops[4] - 44;
            c.rect(24, top + 14, 6, 6, 6, MINT);
            c.text(37, top, 145, 34, 13, DIM, "Capture d’écran", false);
        }
        if self.tab == 0 && !self.layers.open && !self.palette.active {
            let title = if manual { "Effet de fond" } else { PAGES[0].1 };
            let status = self.base_status(p);
            let end = self.layout.header_search_x() - 12;
            let width = end - 220 - if status.is_some() { 30 } else { 0 };
            c.text(220, 7, width, 34, 27, WHITE, title, false);
            c.text(220, 41, width, 22, 16, DIM, &effect_name, false);
            if let Some(status) = status {
                self.cache_badge(c, end - 24, 24, status);
            }
        } else {
            c.text(
                220,
                9,
                if self.tab == 0 { 188 } else { 400 },
                52,
                29,
                WHITE,
                PAGES[active].1,
                false,
            );
        }
    }

    pub(super) fn sidebar_click(&mut self, x: i32, y: i32) {
        if !(10..180).contains(&x) {
            return;
        }
        let (manual, button) = {
            let state = self.shared.lock().unwrap();
            (state.p.is_manual(), self.screen_button(&state.p))
        };
        if button.is_some_and(|top| (top..top + 56).contains(&y)) {
            self.screen_enabled = !self.screen_enabled;
            return;
        }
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
        self.lamp_device = None;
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
