//! Session access is independent of the selected layer and its saved settings.
use super::*;

// The 9×5 samples supply colors, not image pixels. Keep one scalable SVG per
// reaction instead of rebuilding 45 Slint nodes on every preview tick.
fn keyboard_sample(kind: Reaction) -> slint::Image {
    use std::{cell::RefCell, collections::HashMap, fmt::Write};
    thread_local! {
        static SAMPLES: RefCell<HashMap<Reaction, slint::Image>> = RefCell::new(HashMap::new());
    }
    SAMPLES.with_borrow_mut(|cache| {
        cache.entry(kind).or_insert_with(|| {
            let mut svg = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" width="90" height="50" viewBox="0 0 90 50">"#);
            for (i, led) in inputs::reactive::preview(kind).into_iter().enumerate() {
                let color = tone(led, 1.);
                write!(svg, r##"<rect x="{}" y="{}" width="8" height="8" rx="2" fill="#{color:06x}"/>"##,
                    i % 9 * 10 + 1, i / 9 * 10 + 1).unwrap();
            }
            svg.push_str("</svg>");
            slint::Image::load_from_svg_data(svg.as_bytes()).expect("keyboard preview SVG")
        }).clone()
    })
}

// A static illustration, never a keyboard history or a captured desktop image.
pub(super) fn sample(c: &Canvas, (x, y, w, h): Rect, source: Interactive) {
    let pixels: [u32; 45] = match source {
        Interactive::Keyboard(kind) => return c.image_asset(x, y, w, h, keyboard_sample(kind)),
        Interactive::Screen => std::array::from_fn(|i| match (i % 9, i / 9) {
            (0..=4, 0..=1) => 0x6bbaff,
            (_, 0..=1) => 0x8e6bec,
            (0..=4, _) => 0xffbf69,
            _ => 0xff757a,
        }),
    };
    c.bitmap(x, y, w, h, 9, 5, &pixels);
}

// Each family fits without scrolling. Keep the same pitch across families.
pub(in super::super::super) fn reaction_card(layout: Layout, index: usize, auto: bool) -> Rect {
    let columns = ((layout.width() + 6) / 170).clamp(3, 5);
    let rows = (GROUPS[0].1.len() as i32 + i32::from(auto) + columns - 1) / columns;
    let top = layout.bar() + 166;
    let pitch = (layout.width() + 6) / columns;
    let available = layout.h - top;
    let footer = if available - 116 >= rows * 39 {
        116
    } else {
        16
    };
    let step = ((available - footer) / rows).min(55);
    (
        212 + index as i32 % columns * pitch,
        top + index as i32 / columns * step,
        pitch - 6,
        step - 5,
    )
}

impl Panel<'_> {
    pub(super) fn screen_summary(&self, x: i32, screen: &Screen) {
        let Some(c) = self.canvas else { return };
        let [left, top, width, height] = screen.region.map(i32::from);
        c.rect(x, 259, 84, 48, 6, 0x384554);
        c.rect(x + 2, 261, 80, 44, 4, BG);
        let a = x + 2 + left * 80 / 100;
        let b = 261 + top * 44 / 100;
        let w = (width * 80 / 100).max(1);
        let h = (height * 44 / 100).max(1);
        c.rect(a, b, w, h, 0, MINT);
        if screen.edges && w > 4 && h > 4 {
            c.rect(a + 2, b + 2, w - 4, h - 4, 0, BG);
        }
        c.text(
            x + 96,
            258,
            134,
            24,
            14,
            WHITE,
            &format!("{width} × {height} %"),
            false,
        );
        c.text(
            x + 96,
            282,
            134,
            24,
            13,
            DIM,
            &format!("{} {}", screen.fps, tr("im/s")),
            false,
        );
    }

    pub(super) fn interactive(&mut self, app: &App, p: &Profile, editor: &Layers) {
        let l = app.layout;
        let (x, y, w) = (212, l.bar(), l.width());
        let i = editor.index(p);
        let layer = &p.mix.layers[i];
        let Some(kind) = Interactive::from_source(&layer.source) else {
            return;
        };
        let auto = !p.is_manual() && matches!(kind, Interactive::Keyboard(_));
        let none = auto && !layer.visible;
        let (enabled, action) = match kind {
            Interactive::Keyboard(_) => (app.keyboard_enabled, Action::KeyboardAccess),
            Interactive::Screen => (app.screen_enabled, Action::ScreenAccess),
        };
        if let Some(c) = self.canvas {
            c.label(x + 3, y + 2, w - 330, 19, WHITE, kind.family());
            c.rect(x, y + 46, w, 67, 15, PANEL);
            c.text(
                x + 14,
                y + 49,
                176,
                31,
                15,
                WHITE,
                if none { "Aucune" } else { kind.name() },
                false,
            );
            if let Some(error) = self.layer_error(i, layer, None).filter(|_| !none) {
                c.text(x + 192, y + 49, w - 204, 31, 13, WARNING, error, false);
            } else if !none && matches!(kind, Interactive::Keyboard(_)) {
                let ready = layer.visible && layer.opacity > 0;
                c.text(
                    x + 192,
                    y + 49,
                    w - 204,
                    31,
                    13,
                    if ready { MINT } else { WARNING },
                    if !layer.visible {
                        "Activer le calque"
                    } else if layer.opacity == 0 {
                        "0 %"
                    } else {
                        "Clique sur l’aperçu pour tester."
                    },
                    false,
                );
            }
            if !auto {
                let ink = if enabled { MINT } else { DIM };
                c.rect(x + w - 323, y + 6, 8, 8, 8, ink);
                c.text(
                    x + w - 307,
                    y,
                    90,
                    20,
                    14,
                    ink,
                    if enabled { "Activé" } else { "Désactivé" },
                    false,
                );
                c.text(
                    x + w - 323,
                    y + 19,
                    106,
                    17,
                    12,
                    DIM,
                    "Cette session",
                    false,
                );
            }
            c.text(
                x + 14,
                y + 77,
                w - 28,
                27,
                13,
                DIM,
                if none {
                    "Aucun effet de frappe"
                } else if matches!(kind, Interactive::Keyboard(_)) {
                    "Toutes les applications, même Studio réduit. Aucun texte enregistré."
                } else {
                    "Couleurs traitées localement. Aucune image enregistrée."
                },
                false,
            );
        }
        if !auto {
            self.button(
                (x + w - 212, y, 108, 36),
                if enabled { "Désactiver" } else { "Activer" },
                action,
                !enabled,
                true,
            );
        }
        if let Source::Screen(screen) = &layer.source {
            self.screen(app, screen);
            if y + 282 + 12 <= l.h - 104 {
                self.footer(l, p, editor);
            }
        } else if let Interactive::Keyboard(current) = kind {
            let group = editor
                .reaction_group
                .unwrap_or_else(|| reaction_group(current));
            let range = GROUPS[group].1.clone();
            let search = &app.search;
            let searching = auto && !search.typing.trim().is_empty();
            let start = search.page * search::TYPING_PAGE;
            let count = if searching {
                let pages = search.typing_pages();
                if let Some(c) = self.canvas {
                    let label = if search.reactions.is_empty() {
                        tr("Aucun effet trouvé").to_owned()
                    } else {
                        format!(
                            "{} · {}     {}/{}",
                            tr("Rechercher"),
                            search.reactions.len(),
                            search.page + 1,
                            pages
                        )
                    };
                    c.label(x + 4, y + 122, w - 116, 14, DIM, &label);
                }
                if pages > 1 {
                    self.button(
                        (x + w - 94, y + 121, 42, 34),
                        "‹",
                        Action::SearchPage(-1),
                        false,
                        true,
                    );
                    self.button(
                        (x + w - 42, y + 121, 42, 34),
                        "›",
                        Action::SearchPage(1),
                        false,
                        true,
                    );
                }
                search
                    .reactions
                    .len()
                    .saturating_sub(start)
                    .min(search::TYPING_PAGE)
            } else {
                let pitch = (w + 6) / GROUPS.len() as i32;
                for (n, (label, _)) in GROUPS.iter().enumerate() {
                    self.button(
                        (x + n as i32 * pitch, y + 121, pitch - 6, 34),
                        label,
                        Action::ReactionGroup(n),
                        n == group,
                        true,
                    );
                }
                range.len() + usize::from(auto)
            };
            for n in 0..count {
                let reaction = if searching {
                    search.reactions[start + n]
                } else if auto && n == 0 {
                    None
                } else {
                    Some(Reaction::ALL[range.start + n - usize::from(auto)])
                };
                let rect = reaction_card(l, n, auto);
                let Some(reaction) = reaction else {
                    self.button(rect, "Aucune", Action::NoReaction, none, true);
                    continue;
                };
                let effect = Interactive::Keyboard(reaction);
                self.target(rect, Action::Effect(Choice::Interactive(effect)));
                if let Some(c) = self.canvas {
                    let (a, b, width, h) = rect;
                    let on = !none && effect == kind;
                    c.rect(a, b, width, h, 11, if on { 0x3f8f7b } else { PANEL });
                    c.rect(
                        a + 1,
                        b + 1,
                        width - 2,
                        h - 2,
                        10,
                        if on { ACTIVE } else { PANEL },
                    );
                    let height = (h - 10).min(28);
                    sample(c, (a + 7, b + (h - height) / 2, 42, height), effect);
                    c.text(
                        a + 58,
                        b,
                        width - 63,
                        h,
                        14,
                        if on { MINT } else { WHITE },
                        effect.name(),
                        false,
                    );
                }
            }
            let (_, bottom, _, height) = reaction_card(l, count.saturating_sub(1), auto);
            if p.is_manual() && bottom + height + 10 <= l.h - 104 {
                self.footer(l, p, editor);
            }
        }
    }

    fn screen(&mut self, app: &App, screen: &Screen) {
        let l = app.layout;
        let (x, y, w) = (212, l.bar(), l.width());
        let right = x + w;
        let displays = &app.screen_list;
        let current = displays.iter().position(|(id, _)| id == &screen.display);
        // An unplugged display must not silently redirect capture to another one.
        let n = displays.len().max(1);
        let can_change = !displays.is_empty() && (current.is_none() || n > 1);
        let prev = current.map_or(0, |i| (i + n - 1) % n);
        let next = current.map_or(0, |i| (i + 1) % n);
        self.button(
            (x, y + 126, 34, 34),
            "‹",
            Action::Monitor(prev),
            false,
            can_change,
        );
        self.button(
            (right - 382, y + 126, 34, 34),
            "›",
            Action::Monitor(next),
            false,
            can_change,
        );
        if let Some(c) = self.canvas {
            let (title, ink) = match current {
                Some(i) => (displays[i].1.as_str(), WHITE),
                None if screen.display.is_empty() => ("Écran principal", WHITE),
                None => ("Écran absent", WARNING),
            };
            c.text(x + 39, y + 126, w - 426, 34, 14, ink, title, true);
            c.rect(x, y + 170, w, 112, 15, PANEL);
        }
        self.button(
            (right - 342, y + 126, 101, 34),
            "Actualiser",
            Action::RefreshScreens,
            false,
            true,
        );
        for (dx, label, edges) in [(228, "Surface", false), (111, "Bordures", true)] {
            self.button(
                (right - dx, y + 126, 111, 34),
                label,
                Action::Edges(edges),
                screen.edges == edges,
                true,
            );
        }
        let pitch = w / 3;
        for (i, &value) in screen.region.iter().enumerate() {
            self.track(
                x + 16 + (i / 2) as i32 * pitch,
                y + 208 + (i % 2) as i32 * 55,
                pitch - 32,
                Slider::Region(i),
                value.into(),
            );
        }
        let last = x + 16 + 2 * pitch;
        self.track(last, y + 208, pitch - 32, Slider::Fps, screen.fps.into());
        self.track(
            last,
            y + 263,
            pitch - 32,
            Slider::Smoothing,
            screen.smoothing.into(),
        );
    }
}
