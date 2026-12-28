//! One geometry pass for drawing and hit testing, including paged pickers.
use super::*;

pub(in super::super) mod effects;
mod inspector;
mod interactive;
pub(in super::super) use interactive::reaction_card;

type Rect = (i32, i32, i32, i32);
const MUTED: u32 = 0x707c8c;
const CONTROL: u32 = 0x282f3a;
const ACTIVE: u32 = 0x1b3c35;
const WARNING: u32 = 0xffaa83;

struct Panel<'a> {
    app: &'a App,
    importing: bool,
    canvas: Option<&'a Canvas>,
    market: &'a market::Market,
    frames: Option<&'a inputs::LayerFrames>,
    point: Option<(i32, i32)>,
    hit: Option<Action>,
}

pub(in super::super) fn effect_name(id: &str) -> String {
    let mut name = id.replace('-', " ");
    if let Some(first) = name.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    name
}

fn blend_name(blend: Blend) -> &'static str {
    match blend {
        Blend::Normal => "Normal",
        Blend::Add => "Addition",
        Blend::Multiply => "Produit",
    }
}

fn mask<'a>(p: &Profile, layer: &'a Layer) -> (&'a str, bool) {
    match &layer.zone {
        Some(name) => (name, !p.scene.zones.named.contains_key(name)),
        None => (tr("Toutes les LED"), false),
    }
}

// A gradient with no explicit palette uses the same default as the compositor.
fn active_palette(layer: &Layer) -> Option<&Palette> {
    static DEFAULT: std::sync::OnceLock<Palette> = std::sync::OnceLock::new();
    layer.palette.as_ref().or_else(|| {
        matches!(layer.source, Source::Gradient).then(|| DEFAULT.get_or_init(Palette::default))
    })
}

// One texture, not a row of individual Slint nodes per stop.
fn ribbon(c: &Canvas, (x, y, w, h): Rect, palette: &Palette) {
    let pixels: Vec<_> = (0..w)
        .map(|column| tone(palette.at((column * 1000 / (w - 1)) as u16), 1.))
        .collect();
    c.bitmap(x, y, w, h, w, 1, &pixels);
}

pub(in super::super) fn sample(c: &Canvas, (x, y, w, h): Rect, effect: usize) {
    let pixels: [u32; 60] = std::array::from_fn(|i| {
        tone(
            EFFECTS[effect].at(1.25, i, (i % 15) as f32 / 14., (i / 15) as f32 / 3.),
            1.,
        )
    });
    c.bitmap(x, y, w, h, 15, 4, &pixels);
}

impl Panel<'_> {
    fn target(&mut self, (x, y, w, h): Rect, action: Action) {
        if self
            .point
            .is_some_and(|(a, b)| (x..x + w).contains(&a) && (y..y + h).contains(&b))
        {
            self.hit = Some(action);
        }
    }

    fn button(&mut self, rect: Rect, label: &str, action: Action, active: bool, enabled: bool) {
        if let Some(c) = self.canvas {
            let (x, y, w, h) = rect;
            let (fill, ink) = if !enabled {
                (0x1d232c, MUTED)
            } else if matches!(action, Action::Add | Action::Save) {
                (MINT, BG)
            } else if matches!(action, Action::Remove) {
                (0x35262e, 0xffb0a7)
            } else if active {
                (ACTIVE, MINT)
            } else {
                (CONTROL, WHITE)
            };
            c.rect(
                x,
                y,
                w,
                h,
                12,
                if active && enabled { 0x357765 } else { fill },
            );
            c.rect(x + 1, y + 1, w - 2, h - 2, 11, fill);
            c.text(
                x + 2,
                y,
                w - 4,
                h,
                if w < 40 { 19 } else { 13 },
                ink,
                label,
                true,
            );
        }
        if enabled {
            self.target(rect, action);
        }
    }

    fn header(&mut self, l: Layout, p: &Profile, editor: &Layers) {
        let y = l.bar();
        let right = 212 + l.width();
        let n = p.mix.layers.len();
        let i = editor.index(p);
        if editor.view != View::Stack {
            if editor.view == View::Effects {
                self.effect_header(l, editor);
            } else if editor.view == View::Zones {
                if let Some(c) = self.canvas {
                    c.label(215, y + 2, l.width() - 120, 19, WHITE, "Zone");
                }
            }
            if editor.view == View::Interactive
                && matches!(p.mix.layers[i].source, Source::Reactive(_))
            {
                let layer = &p.mix.layers[i];
                self.button(
                    (right - 96, y, 96, 36),
                    "Tester",
                    Action::TestReaction,
                    false,
                    layer.visible && layer.opacity > 0,
                );
            } else {
                self.button(
                    (right - 96, y, 96, 36),
                    "← Calques",
                    Action::Browse(View::Stack),
                    false,
                    true,
                );
            }
            return;
        }
        if let Some(c) = self.canvas {
            c.label(
                215,
                y + 2,
                l.width() - 374,
                19,
                WHITE,
                &format!("{}   {n}/{MAX_LAYERS}", tr("Calques")),
            );
        }
        self.button(
            (right - 365, y, 34, 36),
            "↑",
            Action::Move(i + 1),
            false,
            i + 1 < n,
        );
        self.button(
            (right - 326, y, 34, 36),
            "↓",
            Action::Move(i.saturating_sub(1)),
            false,
            i > 0,
        );
        self.button(
            (right - 284, y, 90, 36),
            "Dupliquer",
            Action::Copy,
            false,
            n < MAX_LAYERS,
        );
        self.button(
            (right - 188, y, 88, 36),
            "Supprimer",
            Action::Remove,
            false,
            n > 1,
        );
        self.button(
            (right - 94, y, 94, 36),
            &format!("+  {}", tr("Ajouter")),
            Action::Add,
            false,
            n < MAX_LAYERS,
        );
    }

    fn layer(&mut self, p: &Profile, rect: Rect, i: usize, active: bool) {
        let (x, y, w, h) = rect;
        self.target(rect, Action::Select(i));
        self.target((x, y, 44, h), Action::Show(i));
        let Some(c) = self.canvas else { return };
        let layer = &p.mix.layers[i];
        let live = layer.visible;
        let ink = if !live {
            MUTED
        } else if active {
            MINT
        } else {
            WHITE
        };
        c.rect(x, y, w, h, 14, if active { 0x387864 } else { PANEL });
        c.rect(
            x + 1,
            y + 1,
            w - 2,
            h - 2,
            13,
            if active { 0x1b3532 } else { PANEL },
        );
        c.text(x + 3, y, 39, h, 20, ink, if live { "◉" } else { "◌" }, true);
        let thumb = (x + 50, y + 11, 54, 22);
        let script = self.script(layer);
        let title = match &layer.source {
            Source::Base => tr("Effet actuel").to_owned(),
            Source::Solid(_) => tr("Couleur fixe").to_owned(),
            Source::Gradient => tr("Dégradé").to_owned(),
            Source::Native(id) => effect_name(id),
            Source::Script { id, .. } => {
                script.map_or(id.as_str(), |r| r.display_title()).to_owned()
            }
            Source::Reactive(_) | Source::Screen(_) => Interactive::from_source(&layer.source)
                .unwrap()
                .name()
                .into(),
        };
        match (&layer.source, active_palette(layer)) {
            (Source::Solid(color), _) => c.rect(x + 50, y + 11, 54, 22, 9, tone(*color, 1.)),
            (_, Some(palette)) => ribbon(c, thumb, palette),
            (Source::Script { .. }, _) => {
                let live = self
                    .frames
                    .and_then(|f| f.colors.get(i))
                    .and_then(Option::as_deref)
                    .and_then(|frame| frame.first_chunk::<87>());
                effects::script_sample(c, thumb, script, live);
            }
            (Source::Native(id), _) => {
                if let Some(index) = EFFECTS.iter().position(|e| e.id == id) {
                    sample(c, thumb, index);
                }
            }
            (Source::Reactive(_) | Source::Screen(_), _) => {
                interactive::sample(c, thumb, Interactive::from_source(&layer.source).unwrap())
            }
            (Source::Base, _) if p.mode == 0 => sample(c, thumb, p.effect),
            (Source::Base, _) if p.mode == 1 => c.rect(x + 50, y + 11, 54, 22, 9, p.fixed),
            _ => c.text(x + 50, y, 54, h, 20, ink, "◈", true),
        }
        let (zone, missing) = mask(p, layer);
        let meta = if live { DIM } else { MUTED };
        let error = self.layer_error(i, layer, script);
        let split = (w - 280) / 2;
        let line_h = if error.is_some() { h / 2 } else { h };
        let status = match &layer.source {
            Source::Script { id, instance, .. } => self
                .app
                .shared
                .lock()
                .unwrap()
                .layer_caches
                .iter()
                .find(|(k, key, _)| k == instance && key == id)
                .map(|(_, _, s)| *s),
            Source::Base => self.app.base_status(p),
            _ => None,
        };
        let pad = if let Some(s) = status {
            self.app.cache_badge(c, x + 114, y + (line_h - 24) / 2, s);
            25
        } else {
            0
        };
        c.text(
            x + 118 + pad,
            y,
            split - 5 - pad,
            line_h,
            15,
            ink,
            &title,
            false,
        );
        c.text(
            x + 118 + split,
            y,
            split - 6,
            line_h,
            13,
            if missing { WARNING } else { meta },
            &format!("{}  {zone}", if missing { "!" } else { "·" }),
            false,
        );
        if let Some(error) = error {
            c.text(
                x + 118,
                y + line_h,
                w - 280,
                line_h,
                12,
                WARNING,
                error,
                false,
            );
        }
        c.text(
            x + w - 158,
            y,
            90,
            h,
            13,
            meta,
            blend_name(layer.blend),
            true,
        );
        c.text(
            x + w - 65,
            y,
            58,
            h,
            14,
            ink,
            &format!("{} %", layer.opacity),
            true,
        );
    }

    fn list(&mut self, l: Layout, p: &Profile, editor: &Layers) {
        let layers = &p.mix.layers;
        let i = editor.index(p);
        let layer = &layers[i];
        let market = self.market;
        let choices = editor.picker.choices(market);
        let (len, columns) = match editor.view {
            View::Stack => (layers.len(), 1),
            View::Effects => (choices.clone().count(), l.cols() as usize),
            View::Interactive => return,
            View::Zones => (1 + p.scene.zones.named.len(), (l.width() / 260) as usize),
        };
        let per_page = Layers::rows(l) * columns;
        let pages = len.div_ceil(per_page).max(1);
        if len == 0 {
            if let Some(c) = self.canvas {
                c.text(
                    212,
                    l.bar() + 50,
                    l.width(),
                    44,
                    15,
                    DIM,
                    "Aucun effet trouvé",
                    true,
                );
            }
        }
        // The inspector must never act on an unseen layer after a resize.
        let page = if editor.view == View::Stack {
            (len - 1 - i) / per_page
        } else {
            editor.page.min(pages - 1)
        };
        let start = page * per_page;
        let mut choices = choices.skip(start);
        let pitch = (l.width() + 6) / columns as i32;
        for pos in start..len.min(start + per_page) {
            let x = 212 + ((pos - start) % columns) as i32 * pitch;
            let y = l.bar() + 50 + ((pos - start) / columns) as i32 * 50;
            let rect = (x, y, pitch - 6, 44);
            match editor.view {
                View::Interactive => unreachable!(),
                View::Stack => {
                    let index = len - 1 - pos;
                    self.layer(p, rect, index, index == i);
                }
                View::Effects => {
                    if let Some(choice) = choices.next() {
                        self.effect_card(rect, choice, &layer.source);
                    }
                }
                View::Zones => {
                    let zone = pos
                        .checked_sub(1)
                        .and_then(|n| p.scene.zones.named.iter().nth(n));
                    let name = zone.map(|(key, _)| key);
                    let active = name == layer.zone.as_ref();
                    let valid = name.is_none_or(|key| key.chars().count() <= 128);
                    let label = match zone {
                        None => tr("Toutes les LED").to_owned(),
                        Some((key, _)) if !valid => format!("{} · {key}", tr("Nom trop long")),
                        Some((key, members)) => format!("{key}   ·   {} LED", members.len()),
                    };
                    self.button(rect, &label, Action::Mask(name.cloned()), active, valid);
                }
            }
        }
        if editor.view == View::Effects {
            let y = l.h - 146;
            for (x, w, label, filter) in [
                (212, 90, "♫ Audio", Filter::Audio),
                (
                    212 + l.width() - 166,
                    166,
                    "Interaction/capteur",
                    Filter::Reactive,
                ),
            ] {
                let selected = editor.picker.filter == filter;
                self.button(
                    (x, y, w, 32),
                    label,
                    Action::Filter(if selected { Filter::All } else { filter }),
                    selected,
                    true,
                );
            }
        }
        if pages > 1 {
            let x = 212 + l.width() / 2;
            let y = l.h - 146;
            self.button(
                (x - 86, y, 36, 32),
                "‹",
                Action::Page(page.saturating_sub(1)),
                false,
                page > 0,
            );
            self.button(
                (x + 50, y, 36, 32),
                "›",
                Action::Page(page + 1),
                false,
                page + 1 < pages,
            );
            if let Some(c) = self.canvas {
                c.text(
                    x - 50,
                    y,
                    100,
                    32,
                    14,
                    DIM,
                    &format!("{} / {pages}", page + 1),
                    true,
                );
            }
        }
    }

    fn footer(&mut self, l: Layout, p: &Profile, editor: &Layers) {
        let x = 212;
        let right = x + l.width();
        let y = l.h - 104;
        let input = editor.input == Some(Field::Name);
        let issue = editor.issue(p);
        let count = editor.selection.len();
        let entry = (x + 12, y + 38, l.width() - 242, 35);
        if let Some(c) = self.canvas {
            c.rect(x, y, l.width(), 84, 17, PANEL);
            let hint = if self.importing {
                tr("Vérification et test hors ligne en cours…").to_owned()
            } else if let Some(error) = &editor.import_error {
                tr(error).to_owned()
            } else if let Some(problem) = issue {
                format!("{count} LED   ·   {}", tr(problem))
            } else if count > 0 {
                format!(
                    "{count} LED   ·   {}",
                    tr("Ctrl + geste : ajouter ou retirer")
                )
            } else {
                tr("Sélectionnez les LED dans l’aperçu · Ctrl pour en ajouter").into()
            };
            c.text(
                x + 14,
                y + 3,
                l.width() - 168,
                30,
                13,
                if issue.is_some() || editor.import_error.is_some() {
                    WARNING
                } else if count > 0 {
                    MINT
                } else {
                    DIM
                },
                &hint,
                false,
            );
            let (a, b, w, h) = entry;
            c.rect(a, b, w, h, 9, if input { MINT } else { 0x343b47 });
            c.rect(a + 1, b + 1, w - 2, h - 2, 8, 0x10151c);
            let label = if input {
                let first = editor
                    .name
                    .chars()
                    .count()
                    .saturating_sub((w / 10) as usize);
                format!("{}│", editor.name.chars().skip(first).collect::<String>())
            } else if editor.name.is_empty() {
                tr("Nom de la zone").to_owned()
            } else {
                editor.name.clone()
            };
            c.text(
                a + 10,
                b,
                w - 20,
                h,
                14,
                if input || !editor.name.is_empty() {
                    WHITE
                } else {
                    DIM
                },
                &label,
                false,
            );
        }
        self.target(entry, Action::Input(Field::Name));
        self.button(
            (right - 148, y + 5, 136, 28),
            "Gérer les zones",
            Action::Manage,
            false,
            true,
        );
        self.button(
            (right - 222, y + 38, 132, 35),
            "Créer et affecter",
            Action::Save,
            false,
            count > 0 && !editor.name.trim().is_empty() && issue.is_none(),
        );
        self.button(
            (right - 84, y + 38, 72, 35),
            "Effacer",
            Action::Clear,
            false,
            count > 0 || !editor.name.is_empty(),
        );
    }
}

impl Layers {
    pub(super) fn controls(
        &self,
        app: &App,
        p: &Profile,
        frames: Option<&inputs::LayerFrames>,
        canvas: Option<&Canvas>,
        point: Option<(i32, i32)>,
    ) -> Option<Action> {
        let layout = app.layout;
        let mut panel = Panel {
            app,
            importing: app.importing.is_some(),
            market: &app.market,
            frames,
            canvas,
            point,
            hit: None,
        };
        panel.header(layout, p, self);
        if self.view == View::Interactive {
            panel.interactive(app, p, self);
        } else {
            panel.list(layout, p, self);
            panel.footer(layout, p, self);
        }
        if !app.layer_settings {
            panel.inspector(layout, p, self);
        }
        panel.hit
    }
}
