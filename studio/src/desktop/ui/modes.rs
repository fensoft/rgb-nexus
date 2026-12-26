//! Auto composition overview and the Layers mode selector.
use super::*;
use compositor::Source;
use layers::panel;

const MANUAL_BUTTON: i32 = 642;

// Use the very same switch (and location) in the two inspectors.
pub(super) fn draw_canvas_output(c: &Canvas, left: i32, active: bool) {
    let x = left + 14;
    c.rect(left, 76, 258, 47, 16, if active { 0x1b3c35 } else { PANEL });
    c.text(
        x,
        76,
        177,
        47,
        15,
        if active { MINT } else { WHITE },
        if active {
            "Sortie scène"
        } else {
            "Aperçu seul"
        },
        false,
    );
    c.rect(
        x + 190,
        89,
        40,
        21,
        21,
        if active { MINT } else { 0x4a5564 },
    );
    c.rect(
        x + if active { 212 } else { 193 },
        92,
        15,
        15,
        15,
        if active { BG } else { WHITE },
    );
}

// Keep both links above the bottom margin on short, wide displays.
fn cards(l: Layout) -> [(usize, i32, i32); 2] {
    let top = l.bar() + 46;
    let h = ((l.h - top - 34) / 2).min(146);
    [(sidebar::TYPING, top, h), (0, top + h + 14, h)]
}

// Canvas text is single-line. Break translated hints on word boundaries or
// between full-width characters for languages without spaces.
fn hint(c: &Canvas, x: i32, mut y: i32, key: &str, color: u32) {
    let mut rest = tr(key);
    while !rest.is_empty() {
        let mut units = 0;
        let mut end = rest.len();
        let mut boundary = None;
        for (i, ch) in rest.char_indices() {
            let wide = ch >= '\u{3000}';
            if wide || ch.is_whitespace() {
                boundary = Some(i);
            }
            units += if wide { 2 } else { 1 };
            if units > 28 {
                end = boundary.filter(|&b| b > 0).unwrap_or(i);
                break;
            }
        }
        c.text(x, y, 226, 20, 14, color, &rest[..end], false);
        rest = rest[end..].trim_start();
        y += 20;
    }
}

impl App {
    pub(super) fn draw_mode_switch(&self, c: &Canvas, p: &Profile) {
        c.rect(412, 16, 243, 42, 18, 0x080c11);
        for (x, manual, label) in [(416, false, "Auto"), (534, true, "Manuel")] {
            let active = p.is_manual() == manual;
            if active {
                c.rect(x, 20, 117, 34, 13, 0x203c37);
            }
            c.text(
                x,
                20,
                117,
                34,
                15,
                if active { MINT } else { DIM },
                label,
                true,
            );
        }
    }

    pub(super) fn mode_switch_click(&mut self, x: i32, y: i32) -> bool {
        if !(412..655).contains(&x) || !(16..58).contains(&y) {
            return false;
        }
        self.set_composition_manual(x >= 534);
        true
    }

    pub(super) fn auto_layers_click(&mut self, x: i32, y: i32) {
        let l = self.layout;
        let left = l.panel();
        if (left..left + 258).contains(&x) && (76..123).contains(&y) {
            let mut s = self.shared.lock().unwrap();
            let scene = Arc::make_mut(&mut s.p.scene);
            scene.enabled = !scene.enabled;
        } else if (left + 16..left + 242).contains(&x)
            && (MANUAL_BUTTON..MANUAL_BUTTON + 36).contains(&y)
        {
            self.set_composition_manual(true);
        } else if (212..212 + l.width()).contains(&x) {
            for (row, top, h) in cards(l) {
                if (top..top + h).contains(&y) {
                    self.sidebar_click(73, l.tab_tops(false)[row] + 22);
                    return;
                }
            }
        }
    }

    pub(super) fn draw_auto_layers(&self, c: &Canvas, p: &Profile) {
        let l = self.layout;
        c.label(215, l.bar() + 2, l.width(), 19, WHITE, "Deux calques liés");
        for (row, top, h) in cards(l) {
            self.auto_card(c, p, row == sidebar::TYPING, top, h);
        }
        let left = l.panel();
        let x = left + 16;
        draw_canvas_output(c, left, p.scene.enabled);
        c.rect(left, 135, 258, 226, 18, PANEL);
        c.label(x, 148, 226, 20, MINT, "Auto");
        c.label(x, 181, 226, 15, WHITE, "Deux calques liés");
        let access = if self.keyboard_enabled {
            "Activé"
        } else {
            "Désactivé"
        };
        for (y, icon, name, summary) in [
            (
                224,
                "⌨",
                "Frappe",
                format!("{} · {}", tr("Clavier"), tr(access)),
            ),
            (
                291,
                "✧",
                "Effets",
                format!("{} · {} %", tr("Luminosité"), p.level),
            ),
        ] {
            c.rect(x, y + 6, 40, 40, 13, 0x25332f);
            c.text(x, y + 6, 40, 40, 20, MINT, icon, true);
            c.text(x + 53, y, 173, 26, 16, WHITE, name, false);
            c.text(x + 53, y + 25, 173, 23, 13, DIM, &summary, false);
        }
        c.rect(left, 373, 258, 327, 18, PANEL);
        c.text(x, 389, 30, 32, 21, DIM, "▱", true);
        c.label(x + 40, 389, 186, 20, WHITE, "Manuel");
        hint(
            c,
            x,
            435,
            "En mode manuel, composez librement jusqu’à 16 calques.",
            WHITE,
        );
        c.rect(x, 533, 226, 1, 0, 0x303743);
        hint(
            c,
            x,
            554,
            "Vos réglages sont conservés dans chaque mode.",
            DIM,
        );
        layout_art::action(c, x, MANUAL_BUTTON, 226, "Passer en manuel", true);
    }

    fn auto_card(&self, c: &Canvas, p: &Profile, typing: bool, top: i32, h: i32) {
        let w = self.layout.width();
        let mid = top + h / 2;
        let layer = p.mix.layers.get(usize::from(typing));
        let on = layer.is_some_and(|l| l.visible && l.opacity > 0);
        let ink = if on { MINT } else { DIM };
        let (role, edit) = if typing {
            ("Réaction à la frappe", "Modifier dans Frappe")
        } else {
            ("Effet de fond", "Modifier dans Effets")
        };
        c.rect(212, top, w, h, 18, PANEL);
        c.rect(228, mid - 37, 118, 74, 15, 0x0d1117);
        let thumb = (233, mid - 30, 108, 60);
        let (x, y, tw, th) = thumb;
        let (title, speed) = if typing {
            if let Some(compositor::Layer {
                source: Source::Reactive(kind),
                speed,
                ..
            }) = layer
            {
                let pixels = inputs::reactive::preview(*kind).map(|p| tone(p, 1.));
                c.bitmap(x, y, tw, th, 9, 5, &pixels);
                (
                    layers::reaction_name(*kind).to_owned(),
                    Some(i32::from(*speed)),
                )
            } else {
                c.text(x, y, tw, th, 30, DIM, "⌨", true);
                ("Aucun effet de frappe".to_owned(), None)
            }
        } else {
            match p.mode {
                0 => {
                    panel::sample(c, thumb, p.effect);
                    (panel::effect_name(EFFECTS[p.effect].id), Some(p.speed))
                }
                1 => {
                    c.rect(x, y, tw, th, 9, p.fixed);
                    (format!("{}  #{:06X}", tr("Couleur fixe"), p.fixed), None)
                }
                _ => {
                    let row = self.market.rows.iter().find(|r| r.owns(&p.script));
                    panel::effects::script_sample(c, thumb, row, None);
                    (row.map_or(&p.script, |r| &r.title).clone(), None)
                }
            }
        };
        let right = 212 + w - 204;
        let width = right - 373;
        c.text(362, mid - 42, width, 23, 14, ink, role, false);
        let pad = if let Some(status) = self.base_status(p).filter(|_| !typing) {
            self.cache_badge(c, 362, mid - 13, status);
            28
        } else {
            0
        };
        c.text(
            362 + pad,
            mid - 17,
            width - pad,
            32,
            20,
            if on { WHITE } else { DIM },
            &title,
            false,
        );
        if let Some(layer) = layer {
            let mut details = if typing {
                format!("{} {} %", tr("Intensité"), layer.opacity)
            } else {
                format!("{} {} %", tr("Luminosité"), p.level)
            };
            if let Some(speed) = speed {
                details.push_str("  ·  ");
                if width >= 280 {
                    details.push_str(tr("Vitesse"));
                    details.push(' ');
                }
                details.push_str(&format!("{:.2} ×", speed as f32 / 100.));
            }
            c.text(362, mid + 19, width, 23, 13, DIM, &details, false);
        }
        c.rect(right + 7, mid - 28, 7, 7, 7, ink);
        c.text(
            right + 22,
            mid - 37,
            165,
            25,
            14,
            ink,
            if on { "Activé" } else { "Désactivé" },
            false,
        );
        layout_art::action(c, right, mid + 1, 188, edit, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overview(w: i32, h: i32) -> App {
        let mut app = App::with_state(initial(Profile::default()));
        app.layout = Layout { w, h };
        app.click(73, 166, false);
        app
    }

    #[test]
    fn layers_header_selects_a_mode_without_touching_pause() {
        let mut app = overview(1100, 720);
        app.click(590, 37, false);
        assert!(app.shared.lock().unwrap().p.is_manual());
        app.click(470, 37, false);
        let state = app.shared.lock().unwrap();
        assert!(!state.p.is_manual());
        assert!(!state.paused);
    }

    #[test]
    fn auto_cards_open_the_linked_editors_and_keep_the_typing_layer() {
        for (w, h) in [(1100, 720), (1600, 720), (1600, 900)] {
            let mut app = overview(w, h);
            let y = app.layout.bar();
            app.click(300, y + 85, false);
            assert!(app.typing_active(&app.shared.lock().unwrap().p));
            let mix = app.shared.lock().unwrap().p.mix.clone();
            app.click(73, 166, false);
            app.click(300, y + 220, false);
            assert_eq!(app.tab, 0);
            assert!(!app.layers.open);
            assert_eq!(app.shared.lock().unwrap().p.mix, mix);
            assert!(!app.keyboard_enabled);
        }
    }

    #[test]
    fn auto_output_switch_controls_the_scene_only() {
        let mut app = overview(1100, 720);
        let before = app.shared.lock().unwrap().p.clone();
        app.click(1040, 98, false);
        let state = app.shared.lock().unwrap();
        assert_eq!(state.p.scene.enabled, !before.scene.enabled);
        assert_eq!(state.p.mix, before.mix);
        assert!(!state.p.is_manual());
    }

    #[test]
    fn viewing_auto_does_not_create_a_reaction_before_switching_to_manual() {
        let mut app = overview(1600, 720);
        let before = app.shared.lock().unwrap().p.clone();
        app.draw(&Canvas::default());
        app.click(470, 37, false);
        assert!(app.shared.lock().unwrap().p == before);
        app.click(1460, 660, false);
        assert!(app.shared.lock().unwrap().p.is_manual());
    }
}
