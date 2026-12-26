use super::*;
use market::Listing;

pub(in super::super::super) fn script_sample(
    c: &Canvas,
    (x, y, w, h): Rect,
    row: Option<&Listing>,
    live: Option<&Frame>,
) {
    if let Some(frame) = live.or_else(|| row.and_then(|r| r.preview.as_ref())) {
        let mut pixels = [0u32; 102];
        for (i, &cell) in CELLS.iter().enumerate() {
            pixels[cell / 22 * 17 + cell % 22 - 1] = tone(frame[i], 1.);
        }
        c.bitmap(x, y, w, h, 17, 6, &pixels);
    } else {
        let (icon, tint) = match row.map(|r| r.category) {
            Some(market::Category::Audio) => ("♫", TINT[3]),
            Some(market::Category::Reactive) => ("⌨", TINT[5]),
            _ => ("◈", TINT[4]),
        };
        c.rect(x, y, w, h, 7, CONTROL);
        c.text(x, y, w, h, 16, tint, icon, true);
    }
}

impl<'a> Panel<'a> {
    pub(super) fn script(&self, layer: &Layer) -> Option<&'a Listing> {
        let Source::Script { id, .. } = &layer.source else {
            return None;
        };
        self.market.rows.iter().find(|r| r.owns(id))
    }

    pub(super) fn layer_error(
        &self,
        index: usize,
        layer: &Layer,
        row: Option<&Listing>,
    ) -> Option<&'a str> {
        if let Some(error) = self
            .frames
            .and_then(|f| f.errors.get(index))
            .and_then(Option::as_deref)
        {
            return Some(error);
        }
        let Source::Script { id, .. } = &layer.source else {
            return None;
        };
        if row.is_some_and(|r| r.variants().any(|v| v.local.as_ref() == Some(id))) {
            return None;
        }
        Some("Effet absent")
    }

    pub(super) fn effect_header(&mut self, layout: Layout, editor: &Layers) {
        let y = layout.bar();
        let right = 212 + layout.width();
        let w = layout.width() - 423;
        let query = &editor.picker.query;
        let focus = editor.input == Some(Field::Search);
        self.target((212, y, w, 36), Action::Input(Field::Search));
        if !query.is_empty() {
            self.target((212 + w - 30, y, 30, 36), Action::ResetSearch);
        }
        if let Some(c) = self.canvas {
            c.rect(212, y, w, 36, 11, if focus { MINT } else { CONTROL });
            c.rect(213, y + 1, w - 2, 34, 10, PANEL);
            if query.is_empty() {
                c.text(222, y, w - 16, 36, 14, DIM, "Rechercher", false);
            } else {
                let first = query
                    .chars()
                    .count()
                    .saturating_sub(((w - 44) / 9) as usize);
                let mut label: String = query.chars().skip(first).collect();
                if focus {
                    label.push('│');
                }
                c.text(222, y, w - 40, 36, 14, WHITE, &label, false);
                c.text(212 + w - 30, y, 30, 36, 17, DIM, "×", true);
            }
        }
        for (offset, width, filter, label) in [
            (417, 48, Filter::All, "Tous"),
            (363, 74, Filter::Installed, "Installés"),
            (283, 68, Filter::Native, "Natifs"),
        ] {
            self.button(
                (right - offset, y, width, 36),
                label,
                Action::Filter(filter),
                editor.picker.filter == filter,
                true,
            );
        }
        self.button(
            (right - 209, y, 107, 36),
            "Importer HTML",
            Action::Import,
            false,
            !self.importing,
        );
    }

    pub(super) fn effect_card(&mut self, rect: Rect, choice: Choice, source: &Source) {
        self.target(rect, Action::Effect(choice));
        let Some(c) = self.canvas else { return };
        let (x, y, w, h) = rect;
        let (active, title, tag, tint) = match choice {
            Choice::Interactive(kind) => (
                Interactive::from_source(source) == Some(kind),
                kind.name().to_owned(),
                kind.family(),
                if kind == Interactive::Screen {
                    TINT[4]
                } else {
                    MINT
                },
            ),
            Choice::Native(i) => {
                let id = EFFECTS[i].id;
                let active = matches!(source, Source::Native(current) if current == id);
                (active, effect_name(id), TAGS[1], TINT[1])
            }
            Choice::Installed(i) => {
                let row = &self.market.rows[i];
                let active = matches!(source, Source::Script { id, .. } if row.owns(id));
                let origin = market::SOURCES.get(row.source).copied().unwrap_or("HTML");
                let (tag, tint) = match row.category {
                    market::Category::Audio => ("♫ Audio", TINT[3]),
                    market::Category::Reactive => ("Interaction/capteur", TINT[5]),
                    market::Category::Visual => (origin, TINT[4]),
                };
                (active, row.title.clone(), tag, tint)
            }
        };
        c.rect(x, y, w, h, 12, if active { ACTIVE } else { PANEL });
        let thumb = (x + 8, y + 9, 45, 26);
        match choice {
            Choice::Interactive(kind) => interactive::sample(c, thumb, kind),
            Choice::Native(i) => sample(c, thumb, i),
            Choice::Installed(i) => script_sample(c, thumb, Some(&self.market.rows[i]), None),
        }
        c.text(
            x + 60,
            y + 2,
            w - 66,
            21,
            14,
            if active { MINT } else { WHITE },
            &title,
            false,
        );
        c.text(x + 60, y + 22, w - 66, 19, 12, tint, tag, false);
    }
}
