use super::*;
use automation::FnAction;

struct Split {
    title: Option<&'static str>,
    parts: &'static [(FnAction, &'static str)],
}

const EFFECT: Split = Split {
    title: Some("Effet"),
    parts: &[
        (FnAction::Previous, "Précédent"),
        (FnAction::Next, "Suivant"),
    ],
};
const BRIGHTNESS: Split = Split {
    title: Some("Luminosité"),
    parts: &[(FnAction::Dimmer, "−"), (FnAction::Brighter, "+")],
};
const GROUPS: [Split; 5] = [
    EFFECT,
    BRIGHTNESS,
    Split {
        title: Some("Vitesse"),
        parts: &[(FnAction::Slower, "−"), (FnAction::Faster, "+")],
    },
    Split {
        title: Some("Couleur"),
        parts: &[(FnAction::ColorBack, "−"), (FnAction::ColorForward, "+")],
    },
    Split {
        title: None,
        parts: &[
            (FnAction::Left, "Gauche"),
            (FnAction::Reverse, "Inverser"),
            (FnAction::Right, "Droite"),
        ],
    },
];

fn slot_for(action: &FnAction) -> usize {
    automation::rgb_shortcuts()
        .find(|row| &row.0 == action)
        .unwrap()
        .2
}

fn single_actions(hid: bool) -> impl Iterator<Item = FnAction> {
    use FnAction::*;
    [Radial, Horizontal, Vertical, Solid, Off]
        .into_iter()
        .chain(hid.then_some(ResetLight))
        .chain(hid.then_some(Disabled))
}

fn modifiers() -> [&'static str; 4] {
    [
        "Ctrl",
        "Alt",
        tr("Maj"),
        if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Win"
        },
    ]
}

fn key_name(code: u8) -> String {
    match code {
        33 => "PgUp".into(),
        34 => "PgDn".into(),
        37 => "←".into(),
        38 => "↑".into(),
        39 => "→".into(),
        40 => "↓".into(),
        189 => "−".into(),
        187 => "=".into(),
        112..=123 => format!("F{}", code - 111),
        0 => "…".into(),
        _ => char::from(code).to_string(),
    }
}

fn chord(key: Hotkey) -> String {
    if key.key == 0 && key.modifiers == 0 {
        return tr("Désactivé").into();
    }
    let mut parts = Vec::new();
    for (i, label) in modifiers().into_iter().enumerate() {
        if key.modifiers & (1 << i) != 0 {
            parts.push(label);
        }
    }
    let name = key_name(key.key);
    parts.push(&name);
    parts.join(" + ")
}

impl Panel<'_> {
    pub(super) fn shortcuts(&mut self) {
        let a = self.a;
        let e = self.editor;
        let width = ((self.right - 212) * 44 / 100).min(524);
        let x = 212 + width + 14;
        let w = self.right - x;
        if let Some(c) = self.c {
            c.rect(212, 122, width, 426, 16, PANEL);
            let height = if e.view == ShortcutView::Hid {
                466
            } else {
                426
            };
            c.rect(x, 122, w, height, 16, PANEL);
        }
        let pitch = (w - 24) / 3;
        for (i, (view, label)) in [
            (ShortcutView::Global, "Studio"),
            (ShortcutView::Rgb, "RGB · Tout clavier"),
            (ShortcutView::Hid, "Fn / HID · X51"),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                (x + 15 + i as i32 * pitch, 131, pitch - 6, 32),
                label,
                Command::Shortcuts(view),
                selected(e.view == view),
            );
        }
        if e.view != ShortcutView::Global {
            self.rgb_rows(width);
        }
        if e.view == ShortcutView::Hid {
            self.hid_bindings(x + 16, w - 32);
            return;
        }
        let key = e.draft.unwrap_or(a.config.shortcut(e.slot));
        let error = &a.shortcut_errors[e.slot];
        if let Some(c) = self.c {
            let label = if e.view == ShortcutView::Rgb || e.slot >= a.config.shortcuts.len() {
                automation::rgb_shortcuts()
                    .find(|row| row.2 == e.slot)
                    .unwrap()
                    .0
                    .label()
            } else {
                automation::shortcut_label(e.slot)
            };
            c.label(
                x + 17,
                163,
                w - 34,
                15,
                MINT,
                &format!("{}   ·   {}", label, chord(key)),
            );
        }
        if e.view == ShortcutView::Global {
            for (slot, &binding) in a.config.shortcuts[..6].iter().enumerate() {
                let y = 134 + slot as i32 * 58;
                if slot == slot_for(&FnAction::Next) {
                    self.split_control((222, y - 3, width - 20, 52), &EFFECT);
                    continue;
                }
                let active = slot == e.slot;
                self.button(
                    (222, y - 3, width - 20, 52),
                    "",
                    Command::Slot(slot),
                    selected(active),
                );
                if let Some(c) = self.c {
                    let conflict = !a.shortcut_errors[slot].is_empty();
                    c.text(
                        237,
                        y + 1,
                        width - 50,
                        24,
                        15,
                        if active { MINT } else { WHITE },
                        automation::shortcut_label(slot),
                        false,
                    );
                    let label = if conflict {
                        format!("!   {}", chord(binding))
                    } else {
                        chord(binding)
                    };
                    c.text(
                        237,
                        y + 23,
                        width - 50,
                        21,
                        13,
                        if conflict { WARN } else { DIM },
                        &label,
                        false,
                    );
                }
            }
            self.split_control((222, 479, width - 20, 56), &BRIGHTNESS);
        }
        let left = x + 16;
        let inner = w - 32;
        let pitch = (inner + 6) / 4;
        for (i, label) in modifiers().into_iter().enumerate() {
            let mask = 1 << i;
            self.button(
                (left + i as i32 * pitch, 197, pitch - 6, 36),
                label,
                Command::Edit(Hotkey {
                    modifiers: key.modifiers ^ mask,
                    ..key
                }),
                selected(key.modifiers & mask != 0),
            );
        }
        for (row, codes) in [
            (112..=123),
            (b'0'..=b'9'),
            (b'A'..=b'I'),
            (b'J'..=b'R'),
            (b'S'..=b'Z'),
        ]
        .into_iter()
        .enumerate()
        {
            let n = codes.len() as i32;
            for (i, code) in codes.enumerate() {
                let i = i as i32;
                let from = i * (inner + 4) / n;
                let to = (i + 1) * (inner + 4) / n;
                self.button(
                    (left + from, 249 + row as i32 * 34, to - from - 4, 30),
                    // Keep key legends literal (e.g. the layout label L translates to W).
                    &format!("{}\u{200b}", key_name(code)),
                    Command::Edit(Hotkey { key: code, ..key }),
                    selected(key.key == code),
                );
            }
        }
        for (i, code) in [33, 34, 37, 38, 40, 39, 189, 187].into_iter().enumerate() {
            let pitch = (inner + 4) / 8;
            self.button(
                (left + i as i32 * pitch, 419, pitch - 4, 30),
                &key_name(code),
                Command::Edit(Hotkey { key: code, ..key }),
                selected(key.key == code),
            );
        }
        let valid = key.key != 0 && key.modifiers & (1 | 2 | 8) != 0;
        if let Some(c) = self.c {
            let required = format!("Ctrl / Alt / {}   +   {}", modifiers()[3], tr("Touche"));
            let (msg, ink) = if !error.is_empty() && e.draft.is_none() {
                (error.as_str(), WARN)
            } else {
                (required.as_str(), if valid { DIM } else { WHITE })
            };
            c.text(left, 448, inner, 31, 14, ink, msg, false);
        }
        let half = (inner - 8) / 2;
        self.button(
            (left, 489, half, 38),
            "Effacer",
            Command::Run(Action::Shortcut(e.slot, Hotkey::default())),
            if a.config.shortcut(e.slot).key == 0 && e.draft.is_none() {
                Disabled
            } else {
                Plain
            },
        );
        self.button(
            (left + half + 8, 489, half, 38),
            "Appliquer",
            Command::Run(Action::Shortcut(e.slot, key)),
            if valid { Primary } else { Disabled },
        );
    }

    // Compute paint and hit bounds together, including any remainder pixels.
    fn split_control(&mut self, (x, y, w, h): Rect, group: &Split) {
        let hid = self.editor.view == ShortcutView::Hid;
        let id = self.editor.slot as u8 + 1;
        let count = group.parts.len() as i32;
        for (i, (action, label)) in group.parts.iter().enumerate() {
            let i = i as i32;
            let left = x + i * w / count;
            let right = x + (i + 1) * w / count;
            let slot = slot_for(action);
            let (cmd, active) = if hid {
                let active = self.a.config.fn_action(id) == *action;
                (Command::Run(Action::X51(id, action.clone())), active)
            } else {
                (Command::Slot(slot), self.editor.slot == slot)
            };
            self.target((left, y, right - left, h), cmd);
            if let Some(c) = self.c {
                let fill = if active { ACTIVE } else { CONTROL };
                let ink = if active { MINT } else { WHITE };
                c.rect(left, y, right - left, h, 11, fill);
                if i > 0 {
                    c.rect(left, y, 12, h, 0, fill);
                    c.rect(left - 1, y, 2, h, 0, PANEL);
                }
                if i + 1 < count {
                    c.rect(right - 12, y, 12, h, 0, fill);
                }
                let inset = if group.title.is_some() { 55 } else { 0 };
                let side = right - left - inset;
                let sx = if i == 0 { left } else { left + inset };
                let size = if matches!(*label, "−" | "+") {
                    20
                } else {
                    14
                };
                if hid {
                    c.text(sx, y, side, h, size, ink, label, true);
                } else {
                    c.text(sx, y + h / 2 - 24, side, 26, size, ink, label, true);
                    let color = if self.a.shortcut_errors[slot].is_empty() {
                        DIM
                    } else {
                        WARN
                    };
                    c.text(
                        sx,
                        y + h / 2,
                        side,
                        21,
                        13,
                        color,
                        &chord(self.a.config.shortcut(slot)),
                        true,
                    );
                }
            }
        }
        if let (Some(c), Some(title)) = (self.c, group.title) {
            let mid = x + w / 2;
            c.rect(mid - 55, y + (h - 24) / 2, 110, 24, 9, PANEL);
            c.text(mid - 54, y, 108, h, 14, WHITE, title, true);
        }
    }

    fn rgb_rows(&mut self, width: i32) {
        let hid = self.editor.view == ShortcutView::Hid;
        let pitch = (width - 14) / 2;
        if !hid {
            for (row, group) in GROUPS.iter().enumerate() {
                self.split_control((222, 132 + row as i32 * 51, width - 20, 48), group);
            }
        }
        // Physical keys stay in wire order, independent of the action grid.
        let keys = automation::RGB
            .into_iter()
            .chain([(FnAction::ResetLight, "Del", 0)]);
        let actions = single_actions(false).map(|action| {
            let slot = slot_for(&action);
            (action, "", slot)
        });
        let rows = hid
            .then_some(keys)
            .into_iter()
            .flatten()
            .chain((!hid).then_some(actions).into_iter().flatten());
        for (i, (action, key, slot)) in rows.enumerate() {
            let id = (i + 1) as u8;
            let x = 222 + (i % 2) as i32 * pitch;
            let row = i / 2 + if hid { 0 } else { GROUPS.len() };
            let cell_width = if !hid && action == FnAction::Off {
                width - 20
            } else {
                pitch - 6
            };
            let y = 132 + row as i32 * 51;
            let target = if hid { i } else { slot };
            let active = self.editor.slot == target;
            self.button(
                (x, y, cell_width, 48),
                "",
                Command::Slot(target),
                selected(active),
            );
            if let Some(c) = self.c {
                let (title, value) = if hid {
                    (
                        format!("0x{id:02X}   ·   Fn + {key}"),
                        match self.a.config.fn_action(id) {
                            automation::FnAction::Preset(key) => preset_index(self.market, &key)
                                .map(|index| preset_name(self.market, index))
                                .unwrap_or_else(|| tr("Effet indisponible").into()),
                            automation::FnAction::SavedProfile(name) => format!("◈ {name}"),
                            action => action.label().to_owned(),
                        },
                    )
                } else {
                    (
                        action.label().to_owned(),
                        chord(self.a.config.shortcut(slot)),
                    )
                };
                let conflict = !hid && !self.a.shortcut_errors[slot].is_empty();
                c.text(
                    x + 12,
                    y + 3,
                    pitch - 30,
                    24,
                    15,
                    if active { MINT } else { WHITE },
                    &title,
                    false,
                );
                c.text(
                    x + 12,
                    y + 25,
                    pitch - 30,
                    23,
                    13,
                    if conflict { WARN } else { DIM },
                    &value,
                    false,
                );
            }
        }
    }

    fn hid_bindings(&mut self, x: i32, w: i32) {
        let id = self.editor.slot as u8 + 1;
        let current = self.a.config.fn_action(id);
        let Some(default) = automation::x51_default(id) else {
            return;
        };
        if (10..=14).contains(&id) {
            self.button(
                (x, 165, w, 32),
                "Choisir un preset…",
                Command::ChoosePreset(id),
                if matches!(
                    current,
                    automation::FnAction::Preset(_) | automation::FnAction::SavedProfile(_)
                ) {
                    Selected
                } else {
                    Primary
                },
            );
        } else if let Some(c) = self.c {
            c.label(
                x,
                164,
                w,
                14,
                DIM,
                "Appuie sur Fn + touche ou sélectionne un ID à gauche.",
            );
        }
        let half = (w - 8) / 2;
        for (row, group) in GROUPS.iter().enumerate() {
            self.split_control((x, 202 + row as i32 * 37, w, 32), group);
        }
        for (i, action) in single_actions(true).enumerate() {
            let row = i / 2 + GROUPS.len();
            let style = selected(action == current);
            self.button(
                (
                    x + (i % 2) as i32 * (half + 8),
                    202 + row as i32 * 37,
                    if action == FnAction::Disabled {
                        w
                    } else {
                        half
                    },
                    32,
                ),
                action.label(),
                Command::Run(Action::X51(id, action)),
                style,
            );
        }
        self.button(
            (x, 539, w, 36),
            "Rétablir cette touche",
            Command::Run(Action::X51(id, default.clone())),
            if current == default { Disabled } else { Plain },
        );
    }
}
