use super::*;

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
        let width = ((self.right - 212) * 38 / 100).min(454);
        let x = 212 + width + 14;
        let w = self.right - x;
        let key = e.draft.unwrap_or(a.config.shortcuts[e.slot]);
        let error = &a.shortcut_errors[e.slot];
        if let Some(c) = self.c {
            c.rect(212, 184, width, 426, 16, PANEL);
            c.rect(x, 184, w, 426, 16, PANEL);
            c.label(x + 17, 191, w - 34, 18, WHITE, "Raccourcis globaux");
            c.label(
                x + 17,
                220,
                w - 34,
                15,
                MINT,
                &format!(
                    "{}   ·   {}",
                    automation::shortcut_label(e.slot),
                    chord(key)
                ),
            );
        }
        for (slot, &binding) in a.config.shortcuts.iter().enumerate() {
            let y = 193 + slot as i32 * 51;
            let active = slot == e.slot;
            self.button(
                (222, y, width - 20, 46),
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
        let left = x + 16;
        let inner = w - 32;
        let pitch = (inner + 6) / 4;
        for (i, label) in modifiers().into_iter().enumerate() {
            let mask = 1 << i;
            self.button(
                (left + i as i32 * pitch, 259, pitch - 6, 36),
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
                    (left + from, 320 + row as i32 * 38, to - from - 4, 33),
                    &key_name(code),
                    Command::Edit(Hotkey { key: code, ..key }),
                    selected(key.key == code),
                );
            }
        }
        let valid = key.key != 0 && key.modifiers & (1 | 2 | 8) != 0;
        if let Some(c) = self.c {
            let required = format!("Ctrl / Alt / {}   +   {}", modifiers()[3], tr("Touche"));
            let (msg, ink) = if !error.is_empty() && e.draft.is_none() {
                (error.as_str(), WARN)
            } else {
                (required.as_str(), if valid { DIM } else { WHITE })
            };
            c.text(left, 510, inner, 31, 14, ink, msg, false);
        }
        let half = (inner - 8) / 2;
        self.button(
            (left, 551, half, 38),
            "Effacer",
            Command::Run(Action::Shortcut(e.slot, Hotkey::default())),
            if a.config.shortcuts[e.slot].key == 0 && e.draft.is_none() {
                Disabled
            } else {
                Plain
            },
        );
        self.button(
            (left + half + 8, 551, half, 38),
            "Appliquer",
            Command::Run(Action::Shortcut(e.slot, key)),
            if valid { Primary } else { Disabled },
        );
    }
}
