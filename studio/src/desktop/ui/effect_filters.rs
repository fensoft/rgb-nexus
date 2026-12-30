//! Effect behavior is independent of the renderer and catalog source.
use super::*;
use market::{Listing, Trigger};

const INPUTS: [Trigger; 6] = [
    Trigger::Keyboard,
    Trigger::Mouse,
    Trigger::Sensor,
    Trigger::Screen,
    Trigger::Game,
    Trigger::Event,
];

fn input_style(input: Trigger) -> (&'static str, &'static str, u32) {
    match input {
        Trigger::Keyboard => ("⌨", "Clavier", TINT[5]),
        Trigger::Mouse => ("🖱", "Souris", TINT[5]),
        Trigger::Sensor => ("🌡", "Capteur", 0xff8585),
        Trigger::Screen => ("▣", "Écran", 0x66daef),
        Trigger::Game => ("🎮", "Jeu", 0xff90ce),
        Trigger::Event => ("⚡", "Événement", 0xffdc77),
    }
}

pub(super) fn listing_tag(row: &Listing) -> (String, u32) {
    let audio = row.category == market::Category::Audio;
    let Some(&first) = row.triggers.first() else {
        return if audio {
            ("Audio".into(), TINT[3])
        } else {
            (tr("Classique").into(), TINT[4])
        };
    };
    let mut tag = row
        .triggers
        .iter()
        .map(|&t| tr(input_style(t).1))
        .collect::<Vec<_>>()
        .join(" · ");
    if audio {
        tag.push_str(" · Audio");
    }
    (tag, input_style(first).2)
}

#[derive(Default)]
pub(super) struct Filters {
    pub open: bool,
    pub sources: Vec<usize>,
    pub native: Option<bool>,
    inputs: Vec<Trigger>,
    new_only: bool,
}

impl Filters {
    fn count(&self) -> usize {
        self.sources.len()
            + self.inputs.len()
            + self.native.is_some() as usize
            + self.new_only as usize
    }

    pub(super) fn variant<'a>(&self, row: &'a Listing) -> &'a Listing {
        row.visible_variants()
            .find(|r| self.sources.contains(&r.source))
            .unwrap_or(row)
    }
}

fn toggle<T: PartialEq>(items: &mut Vec<T>, value: T) {
    if let Some(i) = items.iter().position(|v| *v == value) {
        items.remove(i);
    } else {
        items.push(value);
    }
}

const MENU_W: i32 = 470;
const MENU_H: i32 = 258;
const COL: i32 = 150;
const ROW: i32 = 24;

impl Layout {
    fn filters_xy(self) -> (i32, i32) {
        let y = if self.grid() + MENU_H <= self.h - 98 {
            self.grid()
        } else {
            self.bar() - MENU_H - 6
        };
        (212 + self.width() - 5 - MENU_W, y)
    }
}

impl App {
    fn listing(&self, id: usize) -> Option<&Listing> {
        self.market.rows.get(id.checked_sub(EFFECTS.len() + 1)?)
    }

    pub(super) fn matches_library_filters(&self, id: usize) -> bool {
        let row = self.listing(id);
        let audio = row.is_some_and(|r| r.category == market::Category::Audio);
        let reactive = row.is_some_and(|r| !r.triggers.is_empty());
        let category = match self.filter {
            1 => !audio && !reactive,
            2 => audio,
            3 => reactive,
            _ => true,
        };
        let f = &self.filters;
        category
            && (!f.new_only || NEW_EFFECTS.contains(&id))
            && f.native
                .is_none_or(|native| row.is_none_or(|r| r.native) == native)
            && (f.sources.is_empty()
                || row.is_some_and(|r| r.origins.iter().any(|s| f.sources.contains(s))))
            && (f.inputs.is_empty()
                || row.is_some_and(|r| r.triggers.iter().any(|t| f.inputs.contains(t))))
    }

    pub(super) fn effect_tag(&self, id: usize) -> (String, u32) {
        if let Some(row) = self.listing(id) {
            listing_tag(row)
        } else if id == EFFECTS.len() {
            (tr("Fixe").into(), MINT)
        } else {
            (tr("Classique").into(), TINT[4])
        }
    }

    pub(super) fn draw_effect_tag(&self, c: &Canvas, id: usize, x: i32, y: i32, w: i32) {
        let (tag, tint) = self.effect_tag(id);
        let icon = match self.listing(id) {
            Some(row) if !row.triggers.is_empty() => input_style(row.triggers[0]).0,
            Some(row) if row.category == market::Category::Audio => "♫",
            _ if id == EFFECTS.len() => "■",
            _ => "◈",
        };
        c.text(x, y, 14, 18, 13, tint, icon, true);
        c.text(
            x + 18,
            y,
            w - 18,
            18,
            if w < 118 && tag.len() > 10 { 11 } else { 12 },
            tint,
            &tag,
            false,
        );
    }

    pub(super) fn draw_filter_bar(&self, c: &Canvas) {
        let l = self.layout;
        let count = self.filters.count();
        let mut label = tr("Filtres").to_owned();
        if count > 0 {
            label.push_str(&format!(" ({count})"));
        }
        let star = if self.only_favs { "★" } else { "☆" };
        for (i, title) in ["Tous", "Classique", "Audio", "Réactif", star, &label]
            .iter()
            .enumerate()
        {
            let (x, w) = l.filter_bounds(i);
            let active = match i {
                4 => self.only_favs,
                5 => self.filters.open || count > 0,
                _ => i == self.filter,
            };
            let ink = if active { BG } else { WHITE };
            c.rect(x, l.bar(), w, 36, 12, if active { MINT } else { 0x272d37 });
            let pad = if i == 5 { 20 } else { 0 };
            c.text(
                x,
                l.bar(),
                w - pad,
                36,
                if i == 4 { 17 } else { 14 },
                ink,
                title,
                true,
            );
            if i == 5 {
                c.text(x + w - 27, l.bar(), 20, 36, 16, ink, "⌄", true);
            }
        }
    }

    pub(super) fn filter_bar_click(&mut self, x: i32, y: i32) -> bool {
        let l = self.layout;
        if !(l.bar()..l.bar() + 36).contains(&y) {
            return false;
        }
        let Some(i) = (0..6).find(|&n| {
            let (left, w) = l.filter_bounds(n);
            (left..left + w).contains(&x)
        }) else {
            return false;
        };
        self.hover = -1;
        match i {
            5 => {
                self.filters.open = true;
                return true;
            }
            4 => self.only_favs = !self.only_favs,
            _ => self.filter = i,
        }
        self.page = 0;
        true
    }

    pub(super) fn draw_filter_overlay(&self, c: &Canvas, ids: &[usize]) {
        let l = self.layout;
        if !self.filters.open {
            let Ok(j) = usize::try_from(self.hover) else {
                return;
            };
            let Some(&id) = ids.get(self.page * l.count() + j) else {
                return;
            };
            let Some(row) = self.listing(id) else { return };
            let x = (212 + j as i32 % l.cols() * l.pitch()).min(212 + l.width() - 370);
            let y = l.grid() + j as i32 / l.cols() * 46 - 60;
            let variant = self.filters.variant(row);
            let source = row
                .origins
                .iter()
                .map(|&i| market::SOURCES[i])
                .chain(variant.variant_tag())
                .collect::<Vec<_>>()
                .join(" · ");
            c.rect(x, y, 365, 56, 10, 0x414f63);
            c.rect(x + 1, y + 1, 363, 54, 9, 0x111921);
            c.text(x + 12, y + 4, 341, 23, 14, WHITE, &variant.title, false);
            let (tag, tint) = listing_tag(row);
            c.text(
                x + 12,
                y + 27,
                341,
                23,
                12,
                tint,
                &format!("{tag}   /   {source}"),
                false,
            );
            return;
        }
        let (x, y) = l.filters_xy();
        c.rect(x, y, MENU_W, MENU_H, 14, 0x414f63);
        c.rect(x + 1, y + 1, MENU_W - 2, MENU_H - 2, 13, 0x161e29);
        for (i, title) in ["Entrée réactive", "Source", "Moteur"].iter().enumerate() {
            c.text(
                x + 18 + i as i32 * COL,
                y + 7,
                COL - 12,
                26,
                13,
                DIM,
                title,
                false,
            );
        }
        let f = &self.filters;
        let option = |col, row, label: &str, active, radio| {
            let left = x + 12 + col * COL;
            let top = y + 36 + row * ROW;
            if active {
                c.rect(left, top, COL - 6, ROW - 2, 7, 0x203b37);
            }
            let ink = if active { MINT } else { DIM };
            let radius = if radio { 7 } else { 3 };
            c.rect(left + 7, top + 6, 14, 14, radius, ink);
            c.rect(left + 8, top + 7, 12, 12, radius, 0x161e29);
            if active {
                c.rect(left + 10, top + 9, 8, 8, radius.min(4), MINT);
            }
            c.text(
                left + 29,
                top,
                COL - 36,
                ROW - 2,
                13,
                if active { MINT } else { WHITE },
                label,
                false,
            );
        };
        for (i, input) in INPUTS.into_iter().enumerate() {
            option(
                0,
                i as i32,
                input_style(input).1,
                f.inputs.contains(&input),
                false,
            );
        }
        for (i, source) in market::SOURCES.iter().skip(1).enumerate() {
            option(1, i as i32, source, f.sources.contains(&(i + 1)), false);
        }
        for (i, (label, engine)) in [
            ("Tous", None),
            ("Natif", Some(true)),
            ("Script", Some(false)),
        ]
        .into_iter()
        .enumerate()
        {
            option(2, i as i32, label, f.native == engine, true);
        }
        option(2, 4, "Nouveautés", f.new_only, false);
        c.rect(x + 14, y + 208, MENU_W - 28, 1, 0, 0x34404e);
        c.text(
            x + 12,
            y + 215,
            190,
            32,
            13,
            DIM,
            "Réinitialiser les filtres",
            false,
        );
        c.rect(x + MENU_W - 144, y + 215, 132, 32, 9, MINT);
        c.text(
            x + MENU_W - 144,
            y + 215,
            132,
            32,
            13,
            BG,
            "Fermer les filtres",
            true,
        );
    }

    pub(super) fn filter_menu_click(&mut self, x: i32, y: i32) {
        let (left, top) = self.layout.filters_xy();
        let (x, y) = (x - left, y - top);
        let f = &mut self.filters;
        if !(0..MENU_W).contains(&x)
            || !(0..MENU_H).contains(&y)
            || ((215..247).contains(&y) && (MENU_W - 144..MENU_W - 12).contains(&x))
        {
            f.open = false;
            return;
        }
        if (215..247).contains(&y) && (12..202).contains(&x) {
            *f = Filters {
                open: true,
                ..Default::default()
            };
        } else if (36..36 + (market::SOURCES.len() as i32 - 1) * ROW).contains(&y)
            && (12..12 + 3 * COL).contains(&x)
            && (x - 12) % COL < COL - 6
            && (y - 36) % ROW < ROW - 2
        {
            let row = ((y - 36) / ROW) as usize;
            match ((x - 12) / COL, row) {
                (0, _) if row < INPUTS.len() => toggle(&mut f.inputs, INPUTS[row]),
                (1, _) => toggle(&mut f.sources, row + 1),
                (2, 0) => f.native = None,
                (2, 1) => f.native = Some(true),
                (2, 2) => f.native = Some(false),
                (2, 4) => f.new_only = !f.new_only,
                _ => return,
            }
        } else {
            return;
        }
        self.page = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_combines_sources_inputs_and_engine_without_selecting_cards() {
        let p = Profile::default();
        let mut app = App::with_state(initial(p.clone()));
        app.layers.open = false;
        let l = app.layout;
        let (x, y) = l.filters_xy();
        app.page = 2;
        app.click(l.filter_bounds(5).0 + 8, l.bar() + 10, false);
        assert!(app.filters.open);
        assert_eq!(app.page, 2);
        app.click(x + 24, y + 46 + 2 * ROW, false); // Sensor
        app.click(x + 24, y + 46 + 3 * ROW, false); // Screen
        app.click(x + 24 + COL, y + 46, false); // Lightscript
        app.click(x + 24 + COL, y + 46 + 4 * ROW, false); // OpenRGB
        app.click(x + 24 + 2 * COL, y + 46 + ROW, false); // Native
        assert_eq!(app.page, 0);
        assert_eq!(app.filters.count(), 5);
        let ids = app.ids(&p);
        let rows: Vec<_> = ids.iter().map(|&id| app.listing(id).unwrap()).collect();
        assert!(rows.iter().any(|r| r.title == "Hardware Monitor"));
        assert!(rows.iter().any(|r| r.source == 5 && r.title == "Ambient"));
        assert!(rows
            .iter()
            .all(|r| r.native
                && matches!(r.triggers.as_slice(), [Trigger::Screen | Trigger::Sensor])));
        app.click(x + 25, y + 225, false);
        assert_eq!(app.filters.count(), 0);
        app.click(x + 24 + 2 * COL, y + 46 + 4 * ROW, false);
        assert_eq!(app.ids(&p), NEW_EFFECTS.collect::<Vec<_>>());
        app.click(220, l.grid() + 10, false);
        assert!(!app.filters.open);
        assert!(app.shared.lock().unwrap().p == p);
    }

    #[test]
    fn mixed_inputs_are_labeled_and_found_in_both_tabs() {
        let p = Profile::default();
        let mut app = App::with_state(initial(p.clone()));
        app.market.register_script(store::imports::Script {
            id: "user:test-mixed".into(),
            title: "Test Mixed".into(),
            preview: [[0; 3]; 87],
            html: "<script>engine.getAudioLevel(); function onCanvasTapped(){} // engine.sensors\n</script>".into(),
        });
        app.filters.native = Some(false);
        app.search_effects("Test Mixed");
        app.filter = 2;
        let ids = app.ids(&p);
        assert_eq!(ids.len(), 1);
        use_language("en");
        assert_eq!(app.effect_tag(ids[0]).0, "Mouse · Audio");
        app.filter = 3;
        assert_eq!(app.ids(&p), ids);
        app.filter = 1;
        assert!(app.ids(&p).is_empty());
    }

    #[test]
    fn menu_stays_clear_of_navigation_and_search() {
        for w in [1100, 1366, 1920, 3840] {
            for h in [720, 768, 900, 1080] {
                let l = Layout { w, h };
                let (x, y) = l.filters_xy();
                assert!(x >= 212 && x + MENU_W < l.panel());
                assert!(y > 55 && y + MENU_H < h - 94);
                assert!(y >= l.grid() || y + MENU_H < l.bar());
            }
        }
    }
}
