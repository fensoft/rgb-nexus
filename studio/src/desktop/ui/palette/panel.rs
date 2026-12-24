//! Shared drawing and hit testing for the ramp, stop inspector and library.
use super::*;

// Use a single scanline for each strip; Canvas reuses unchanged bitmaps.
fn strip(c: &Canvas, x: i32, y: i32, w: i32, h: i32, sample: impl Fn(u16) -> [u8; 3]) {
    let pixels: Vec<_> = (0..w)
        .map(|i| tone(sample(scale(i, w - 1, 1000) as u16), 1.))
        .collect();
    c.bitmap(x, y, w, h, w, 1, &pixels);
}

struct Panel<'a> {
    c: Option<&'a Canvas>,
    point: Option<(i32, i32)>,
    hit: Option<Action>,
}

impl Panel<'_> {
    fn target(&mut self, x: i32, y: i32, w: i32, h: i32, action: Action) {
        if self
            .point
            .is_some_and(|(u, v)| (x..x + w).contains(&u) && (y..y + h).contains(&v))
        {
            self.hit = Some(action);
        }
    }

    fn button(&mut self, x: i32, y: i32, w: i32, text: &str, action: Option<Action>) {
        if let Some(c) = self.c {
            match action {
                None => {
                    c.rect(x, y, w, 36, 13, 0x20252d);
                    c.text(x, y, w, 36, 15, 0x778292, text, true);
                }
                Some(Action::Save) => {
                    c.rect(x, y, w, 36, 13, 0x203b37);
                    c.text(x, y, w, 36, 15, MINT, text, true);
                }
                Some(Action::Confirm(_)) => {
                    c.rect(x, y, w, 36, 13, 0x35262e);
                    c.text(x, y, w, 36, 15, 0xffb0a7, text, true);
                }
                _ => c.button(x, y, w, text, matches!(action, Some(Action::Apply))),
            }
        }
        if let Some(action) = action {
            self.target(x, y, w, 36, action);
        }
    }

    fn field(&mut self, x: i32, y: i32, w: i32, text: &str, active: bool, action: Action) {
        if let Some(c) = self.c {
            c.rect(x, y, w, 36, 12, if active { MINT } else { 0x374150 });
            c.rect(x + 1, y + 1, w - 2, 34, 11, BG);
            c.text(x + 12, y, w - 24, 36, 15, WHITE, text, false);
        }
        self.target(x, y, w, 36, action);
    }
}

impl Editor {
    pub(super) fn controls(
        &self,
        l: Layout,
        mix: &Mix,
        c: Option<&Canvas>,
        point: Option<(i32, i32)>,
    ) -> Option<Action> {
        use Action::*;
        let layer = mix.layers.get(self.layer)?;
        let mut panel = Panel {
            c,
            point,
            hit: None,
        };
        let w = ramp_width(l);
        let right = LEFT + w;
        let extra = (l.h - 720).clamp(0, 150);
        let y = 238 + extra;
        let stops = &self.draft.stops;
        let selected = stops[self.selected];
        let mapping = matches!(
            layer.source,
            Source::Base
                | Source::Native(_)
                | Source::Script { .. }
                | Source::Reactive(_)
                | Source::Screen(_)
        );
        if let Some(c) = c {
            c.rect(212, 76, w + 48, 270 + extra, 24, PANEL);
            c.label(LEFT, 90, w - 214, 21, WHITE, "Dégradé");
            c.rect(right - 202, 92, 202, 28, 16, 0x203b37);
            let mode = match layer.source {
                Source::Base
                | Source::Native(_)
                | Source::Script { .. }
                | Source::Reactive(_)
                | Source::Screen(_) => "Intensité de l’effet",
                Source::Solid(_) => "Convertir en dégradé",
                Source::Gradient => "De gauche à droite",
            };
            c.text(right - 202, 92, 202, 28, 13, MINT, mode, true);
            c.label(
                LEFT,
                122,
                w,
                14,
                DIM,
                "Cliquer pour ajouter · Glisser pour déplacer",
            );
            strip(c, LEFT, TOP, w + 1, y - TOP, |p| self.draft.at(p));
        }
        if stops.len() < MAX_STOPS {
            panel.target(LEFT, TOP, w + 1, y - TOP, Ramp);
        }
        for i in (0..stops.len())
            .filter(|&i| i != self.selected)
            .chain([self.selected])
        {
            let stop = stops[i];
            let x = LEFT + scale(stop.at.into(), 1000, w);
            let selected = i == self.selected;
            if let Some(c) = c {
                if selected {
                    c.rect(x - 2, TOP, 4, y - TOP, 0, BG);
                    c.rect(x - 1, TOP, 2, y - TOP, 0, WHITE);
                }
                c.rect(
                    x - 12,
                    y - 12,
                    24,
                    24,
                    24,
                    if selected { MINT } else { DIM },
                );
                c.rect(x - 10, y - 10, 20, 20, 20, BG);
                c.rect(x - 8, y - 8, 16, 16, 16, tone(stop.color, 1.));
            }
            panel.target(x - 13, y - 15, 27, 29, Handle(i));
        }
        if let Some(c) = c {
            c.label(LEFT, y + 27, 142, 16, WHITE, "Points d’arrêt");
            c.label(
                LEFT + 148,
                y + 27,
                78,
                14,
                DIM,
                &format!("{} / {}", stops.len(), MAX_STOPS),
            );
        }
        panel.button(
            right - 213,
            y + 25,
            100,
            "− Point",
            (stops.len() > 2).then_some(Remove),
        );
        panel.button(
            right - 105,
            y + 25,
            105,
            "+ Point",
            (stops.len() < MAX_STOPS).then_some(Add),
        );
        let pitch = ((w + 5) / stops.len() as i32).min(63);
        for (i, stop) in stops.iter().enumerate() {
            let x = LEFT + i as i32 * pitch;
            if let Some(c) = c {
                let edge = if i == self.selected { MINT } else { 0x394251 };
                c.rect(x, y + 70, pitch - 5, 26, 12, edge);
                c.rect(x + 2, y + 72, pitch - 9, 22, 10, BG);
                c.rect(x + 4, y + 74, pitch - 13, 18, 8, tone(stop.color, 1.));
            }
            panel.target(x, y + 70, pitch - 5, 26, Select(i));
        }

        self.color_controls(&mut panel, w, y + 121, selected);
        let footer = 644 + extra;
        if mapping && layer.palette.is_some() {
            panel.button(LEFT, footer, 167, "Sans palette", Some(Clear));
        }
        panel.button(right - 258, footer, 106, "Annuler", Some(Cancel));
        panel.button(
            right - 142,
            footer,
            142,
            "Appliquer",
            (!self.incomplete_hex()).then_some(Apply),
        );
        self.library(&mut panel, &mix.palettes, right + 56, extra);
        panel.hit
    }

    fn color_controls(&self, panel: &mut Panel, w: i32, y: i32, stop: Stop) {
        let color = tone(stop.color, 1.);
        let hex = match &self.input {
            Some(Input::Hex(t)) => format!("#{t}│"),
            _ => format!("#{color:06X}"),
        };
        let editing = matches!(self.input, Some(Input::Hex(_)));
        if let Some(c) = panel.c {
            c.rect(212, y - 2, w + 48, 255, 24, PANEL);
            c.rect(LEFT, y + 9, 36, 36, 14, color);
            c.label(
                LEFT + 48,
                y + 11,
                150,
                17,
                WHITE,
                &format!("{}   ·   {:.1} %", self.selected + 1, stop.at as f32 / 10.),
            );
            if editing {
                let ink = if self.incomplete_hex() { 0xffae94 } else { DIM };
                c.label(LEFT + w - 274, y + 11, 150, 13, ink, "Format : #RRGGBB");
            }
        }
        panel.field(LEFT + w - 120, y + 9, 120, &hex, editing, Action::Hex);
        let length = w - 107;
        for (i, label) in ["R", "G", "B"].into_iter().enumerate() {
            let row = y + 74 + i as i32 * 38;
            if let Some(c) = panel.c {
                let v = stop.color[i];
                let x = TRACK + scale(v.into(), 255, length);
                c.text(LEFT, row - 16, 24, 32, 14, DIM, label, true);
                strip(c, TRACK, row - 5, length + 1, 10, |p| {
                    let mut rgb = stop.color;
                    rgb[i] = scale(p.into(), 1000, 255) as u8;
                    rgb
                });
                c.rect(x - 9, row - 9, 18, 18, 18, WHITE);
                c.rect(x - 6, row - 6, 12, 12, 12, BG);
                c.rect(x - 4, row - 4, 8, 8, 8, color);
                c.text(
                    LEFT + w - 46,
                    row - 16,
                    46,
                    32,
                    15,
                    WHITE,
                    &v.to_string(),
                    true,
                );
            }
            panel.target(TRACK - 10, row - 15, length + 21, 30, Action::Channel(i));
        }
        let count = COLORS.len() as i32;
        for (i, &v) in COLORS.iter().enumerate() {
            let x = LEFT + i as i32 * (w - 32) / (count - 1);
            if let Some(c) = panel.c {
                if v == color {
                    c.rect(x - 3, y + 189, 38, 38, 38, WHITE);
                }
                c.rect(x - 1, y + 191, 34, 34, 34, BG);
                c.rect(x + 1, y + 193, 30, 30, 30, v);
            }
            panel.target(x - 1, y + 191, 34, 34, Action::Preset(v));
        }
    }

    fn library(&self, panel: &mut Panel, entries: &[Palette], x: i32, extra: i32) {
        use Action::*;
        let pages = entries.len().div_ceil(ROWS).max(1);
        let page = self.page.min(pages - 1);
        let replacing = entries.iter().any(|v| v.name == self.name());
        let full = !replacing && entries.len() == MAX_PALETTES;
        let label = if full {
            "Bibliothèque pleine"
        } else if replacing {
            "Remplacer"
        } else {
            "Enregistrer"
        };
        if let Some(c) = panel.c {
            c.rect(x - 16, 76, 282, 624 + extra, 24, PANEL);
            c.label(x, 90, 187, 20, WHITE, "Mes palettes");
            c.text(
                x + 186,
                90,
                64,
                32,
                13,
                DIM,
                &format!("{} / {}", entries.len(), MAX_PALETTES),
                true,
            );
            if entries.is_empty() {
                c.text(x, 353, 250, 48, 14, DIM, "Aucune palette enregistrée", true);
            }
        }
        let editing = matches!(self.input, Some(Input::Name(_)));
        let name = match &self.input {
            Some(Input::Name(text)) if text.is_empty() => "Nom de la palette".into(),
            Some(Input::Name(text)) => format!("{text}│"),
            _ => self.draft.name.clone(),
        };
        panel.field(x, 142, 250, &name, editing, Name);
        panel.button(
            x,
            190,
            250,
            label,
            (!full && !self.name().is_empty() && !self.incomplete_hex()).then_some(Save),
        );
        for (row, value) in entries.iter().skip(page * ROWS).take(ROWS).enumerate() {
            let i = page * ROWS + row;
            let y = 247 + row as i32 * 65;
            if self.deleting == Some(i) {
                if let Some(c) = panel.c {
                    c.text(x, y, 250, 22, 14, 0xffae94, "Supprimer la palette ?", true);
                }
                panel.button(x, y + 23, 123, "Supprimer", Some(Confirm(i)));
                panel.button(x + 132, y + 23, 118, "Annuler", Some(Dismiss));
                continue;
            }
            if let Some(c) = panel.c {
                let active = value == &self.draft;
                c.rect(x, y, 250, 56, 14, if active { 0x203b37 } else { 0x222933 });
                c.label(
                    x + 11,
                    y + 1,
                    188,
                    15,
                    if active { MINT } else { WHITE },
                    &value.name,
                );
                strip(c, x + 11, y + 33, 187, 12, |p| value.at(p));
                c.text(x + 207, y + 7, 42, 42, 21, DIM, "×", true);
            }
            panel.target(x, y, 207, 56, Load(i));
            panel.target(x + 207, y, 43, 56, Delete(i));
        }
        if pages > 1 {
            let y = 509;
            if let Some(c) = panel.c {
                c.text(
                    x + 44,
                    y,
                    162,
                    36,
                    14,
                    DIM,
                    &format!("{} / {}", page + 1, pages),
                    true,
                );
            }
            panel.button(x, y, 44, "‹", Some(Page((page + pages - 1) % pages)));
            panel.button(x + 206, y, 44, "›", Some(Page((page + 1) % pages)));
        }
        let y = 560 + extra;
        if let Some(c) = panel.c {
            c.rect(x, y, 250, 1, 0, 0x303743);
            c.label(x, y + 8, 250, 15, DIM, "Préréglages");
        }
        for (i, starter) in starters().iter().enumerate() {
            let left = x + 86 * i as i32;
            if let Some(c) = panel.c {
                c.rect(left, y + 46, 78, 74, 14, 0x252c36);
                strip(c, left + 6, y + 52, 66, 34, |p| starter.at(p));
                c.text(left, y + 86, 78, 34, 13, WHITE, &starter.name, true);
            }
            panel.target(left, y + 46, 78, 74, Starter(i));
        }
    }
}
