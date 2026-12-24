use super::*;
#[derive(Default)]
pub(super) struct Hints {
    at: (i32, i32),
    hover: Option<(&'static str, Instant)>,
    shown: bool,
}
impl App {
    fn hint_at(&self, x: i32, y: i32) -> Option<&'static str> {
        if self.stage.menu.is_some() || self.drag >= 0 {
            return None;
        }
        let (l, t, w, h) = self.stage.clip(self.layout);
        let full = self.stage.full;
        let y0 = if full { t - 48 } else { 78 };
        if (y0..y0 + 34).contains(&y) {
            return match x - l {
                0..40 => Some("Annuler la dernière modification · Ctrl+Z"),
                46..86 => Some("Rétablir la modification · Ctrl+Y"),
                99..135 => Some("Réduire le zoom"),
                200..236 => Some("Agrandir le zoom"),
                243..343 => Some("Cadrer les appareils visibles · 0"),
                dx if dx >= w - 130 && dx < w => Some("Plein écran · F11 / Échap"),
                dx if !full && dx > w => Some("Envoyer la scène aux appareils"),
                _ => None,
            };
        }
        if !full {
            for (i, hint) in [
                "Modifier la position, la taille et la rotation",
                "Renommer, masquer ou régler la luminosité",
                "Dessiner un tracé et choisir la première LED",
                "Sélectionner et peindre les LED",
                "Calibrer les dimensions en millimètres",
                "Enregistrer, importer ou changer de disposition",
                "Aligner, répartir et mesurer",
                "Dessiner un appareil sans matériel",
                "Vérifier les adresses et tester les LED",
            ]
            .into_iter()
            .enumerate()
            {
                if inside(self.tab_bounds(i), x, y) {
                    return Some(hint);
                }
            }
            if self.stage.tool == Tool::Properties
                && (self.layout.w - 279..self.layout.w - 22).contains(&x)
            {
                let dx = x - (self.layout.w - 279);
                return match y - 126 {
                    9..46 => Some("Changer d’appareil"),
                    107..141 if dx < 130 => Some("Verrouiller la sélection · Ctrl+L"),
                    107..141 => Some("Faire clignoter uniquement cet appareil"),
                    179..254 => Some("Saisir un pourcentage puis Entrée"),
                    289..323 => Some("Glisser ou saisir un angle en degrés"),
                    333..367 if dx < 130 => Some("Inverser horizontalement"),
                    333..367 => Some("Grouper la sélection · Ctrl+G"),
                    402..436 => Some("Changer la forme d’échantillonnage"),
                    493..527 if dx < 130 => Some("Redimensionner sans déformer"),
                    493..527 => Some("Restaurer la disposition de cet appareil"),
                    _ => None,
                };
            }
        }
        if (t + h + 12..t + h + 46).contains(&y) {
            return match x - l {
                0..115 => Some("Aligner sur la grille et les autres appareils"),
                122..215 => Some("Afficher les halos lumineux"),
                222..330 => Some("Afficher le fond de l’effet"),
                _ => None,
            };
        }
        None
    }
    pub(in super::super) fn stage_hover(&mut self, x: i32, y: i32) -> bool {
        if !self.editing_stage() {
            return false;
        }
        let label = self.hint_at(x, y);
        let hints = &mut self.stage.hints;
        let hide = hints.shown && hints.hover.map(|p| p.0) != label;
        if hints.hover.map(|p| p.0) != label {
            hints.hover = label.map(|v| (v, Instant::now()));
            hints.at = (x, y);
            hints.shown = false;
        }
        if self.stage.tool == Tool::Check {
            let view = self.stage_view(&self.shared.lock().unwrap().p.scene);
            return self.check_hover(x, y, view) || hide;
        }
        hide
    }
    pub(in super::super) fn stage_tick(&mut self, visible: bool) -> bool {
        if !self.editing_stage() {
            return false;
        }
        if !visible {
            if self.stage.tool == Tool::Check {
                self.check_exit();
            }
            self.stage.hints = Default::default();
            return false;
        }
        let changed = self.stage.tool == Tool::Check && self.check_tick();
        let h = &mut self.stage.hints;
        if !h.shown
            && h.hover
                .is_some_and(|(_, t)| t.elapsed() >= Duration::from_millis(450))
        {
            h.shown = true;
            return true;
        }
        changed
    }
    pub(super) fn draw_hint(&self, c: &Canvas) {
        let h = &self.stage.hints;
        if !h.shown || self.drag >= 0 || self.stage.menu.is_some() {
            return;
        }
        let Some((label, _)) = h.hover else { return };
        let label = tr(label);
        let w = (label.chars().count() as i32 * 8 + 32).clamp(124, 480);
        let x = (h.at.0 + 10).min(self.layout.w - w - 8);
        let y = if h.at.1 + 66 >= self.layout.h {
            h.at.1 - 47
        } else {
            h.at.1 + 22
        };
        c.rect(x, y, w, 34, 11, 0x495663);
        c.rect(x + 1, y + 1, w - 2, 32, 10, 0x151b24);
        c.text(x + 6, y, w - 12, 34, 13, WHITE, label, true);
    }
}
