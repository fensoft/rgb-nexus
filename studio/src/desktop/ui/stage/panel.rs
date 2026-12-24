//! Draw controls and hit-test them from the very same rectangles.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    X,
    Y,
    Width,
    Height,
    Angle,
    Bend,
}
impl Field {
    pub fn parse(self, text: &str) -> Option<Action> {
        let v = text
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())?;
        let n = (v.clamp(0., 100.) * 10.).round() as i32;
        Some(match self {
            Self::X => Action::SetX(n),
            Self::Y => Action::SetY(n),
            Self::Width => Action::SetWidth(n.max(1)),
            Self::Height => Action::SetHeight(n.max(1)),
            Self::Angle => Action::Rotate(v.round().rem_euclid(360.) as i32),
            Self::Bend => Action::Bend(v.clamp(-100., 100.).round() as i32),
        })
    }
}
#[derive(Clone, Copy)]
pub(super) enum Op {
    Properties(bool),
    Inspect,
    Do(Action),
    Field(Field),
    Slider(Field, Box2),
    Next(i32),
    Identify,
    Fit,
    Zoom(f64),
    Full,
    Inert,
}
struct Panel<'a> {
    canvas: Option<&'a Canvas>,
    point: Option<(i32, i32)>,
    hit: Option<Op>,
    input: Option<&'a (Field, String)>,
}
impl Panel<'_> {
    fn target(&mut self, rect: Box2, op: Op) {
        if self.point.is_some_and(|(x, y)| inside(rect, x, y)) {
            self.hit = Some(op)
        }
    }
    fn button(&mut self, x: i32, y: i32, w: i32, label: &str, on: bool, op: Op) {
        self.target((x, y, w, 34), op);
        if let Some(c) = self.canvas {
            let dim = matches!(op, Op::Inert);
            c.rect(x, y, w, 34, 13, if on { 0x2f6659 } else { 0x343b47 });
            c.rect(
                x + 1,
                y + 1,
                w - 2,
                32,
                12,
                if on { 0x1b3c35 } else { 0x222933 },
            );
            c.text(
                x + 3,
                y,
                w - 6,
                34,
                if w < 45 { 19 } else { 14 },
                if dim {
                    0x697483
                } else if on {
                    MINT
                } else {
                    WHITE
                },
                label,
                true,
            );
        }
    }
    fn text(&self, x: i32, y: i32, w: i32, label: &str) {
        if let Some(c) = self.canvas {
            c.text(x, y, w, 21, 13, DIM, label, false);
        }
    }
    fn field(&mut self, x: i32, y: i32, w: i32, key: Field, label: &str, value: i32, locked: bool) {
        self.target(
            (x, y, w, 34),
            if locked { Op::Inert } else { Op::Field(key) },
        );
        if let Some(c) = self.canvas {
            let active = self.input.filter(|v| v.0 == key);
            let text = if let Some((_, s)) = active {
                format!("{s}│")
            } else {
                match key {
                    Field::Angle => format!("{value}°"),
                    Field::Bend => format!("{value} %"),
                    _ => format!("{:.1} %", value as f32 / 10.),
                }
            };
            c.rect(
                x,
                y,
                w,
                34,
                12,
                if active.is_some() { MINT } else { 0x333b47 },
            );
            c.rect(x + 1, y + 1, w - 2, 32, 11, 0x10151c);
            c.text(x + 9, y, 23, 34, 13, DIM, label, false);
            c.text(
                x + if label.is_empty() { 2 } else { 22 },
                y,
                w - if label.is_empty() { 4 } else { 24 },
                34,
                14,
                if locked { DIM } else { WHITE },
                &text,
                true,
            );
        }
    }
    fn slider(&mut self, x: i32, y: i32, field: Field, v: i32, locked: bool) {
        let bounds = (x, y, 146, 34);
        self.target(
            bounds,
            if locked {
                Op::Inert
            } else {
                Op::Slider(field, bounds)
            },
        );
        if let Some(c) = self.canvas {
            let n = if field == Field::Angle {
                v * 145 / 359
            } else {
                (v + 100) * 145 / 200
            };
            let color = if locked { DIM } else { MINT };
            c.rect(x, y + 15, 146, 4, 4, 0x394251);
            c.rect(x, y + 15, n.max(1), 4, 4, color);
            c.rect(x + n - 5, y + 11, 12, 12, 12, color);
        }
    }
}
impl App {
    pub(super) fn stage_controls(
        &self,
        c: Option<&Canvas>,
        point: Option<(i32, i32)>,
        p: &Profile,
        view: View,
    ) -> Option<Op> {
        use Action::*;
        use Op::Do;
        let mut ui = Panel {
            canvas: c,
            point,
            hit: None,
            input: self.stage.input.as_ref(),
        };
        let scene = &p.scene;
        let full = self.stage.full;
        let (x, vy, w, vh) = view.clip;
        let y = if full { vy } else { 126 };
        let h = vh + vy - y;
        let top = y - 48;
        let right = self.layout.w - 279;
        let (live, boards, external, native, identifying) = {
            let g = self.shared.lock().unwrap();
            (
                g.surfaces.clone(),
                g.rig.boards.clone(),
                g.wled_active || g.game_frame.is_some() || g.suspended,
                g.native_channel && g.bridge_online,
                g.identify
                    .filter(|v| v.1.elapsed() < Duration::from_secs(2)),
            )
        };
        let (cx, cy) = (x + w / 2, y + h / 2);
        ui.button(x, top, 40, "↶", false, Do(Undo));
        ui.button(x + 46, top, 40, "↷", false, Do(Redo));
        ui.button(x + 99, top, 36, "−", false, Op::Zoom(1. / 1.2));
        if let Some(c) = c {
            c.text(
                x + 136,
                top,
                64,
                34,
                13,
                WHITE,
                &format!("{:.0}%", view.camera.zoom * 100.),
                true,
            );
        }
        ui.button(x + 200, top, 36, "+", false, Op::Zoom(1.2));
        ui.button(x + 243, top, 100, "Ajuster", false, Op::Fit);
        ui.button(
            x + w - 130,
            top,
            130,
            if full {
                "Quitter · Esc"
            } else {
                "Plein écran"
            },
            full,
            Op::Full,
        );
        let yb = y + h + 12;
        ui.button(x, yb, 115, "Aimant", scene.snap, Do(Snap));
        ui.button(x + 122, yb, 93, "Halos", scene.glow, Do(Glow));
        ui.button(x + 222, yb, 108, "Fond", scene.background, Do(Background));
        let n = self.stage.edit.selected.len();
        if let Some(c) = c {
            c.text(
                x + 342,
                yb,
                w - 345,
                34,
                13,
                DIM,
                &format!("{}  ·  {}", scene.items.len(), tr("périphériques")),
                false,
            );
            if !full {
                c.text(
                    x,
                    yb + 37,
                    w,
                    29,
                    13,
                    if external || !native || self.error {
                        0xffbc75
                    } else {
                        DIM
                    },
                    if self.error {
                        "Échec de sauvegarde"
                    } else if !native {
                        "Mets à jour le pont pour utiliser la scène."
                    } else if external {
                        "Source externe · scène en attente"
                    } else if !scene.enabled {
                        "Aperçu uniquement · active la scène pour l’envoyer aux appareils."
                    } else {
                        "Molette : zoom   ·   Clic milieu : déplacer   ·   Ctrl + clic : sélection"
                    },
                    false,
                );
            }
        }
        if !full {
            if let Some(c) = c {
                c.rect(
                    right,
                    top,
                    257,
                    34,
                    14,
                    if scene.enabled { 0x1c3e36 } else { 0x242b35 },
                );
                c.text(
                    right + 14,
                    top,
                    182,
                    34,
                    15,
                    if scene.enabled { MINT } else { WHITE },
                    if scene.enabled {
                        "Scène activée"
                    } else {
                        "Activer la scène"
                    },
                    false,
                );
                c.rect(
                    right + 203,
                    top + 7,
                    40,
                    20,
                    20,
                    if scene.enabled { MINT } else { 0x505b6d },
                );
                c.rect(
                    right + if scene.enabled { 225 } else { 205 },
                    top + 9,
                    16,
                    16,
                    16,
                    BG,
                );
            }
            ui.target((right, top, 257, 34), Do(Enable));
        }
        let Some(i) = self.stage.edit.primary(scene) else {
            if let Some(c) = c.filter(|_| !matches!(self.stage.tool, Tool::Desk | Tool::Custom)) {
                c.text(
                    cx - 215,
                    cy - 24,
                    430,
                    48,
                    17,
                    DIM,
                    "Active une sortie pour commencer.",
                    true,
                );
            }
            return ui.hit;
        };
        let item = &scene.items[i];
        let endpoint = workspace::connected(item, &live);
        let fallback = endpoint.map_or(item.shape, |d| d.shape);
        let next = match item.shape {
            scene::Shape::Keys => scene::Shape::Point,
            scene::Shape::Point => scene::Shape::Line,
            scene::Shape::Line => scene::Shape::Grid,
            scene::Shape::Grid => scene::Shape::Zone,
            scene::Shape::Zone if fallback == scene::Shape::Keys => scene::Shape::Keys,
            _ => scene::Shape::Point,
        };
        let lock = item.locked;
        let group = item.group != 0;
        let transform = |a| if lock { Op::Inert } else { Do(a) };
        let can_id = endpoint.is_some_and(|d| d.gain > 0) && p.level > 0 && native && !external;
        let flashing = endpoint.is_some_and(|d| identifying.is_some_and(|p| p.0 == d.device));
        let identify = if can_id { Op::Identify } else { Op::Inert };
        let group_action = if group {
            Do(Ungroup)
        } else if n > 1 {
            Do(Group)
        } else {
            Op::Inert
        };
        let lock_label = if lock {
            "Déverrouiller"
        } else {
            "Verrouiller"
        };
        let group_label = if group { "Dissocier" } else { "Grouper" };
        if !full && self.stage.tool == Tool::Properties {
            let px = right + 13;
            if let Some(c) = c {
                c.rect(right, y, 257, h + 70, 20, PANEL);
                c.text(
                    px,
                    y + 9,
                    148,
                    34,
                    14,
                    DIM,
                    &format!("{}  {}/{}", tr("Appareil"), i + 1, scene.items.len()),
                    false,
                );
                c.text(
                    px,
                    y + 47,
                    230,
                    30,
                    18,
                    WHITE,
                    &device_name(i, scene, &live, &boards),
                    false,
                );
                let sub = if n > 1 {
                    format!("{}  ·  {}", n, tr("sélectionnés"))
                } else {
                    format!(
                        "{} LED   ·   {}",
                        item.count,
                        tr(if item.custom.is_some() {
                            "Virtuel"
                        } else if endpoint.is_some() {
                            "En ligne"
                        } else {
                            "Hors ligne"
                        })
                    )
                };
                c.text(
                    px,
                    y + 77,
                    228,
                    21,
                    13,
                    if endpoint.is_some() { MINT } else { DIM },
                    &sub,
                    false,
                );
            }

            ui.button(px + 153, y + 10, 35, "‹", false, Op::Next(-1));
            ui.button(px + 195, y + 10, 35, "›", false, Op::Next(1));
            ui.button(px, y + 107, 112, lock_label, lock, Do(Lock));
            ui.button(px + 119, y + 107, 111, "Identifier", flashing, identify);
            ui.text(px, y + 153, 225, "Position et dimensions");
            let r = item.rect;
            for (dx, dy, k, label, v) in [
                (0, 179, Field::X, "X", r.x),
                (119, 179, Field::Y, "Y", r.y),
                (0, 220, Field::Width, tr("L"), r.w),
                (119, 220, Field::Height, "H", r.h),
            ] {
                ui.field(px + dx, y + dy, 111, k, label, v, lock);
            }
            ui.text(px, y + 264, 230, "Rotation");
            ui.slider(px + 5, y + 289, Field::Angle, r.rotation, lock);
            ui.field(px + 161, y + 289, 69, Field::Angle, "", r.rotation, lock);
            ui.button(px, y + 333, 112, "Miroir", r.mirror, transform(Mirror));
            ui.button(px + 119, y + 333, 111, group_label, group, group_action);
            ui.text(px, y + 377, 222, "Forme");
            let shape = match item.shape {
                scene::Shape::Point => "Point",
                scene::Shape::Keys => "Touches",
                scene::Shape::Line => "Ligne",
                scene::Shape::Grid => "Matrice",
                scene::Shape::Zone => "Zone",
            };
            let line = item.shape == scene::Shape::Line && !item.strip.custom();
            ui.button(
                px,
                y + 402,
                if line { 112 } else { 230 },
                shape,
                false,
                if item.custom.is_some() {
                    Op::Inert
                } else {
                    transform(Shape(next))
                },
            );
            if line {
                ui.button(
                    px + 119,
                    y + 402,
                    111,
                    if item.corner { "Angle" } else { "Courbe" },
                    item.corner,
                    transform(Corner),
                );
                ui.slider(px + 5, y + 446, Field::Bend, item.bend, lock);
                ui.field(px + 161, y + 446, 69, Field::Bend, "", item.bend, lock);
            }
            ui.button(px, y + 493, 51, "−", false, transform(Scale(0.9)));
            ui.button(px + 58, y + 493, 51, "+", false, transform(Scale(1.1)));
            ui.button(
                px + 118,
                y + 493,
                112,
                "Réinitialiser",
                false,
                transform(Reset(fallback)),
            );
            if let Some(c) = c {
                c.text(
                    px,
                    y + 532,
                    238,
                    23,
                    12,
                    DIM,
                    if self.stage.input.is_some() {
                        "Entrée : valider · Échap : annuler"
                    } else {
                        "Proportions verrouillées"
                    },
                    false,
                );
            }
        }
        if let Some((a, b)) = self.stage.menu {
            ui.hit = None;
            if let Some(c) = c {
                c.rect(a - 1, b - 1, 204, 390, 15, 0x434d5b);
                c.rect(a, b, 202, 388, 14, 0x151b24);
            }
            for (k, (label, op)) in [
                ("Identifier", identify),
                (lock_label, Do(Lock)),
                (group_label, group_action),
                ("Miroir", transform(Mirror)),
                ("Rotation +90°", transform(Rotate(item.rect.rotation + 90))),
                ("Réinitialiser", transform(Reset(fallback))),
                ("Ajuster", Op::Fit),
                ("Copier · Ctrl+C", Op::Properties(false)),
                (
                    "Coller · Ctrl+V",
                    if self.stage.arrange.copied() && !lock {
                        Op::Properties(true)
                    } else {
                        Op::Inert
                    },
                ),
                ("Contrôle LED", Op::Inspect),
            ]
            .into_iter()
            .enumerate()
            {
                ui.button(a + 6, b + 6 + k as i32 * 38, 190, label, false, op);
            }
        }
        ui.hit
    }
}
