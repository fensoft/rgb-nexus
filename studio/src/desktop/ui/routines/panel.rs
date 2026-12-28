//! One layout pass for both painting and pointer hit testing.
use super::*;
mod schedule;
mod shortcuts;

const CONTROL: u32 = 0x282f3a;
const ACTIVE: u32 = 0x1b3c35;
const WARN: u32 = 0xffaa83;
const MUTED: u32 = 0x758191;
type Rect = (i32, i32, i32, i32);

enum Style {
    Plain,
    Selected,
    Primary,
    Danger,
    Disabled,
}
use Style::*;

fn selected(on: bool) -> Style {
    if on {
        Selected
    } else {
        Plain
    }
}

fn profile(name: &str) -> String {
    if name.is_empty() {
        tr("Par défaut").into()
    } else {
        // Avoid translating user names that happen to match a UI label.
        format!("{name}\u{200b}")
    }
}

struct Panel<'a> {
    c: Option<&'a Canvas>,
    editor: &'a Editor,
    a: &'a Automation,
    market: &'a market::Market,
    right: i32,
    bottom: i32,
    point: Option<(i32, i32)>,
    hit: Option<Command>,
}

impl Panel<'_> {
    fn target(&mut self, (x, y, w, h): Rect, cmd: Command) {
        if self
            .point
            .is_some_and(|(a, b)| (x..x + w).contains(&a) && (y..y + h).contains(&b))
        {
            self.hit = Some(cmd);
        }
    }

    fn button(&mut self, rect: Rect, label: &str, cmd: Command, style: Style) {
        if !matches!(style, Disabled) {
            self.target(rect, cmd);
        }
        let Some(c) = self.c else { return };
        let (x, y, w, h) = rect;
        let (fill, ink) = match style {
            Disabled => (0x1e242d, MUTED),
            Plain => (CONTROL, WHITE),
            Selected => (ACTIVE, MINT),
            Primary => (MINT, BG),
            Danger => (0x392730, 0xffaba2),
        };
        if matches!(style, Selected) {
            c.rect(x, y, w, h, 11, 0x357765);
            c.rect(x + 1, y + 1, w - 2, h - 2, 10, fill);
        } else {
            c.rect(x, y, w, h, 11, fill);
        }
        if !label.is_empty() {
            c.text(
                x + 2,
                y,
                w - 4,
                h,
                if matches!(label, "‹" | "›") {
                    20
                } else {
                    14
                },
                ink,
                label,
                true,
            );
        }
    }

    fn field(&mut self, rect: Rect, field: Field, fallback: &str) {
        self.target(rect, Command::Focus(field));
        let Some(c) = self.c else { return };
        let (x, y, w, h) = rect;
        let e = self.editor;
        let focused = e.focus == Some(field);
        let number = !matches!(field, Field::App | Field::Name);
        c.rect(x, y, w, h, 11, if focused { MINT } else { 0x394251 });
        c.rect(x + 1, y + 1, w - 2, h - 2, 10, BG);
        let (value, ink) = if focused {
            let skip = e
                .text
                .chars()
                .count()
                .saturating_sub(((w - 24) / 9) as usize);
            (
                format!("{}│", e.text.chars().skip(skip).collect::<String>()),
                WHITE,
            )
        } else if number {
            (fallback.to_owned(), MINT)
        } else if e.text.is_empty() {
            (fallback.to_owned(), DIM)
        } else {
            (format!("{}\u{200b}", e.text), WHITE)
        };
        c.text(x + 10, y, w - 20, h, 15, ink, &value, number);
    }

    fn header(&mut self) {
        let tabs = [
            (Tab::Profiles, "Profils"),
            (Tab::Apps, "Applications"),
            (Tab::Schedule, "Jour / nuit"),
            (Tab::Startup, "Démarrage"),
            (Tab::Shortcuts, "Raccourcis"),
        ];
        let w = self.right - 212;
        let pitch = (w + 8) / 5;
        for (i, (tab, text)) in tabs.into_iter().enumerate() {
            let x = 212 + pitch * i as i32;
            let width = if i == 4 { self.right - x } else { pitch - 8 };
            self.button(
                (x, 76, width, 36),
                text,
                Command::Tab(tab),
                selected(self.editor.tab == tab),
            );
        }
        let a = self.a;
        if let Some(c) = self.c {
            let hint = if let Some(field) = self.editor.focus {
                let range = match field {
                    Field::Day | Field::Night => "00:00 – 23:59    ·    ".into(),
                    Field::Level => "1 – 99%    ·    ".into(),
                    Field::Dim => {
                        let off = a.config.idle.off_minutes;
                        format!("0 – {} min    ·    ", if off == 0 { 1440 } else { off - 1 })
                    }
                    Field::Off => match a.config.idle.dim_minutes {
                        0 => "0 – 1440 min    ·    ".into(),
                        1440 => "0 min    ·    ".into(),
                        dim => format!("0 / {} – 1440 min    ·    ", dim + 1),
                    },
                    _ => String::new(),
                };
                format!("{range}{}", tr("Entrée : valider · Échap : annuler"))
            } else {
                String::new()
            };
            let split = if hint.is_empty() { w - 12 } else { w / 2 };
            c.text(
                218,
                self.bottom - 32,
                split,
                32,
                14,
                WARN,
                &a.message,
                false,
            );
            if !hint.is_empty() {
                c.text(
                    218 + split,
                    self.bottom - 32,
                    w - split - 12,
                    32,
                    14,
                    DIM,
                    &hint,
                    true,
                );
            }
        }
    }

    fn profile_bar(&mut self, w: i32) {
        let a = self.a;
        if let Some(c) = self.c {
            c.rect(212, 122, w, 52, 15, PANEL);
            c.rect(231, 144, 9, 9, 5, if a.manual { WARN } else { MINT });
            let status = if a.status.is_empty() {
                profile(a.current.as_deref().unwrap_or(""))
            } else {
                a.status.clone()
            };
            c.label(251, 132, w - 370, 16, WHITE, &status);
        }
        self.button(
            (self.right - 312, 130, 145, 36),
            "Par défaut",
            Command::Run(Action::Use(String::new())),
            selected(a.manual && a.current.is_none()),
        );
        self.button(
            (self.right - 159, 130, 145, 36),
            "Automatique",
            Command::Run(Action::Auto),
            selected(!a.manual),
        );
    }

    fn library(&mut self, layout: Layout, level: i32) {
        let e = self.editor;
        let a = self.a;
        let cfg = &a.config;
        let apps = e.tab == Tab::Apps;
        let (count, limit) = if apps {
            (cfg.apps.len(), 64)
        } else {
            (cfg.profiles.len(), 32)
        };
        let per = rows(layout, e.tab);
        let pages = count.div_ceil(per).max(1);
        let page = e.page.min(pages - 1);
        let r = self.right - 16;
        let w = self.right - 212;
        if !apps {
            self.profile_bar(w);
        }
        let top = library_top(e.tab);
        let list = top + 120;
        if let Some(c) = self.c {
            c.rect(212, top, w, 108, 16, PANEL);
            let title = if apps {
                format!(
                    "{}   ·   {count}/{limit}",
                    tr("Application au premier plan")
                )
            } else {
                format!(
                    "{}   ·   {level}%    ·    {count}/{limit}",
                    tr("Enregistrer l’éclairage actuel")
                )
            };
            c.label(
                230,
                top + 7,
                w - if apps { 450 } else { 205 },
                17,
                WHITE,
                &title,
            );
            c.text(
                r - 117,
                top + 7,
                81,
                32,
                14,
                DIM,
                &format!("{} / {pages}", page + 1),
                true,
            );
        }
        for (x, label, dst) in [
            (r - 151, "‹", (page + pages - 1) % pages),
            (r - 34, "›", (page + 1) % pages),
        ] {
            self.button(
                (x, top + 7, 34, 32),
                label,
                Command::Page(dst),
                if pages > 1 { Plain } else { Disabled },
            );
        }
        let value = e.text.trim();
        let existing = if apps {
            cfg.apps.contains_key(&value.to_lowercase())
        } else {
            cfg.profiles.contains_key(value)
        };
        if apps {
            let hint = if cfg!(target_os = "macos") {
                "Identifiant de paquet macOS"
            } else {
                "Nom exact du programme (.exe)"
            };
            self.button(
                (r - 402, top + 7, 229, 32),
                "Dernière application",
                Command::LastApp,
                if a.last_app.is_empty() {
                    Disabled
                } else {
                    Plain
                },
            );
            let split = 228 + (w - 204) / 2;
            self.field((228, top + 48, split - 238, 38), Field::App, hint);
            self.selector(
                (split, top + 48, r - 162 - split, 38),
                None,
                Some(&e.target),
            );
        } else {
            self.field((228, top + 48, r - 390, 38), Field::Name, "Nom du profil");
        }
        let label = if existing {
            "Remplacer"
        } else if apps {
            "Associer"
        } else {
            "Enregistrer"
        };
        let enabled = !value.is_empty() && (existing || count < limit);
        self.button(
            (r - 150, top + 48, 150, 38),
            label,
            Command::Submit,
            if enabled { Primary } else { Disabled },
        );

        if count == 0 {
            if let Some(c) = self.c {
                let h = self.bottom - list - 38;
                let mid = list + h / 2;
                c.rect(212, list, w, h, 16, PANEL);
                c.text(
                    212,
                    mid - 53,
                    w,
                    48,
                    35,
                    MINT,
                    if apps { "▣" } else { "◈" },
                    true,
                );
                c.text(
                    212,
                    mid,
                    w,
                    32,
                    16,
                    DIM,
                    if apps {
                        "Aucune association"
                    } else {
                        "Aucun profil enregistré"
                    },
                    true,
                );
            }
        }
        let from = page * per;
        if apps {
            for (i, (id, name)) in cfg.apps.iter().skip(from).take(per).enumerate() {
                let y = list + i as i32 * 60;
                if let Some(c) = self.c {
                    c.rect(212, y, w, 54, 13, PANEL);
                    c.label(
                        231,
                        y + 11,
                        (w - 184) / 2,
                        15,
                        WHITE,
                        &format!("{id}\u{200b}"),
                    );
                    c.label(
                        231 + (w - 184) / 2,
                        y + 11,
                        (w - 184) / 2,
                        15,
                        MINT,
                        &format!("→   {}", profile(name)),
                    );
                }
                self.button(
                    (r - 108, y + 9, 108, 36),
                    "Retirer",
                    Command::Run(Action::Unbind(id.clone())),
                    Danger,
                );
            }
        } else {
            for (i, (name, look)) in cfg.profiles.iter().skip(from).take(per).enumerate() {
                let y = list + i as i32 * 60;
                let active = a.current.as_ref() == Some(name);
                if let Some(c) = self.c {
                    c.rect(212, y, w, 54, 13, if active { ACTIVE } else { PANEL });
                    c.text(
                        221,
                        y,
                        41,
                        54,
                        20,
                        if active { MINT } else { DIM },
                        "◈",
                        true,
                    );
                    c.text(270, y + 4, w - 442, 24, 16, WHITE, &profile(name), false);
                    c.text(
                        270,
                        y + 28,
                        w - 442,
                        21,
                        13,
                        DIM,
                        &format!("{}   ·   {}%", look.title(), look.active.level),
                        false,
                    );
                }
                self.button(
                    (r - 340, y + 9, 108, 36),
                    "Utiliser",
                    Command::Run(Action::Use(name.clone())),
                    selected(active),
                );
                self.button(
                    (r - 224, y + 9, 108, 36),
                    "Remplacer",
                    Command::Confirm(Action::Save(name.clone())),
                    Plain,
                );
                self.button(
                    (r - 108, y + 9, 108, 36),
                    "Supprimer",
                    Command::Confirm(Action::Delete(name.clone())),
                    Danger,
                );
            }
        }
        if let Some(action) = &e.prompt {
            let (question, name) = match action {
                Action::Delete(name) => ("Supprimer le profil ?", name),
                Action::Save(name) => ("Remplacer le profil ?", name),
                _ => return,
            };
            // Block every control behind the confirmation, including the tabs.
            self.hit = None;
            if let Some(c) = self.c {
                c.rect(212, 184, w, 108, 16, 0x29232a);
                c.label(230, 192, w - 36, 17, WARN, question);
                c.label(230, 235, w - 365, 16, WHITE, &profile(name));
            }
            self.button((r - 308, 232, 150, 38), "Annuler", Command::Cancel, Plain);
            self.button(
                (r - 150, 232, 150, 38),
                "Confirmer",
                Command::Accept,
                Danger,
            );
        }
    }

    fn startup(&mut self) {
        let a = self.a;
        let cfg = &a.config;
        let w = self.right - 212;
        if let Some(c) = self.c {
            c.rect(212, 122, w, 420, 16, PANEL);
        }
        for (i, (label, on, action)) in [
            (
                "Lancer à l’ouverture de session",
                a.login,
                Action::Login(!a.login),
            ),
            (
                "Démarrer en arrière-plan",
                cfg.hidden,
                Action::Hidden(!cfg.hidden),
            ),
            (
                "Masquer à la fermeture",
                cfg.close_to_tray,
                Action::CloseToTray(!cfg.close_to_tray),
            ),
            (
                "Masquer à la réduction",
                cfg.minimize_to_tray,
                Action::MinimizeToTray(!cfg.minimize_to_tray),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 154 + i as i32 * 81;
            let locked = i < 2 && a.managed;
            if let Some(c) = self.c {
                c.label(
                    241,
                    y + 15,
                    w - 180,
                    17,
                    if locked { MUTED } else { WHITE },
                    label,
                );
                c.rect(240, y + 70, w - 56, 1, 0, CONTROL);
                let x = self.right - 100;
                c.rect(
                    x,
                    y + 15,
                    66,
                    32,
                    16,
                    if locked {
                        CONTROL
                    } else if on {
                        MINT
                    } else {
                        0x404c5c
                    },
                );
                c.rect(
                    x + if on { 38 } else { 4 },
                    y + 19,
                    24,
                    24,
                    12,
                    if locked {
                        MUTED
                    } else if on {
                        BG
                    } else {
                        WHITE
                    },
                );
            }
            if !locked {
                self.target((228, y, w - 32, 62), Command::Run(action));
            }
        }
        if let Some(c) = self.c {
            if a.managed {
                c.label(
                    241,
                    492,
                    w - 58,
                    15,
                    WARN,
                    "Géré par une autre installation",
                );
            }
        }
    }
}

impl App {
    pub(super) fn routine_controls(
        &self,
        c: Option<&Canvas>,
        point: Option<(i32, i32)>,
        level: i32,
    ) -> Option<Command> {
        let mut panel = Panel {
            c,
            point,
            editor: &self.routines,
            a: &self.automation,
            market: &self.market,
            right: self.layout.w - 22,
            bottom: self.layout.h - 65,
            hit: None,
        };
        panel.header();
        match self.routines.tab {
            Tab::Profiles | Tab::Apps => panel.library(self.layout, level),
            Tab::Schedule => panel.schedule(),
            Tab::Startup => panel.startup(),
            Tab::Shortcuts => panel.shortcuts(),
        }
        panel.hit
    }
}
