//! Lighting mode lives in Settings; each mode retains its own composition.
use super::*;

const MODE_X: i32 = 642;
const MODE_Y: i32 = 244;
const SEGMENT: i32 = 199;

impl App {
    pub(super) fn draw_mode_switch(&self, c: &Canvas, p: &Profile) {
        c.rect(216, 211, 853, 110, 16, PANEL);
        c.label(236, 221, 390, 19, WHITE, "Mode de calque");
        c.text(
            236,
            256,
            394,
            22,
            14,
            DIM,
            "Par défaut : un effet et une réaction de frappe facultative.",
            false,
        );
        c.text(
            236,
            279,
            394,
            22,
            14,
            DIM,
            "Personnalisé : répartissez jusqu’à 16 calques sur vos zones.",
            false,
        );
        c.rect(MODE_X, MODE_Y, 2 * SEGMENT + 8, 44, 15, 0x080c11);
        for (i, label) in ["Calque par défaut", "Calque personnalisé"]
            .into_iter()
            .enumerate()
        {
            let x = MODE_X + 4 + i as i32 * SEGMENT;
            let active = p.is_manual() == (i == 1);
            if active {
                c.rect(x, MODE_Y + 4, SEGMENT, 36, 12, 0x203c37);
            }
            c.text(
                x,
                MODE_Y + 4,
                SEGMENT,
                36,
                15,
                if active { MINT } else { DIM },
                label,
                true,
            );
        }
    }

    pub(super) fn mode_switch_click(&mut self, x: i32, y: i32) -> bool {
        let start = MODE_X + 4;
        if !(start..start + 2 * SEGMENT).contains(&x) || !(MODE_Y + 4..MODE_Y + 40).contains(&y) {
            return false;
        }
        self.set_composition_manual(x >= start + SEGMENT);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn former_canvas_output_control_does_not_change_routing() {
        let mut app = App::with_state(initial(Profile::default()));
        let before = app.shared.lock().unwrap().p.clone();
        app.click(1040, 98, false);
        let state = app.shared.lock().unwrap();
        assert_eq!(state.p.scene.enabled, before.scene.enabled);
        assert_eq!(state.p.mix, before.mix);
        assert!(!state.p.is_manual());
    }

    #[test]
    fn settings_preserves_both_compositions_without_creating_a_typing_layer() {
        let mut app = App::with_state(initial(Profile::default()));
        let before = app.shared.lock().unwrap().p.clone();
        app.click(73, 670, false);
        app.click(970, 266, false);
        app.shared.lock().unwrap().p.level = 21;
        app.click(745, 266, false);
        assert_eq!(app.shared.lock().unwrap().p.mix, before.mix);
        assert_eq!(app.shared.lock().unwrap().p.level, before.level);
        app.click(970, 266, false);
        assert_eq!(app.shared.lock().unwrap().p.level, 21);
        app.click(73, 112, false);
        app.click(470, 37, false);
        app.click(710, 35, false);
        let state = app.shared.lock().unwrap();
        assert!(state.p.is_manual() && !state.paused);
    }
}
