use super::*;
use Command::*;

// Draw and hit-test the exact same boxes, including on resized windows.
struct Controls<'a> {
    canvas: Option<&'a Canvas>,
    point: Option<(i32, i32)>,
    hit: Option<Command>,
}

impl Controls<'_> {
    fn button(&mut self, r: Box2, label: &str, action: Command, active: bool, enabled: bool) {
        if enabled && self.point.is_some_and(|(x, y)| inside(r, x, y)) {
            self.hit = Some(action);
        }
        let Some(c) = self.canvas else { return };
        let (x, y, w, h) = r;
        let danger = matches!(action, Delete);
        let (fill, ink) = if !enabled {
            (0x1d232c, 0x697483)
        } else if active {
            (0x1b3c35, MINT)
        } else if danger {
            (0x32252d, 0xffaaa6)
        } else {
            (0x272e39, WHITE)
        };
        c.rect(x, y, w, h, 11, if active { 0x2f6659 } else { fill });
        c.rect(x + 1, y + 1, w - 2, h - 2, 10, fill);
        if !label.is_empty() {
            c.text(
                x + 3,
                y,
                w - 6,
                h,
                if w < 40 { 20 } else { 13 },
                ink,
                label,
                true,
            );
        }
    }
}

impl Layouts {
    pub(super) fn controls(
        &self,
        canvas: Option<&Canvas>,
        point: Option<(i32, i32)>,
        panel: Box2,
    ) -> Option<Command> {
        let (left, top, width, height) = panel;
        let (x, y, w) = (left + 12, top + 8, width - 24);
        let half = (w - 7) / 2;
        let second = x + w - half;
        let mut ui = Controls {
            canvas,
            point,
            hit: None,
        };
        let rows = self.rows();
        let ready = rows.is_ok();
        let error = rows.err().unwrap_or("");
        let rows = rows.unwrap_or_default();
        let pages = rows.len().div_ceil(PAGE).max(1);
        let selected = self.selected.is_some();
        let line = ((height - 375) / PAGE as i32).clamp(38, 58);
        let actions = y + 63 + line * PAGE as i32;
        if let Some(c) = canvas {
            c.rect(left, top, width, height, 20, PANEL);
            c.text(
                x + 2,
                y,
                w - 78,
                30,
                14,
                WHITE,
                &format!("{}  {}/{}", tr("Mes dispositions"), self.page + 1, pages),
                false,
            );
            if rows.is_empty() {
                c.rect(x, y + 39, w, line * PAGE as i32 - 6, 12, 0x13181f);
                c.text(
                    x,
                    y + line * 2 - 3,
                    w,
                    44,
                    27,
                    if ready { MINT } else { DIM },
                    "▦",
                    true,
                );
                c.text(
                    x + 4,
                    y + line * 2 + 43,
                    w - 8,
                    24,
                    13,
                    DIM,
                    if ready {
                        "Aucune disposition enregistrée"
                    } else {
                        error
                    },
                    true,
                );
            }
        }
        ui.button((x + w - 68, y, 31, 30), "‹", Page(-1), false, pages > 1);
        ui.button((x + w - 31, y, 31, 30), "›", Page(1), false, pages > 1);
        for (i, saved) in rows.iter().enumerate().skip(self.page * PAGE).take(PAGE) {
            let top = y + 38 + (i % PAGE) as i32 * line;
            let on = self.selected == Some(i);
            ui.button((x, top, w, line - 5), "", Load(i), on, true);
            if let Some(c) = canvas {
                let mid = top + (line - 5) / 2;
                let pixels = saved.thumb.get_or_init(|| thumbnail(&saved.scene));
                let thumb_h = (line - 11).min(32);
                c.bitmap(x + 7, mid - thumb_h / 2, 68, thumb_h, 68, 32, pixels);
                c.text(
                    x + 85,
                    mid - 18,
                    w - 92,
                    20,
                    14,
                    if on { MINT } else { WHITE },
                    &format!("{}\u{200b}", saved.name),
                    false,
                );
                c.text(
                    x + 85,
                    mid + 1,
                    w - 92,
                    17,
                    12,
                    DIM,
                    &format!("{} {}", saved.scene.items.len(), tr("périphériques")),
                    false,
                );
            }
        }
        if let Some(c) = canvas {
            let hint = if !self.message.is_empty() {
                self.message
            } else if !rows.is_empty() && self.prompt.is_none() {
                "Clic : charger · Ctrl : sélectionner"
            } else {
                ""
            };
            let color = match self.message {
                "" => DIM,
                "Disposition exportée" => MINT,
                _ => 0xffbc75,
            };
            c.text(x, actions - 26, w, 22, 12, color, hint, true);
        }
        if let Some(cmd) = self.prompt {
            // While confirming a destructive operation, ignore the underlying
            // list and navigation so the target cannot silently change.
            ui.hit = None;
            let typing = matches!(cmd, New | Rename);
            if let Some(c) = canvas {
                let title = match cmd {
                    Delete => "Supprimer la disposition ?",
                    Replace => "Remplacer la disposition ?",
                    _ => "Nom de la disposition",
                };
                c.text(x, actions, w, 29, 14, WHITE, title, true);
                c.rect(
                    x,
                    actions + 34,
                    w,
                    38,
                    12,
                    if typing { MINT } else { 0x434d5b },
                );
                c.rect(x + 1, actions + 35, w - 2, 36, 11, BG);
                let name = if typing {
                    let tail = self.name.chars().count().saturating_sub(22);
                    format!("{}│", self.name.chars().skip(tail).collect::<String>())
                } else {
                    format!("{}\u{200b}", self.name)
                };
                c.text(x + 10, actions + 34, w - 20, 38, 14, WHITE, &name, false);
            }
            ui.button((x, actions + 86, half, 34), "Annuler", Cancel, false, true);
            ui.button(
                (second, actions + 86, half, 34),
                if typing { "Enregistrer" } else { "Confirmer" },
                Accept,
                true,
                true,
            );
            return ui.hit;
        }
        ui.button((x, actions, w, 33), "Enregistrer sous…", New, ready, ready);
        for (i, (a, label, b, other, enabled)) in [
            (Rename, "Renommer", Duplicate, "Dupliquer", selected),
            (Replace, "Remplacer", Delete, "Supprimer", selected),
            (Import, "Importer", Export, "Exporter", ready),
        ]
        .into_iter()
        .enumerate()
        {
            let t = actions + 39 * (i as i32 + 1);
            ui.button((x, t, half, 33), label, a, false, enabled);
            ui.button(
                (second, t, half, 33),
                other,
                b,
                false,
                enabled || b == Export,
            );
        }
        if let Some(c) = canvas {
            c.text(
                x + 2,
                actions + 157,
                w - 4,
                25,
                13,
                DIM,
                "Préréglages",
                false,
            );
        }
        for (i, name) in PRESETS.into_iter().enumerate() {
            let l = if i % 2 == 0 { x } else { second };
            let t = actions + 186 + (i / 2) as i32 * 38;
            ui.button((l, t, half, 32), "", Preset(name), false, true);
            if let Some(c) = canvas {
                let (screen, keys, mouse, _) = geometry(name);
                for (r, ink) in [
                    (screen, if name == "Ambilight" { MINT } else { 0x7393b6 }),
                    (keys, MINT),
                    (mouse, 0xffbc75),
                ] {
                    let (u, v) = (l + 6 + r.x * 28 / 1000, t + 7 + r.y * 18 / 1000);
                    let (dw, dh) = ((r.w * 28 / 1000).max(2), (r.h * 18 / 1000).max(2));
                    c.rect(u, v, dw, dh, 2, ink);
                    if r == screen {
                        c.rect(u + 1, v + 1, dw - 2, dh - 2, 1, BG);
                    }
                }
                c.text(l + 35, t, half - 39, 32, 13, WHITE, name, true);
            }
        }
        if self.previous.is_some() {
            ui.button(
                (x, actions + 264, w, 30),
                "Revenir à la disposition précédente",
                Previous,
                false,
                true,
            );
        }
        ui.hit
    }
}

// Small, static geometry previews. Trace continuous rails rather than iterating
// over all hardware addresses; never load a backdrop or render a live effect.
fn thumbnail(scene: &scene::Scene) -> Vec<u32> {
    let mut px = vec![0x0d131c; 68 * 32];
    let mut block = |x: i32, y: i32, w: i32, h: i32, color| {
        for v in y.max(0)..(y + h).min(32) {
            for u in x.max(0)..(x + w).min(68) {
                px[(68 * v + u) as usize] = color;
            }
        }
    };
    let bounds = |r: Placement| {
        (
            2 + r.x * 64 / 1000,
            1 + r.y * 30 / 1000,
            (r.w * 64 / 1000).max(2),
            (r.h * 30 / 1000).max(2),
        )
    };
    if scene.desk.show_monitor {
        let (x, y, w, h) = bounds(scene.desk.monitor);
        block(x, y, w, h, 0x596c86);
        block(x + 1, y + 1, w - 2, h - 2, 0x243347);
    }
    for item in scene.items.iter().filter(|i| !i.hidden) {
        let (x, y, w, h) = bounds(item.rect);
        match item.shape {
            scene::Shape::Line => {
                for i in 0..=96 {
                    let [u, v] = item.strip.path_point(item, i as f32 / 96.);
                    block(
                        x + (u * w as f32) as i32,
                        y + (v * h as f32) as i32,
                        1,
                        2,
                        MINT,
                    );
                }
            }
            scene::Shape::Keys => {
                block(x, y, w, h, 0x345285);
                for v in (0..h).step_by(2) {
                    for u in (0..w).step_by(3) {
                        block(x + u, y + v, 2, 1, 0x8db6ff);
                    }
                }
            }
            scene::Shape::Point => block(x, y, w, h, 0xffbc75),
            _ => block(x, y, w, h, 0xba8cff),
        }
    }
    px
}
