use super::super::market::{Market, PAGE};
use super::*;
impl Market {
    pub(super) unsafe fn draw(&self, c: &Canvas, profile: &Profile) {
        let hits = self.matches();
        c.rect(
            215,
            79,
            340,
            40,
            12,
            if self.editing { MINT } else { 0x353c47 },
        );
        c.rect(216, 80, 338, 38, 12, PANEL);
        let query = if self.editing {
            format!("{}│", self.query)
        } else if self.query.is_empty() {
            "Rechercher un effet ou un dépôt".into()
        } else {
            self.query.clone()
        };
        c.label(
            228,
            83,
            283,
            15,
            if self.editing { WHITE } else { DIM },
            &query,
        );
        if !self.query.is_empty() {
            c.label(526, 83, 28, 17, WHITE, "×");
        }
        for (i, label) in ["Tous", "Audio", "Sans audio", "Installés"]
            .iter()
            .enumerate()
        {
            c.button(574 + i as i32 * 127, 81, 119, label, self.filter == i);
        }
        for (i, name) in market::SOURCES.iter().enumerate() {
            c.button(215 + i as i32 * 124, 129, 117, name, self.source == i);
        }
        if hits.is_empty() {
            c.label(
                217,
                222,
                840,
                19,
                WHITE,
                "Aucun résultat. Essaie un autre nom ou change de filtre.",
            );
        }
        for (i, r) in hits.iter().skip(self.page * PAGE).take(PAGE).enumerate() {
            let y = 176 + i as i32 * 61;
            let playing = profile.mode == 2 && r.local.as_deref() == Some(&profile.script);
            c.rect(215, y, 861, 56, 14, if playing { 0x19362f } else { PANEL });
            let accent = if r.audio { 0xc6a0ff } else { 0x78ceff };
            c.rect(228, y + 12, 4, 32, 5, accent);
            c.label(247, y + 1, 388, 17, WHITE, &self.display(r).title);
            let lic = if r.license == "NOASSERTION" {
                tr("licence non précisée")
            } else {
                &r.license
            };
            c.text(
                247,
                y + 28,
                405,
                23,
                13,
                DIM,
                &if let Some(reason) = r.missing_api() {
                    tr(reason).into()
                } else if r.reason.is_empty() {
                    if r.origins.len() > 1 {
                        r.origins
                            .iter()
                            .map(|&s| market::SOURCES[s])
                            .collect::<Vec<_>>()
                            .join("   ·   ")
                    } else {
                        format!("{}   ·   {}", r.repo, lic)
                    }
                } else {
                    r.reason.clone()
                },
                false,
            );
            c.label(
                660,
                y + 12,
                110,
                14,
                accent,
                if r.audio { "♫  Audio" } else { "Sans audio" },
            );
            if !r.url.is_empty() {
                c.button(778, y + 10, 124, "Source  ↗", false);
            }
            if r.missing_api().is_some() {
                c.text(916, y + 10, 145, 36, 14, DIM, "Non compatible", true);
            } else if r.local.is_some() {
                c.button(916, y + 10, 145, "Désinstaller", true);
            } else {
                let busy = self.pending.as_ref().is_some_and(|(key, _)| key == &r.key);
                c.button(
                    916,
                    y + 10,
                    145,
                    if busy {
                        "Test en cours…"
                    } else if r.reason.is_empty() {
                        "Installer"
                    } else {
                        "Réessayer"
                    },
                    false,
                );
            }
        }
        let status = if self.pending.is_some() {
            tr("Vérification et test hors ligne en cours…").to_string()
        } else {
            format!(
                "{} {}   /   {}     ·     {} {}",
                hits.len(),
                tr("résultats"),
                self.rows.len(),
                self.rows.iter().filter(|r| r.local.is_some()).count(),
                tr("installés")
            )
        };
        c.label(216, 617, 615, 14, DIM, &status);
        c.button(870, 614, 46, "‹", false);
        c.button(1030, 614, 46, "›", false);
        c.text(
            920,
            615,
            106,
            32,
            16,
            DIM,
            &format!("{}  /  {}", self.page + 1, hits.len().div_ceil(PAGE).max(1)),
            true,
        );
    }
    pub(super) fn click(&mut self, x: i32, y: i32) -> Option<String> {
        self.editing = (215..555).contains(&x) && (79..120).contains(&y);
        if self.editing && x >= 516 {
            self.query.clear();
            self.page = 0;
        }
        if (81..117).contains(&y) && (574..1082).contains(&x) {
            self.filter = ((x - 574) / 127) as usize;
            self.page = 0;
        }
        if (129..165).contains(&y) && (215..1083).contains(&x) {
            self.source = ((x - 215) / 124) as usize;
            self.page = 0;
        }
        if (614..650).contains(&y) {
            match x {
                870..=916 => self.turn(-1),
                1030..=1076 => self.turn(1),
                _ => {}
            }
        }
        if (176..603).contains(&y) && (10..46).contains(&((y - 176) % 61)) {
            let hits = self.matches();
            let row = hits.get(self.page * PAGE + ((y - 176) / 61) as usize)?;
            if (916..1061).contains(&x) {
                if row.missing_api().is_some() {
                    return None;
                }
                if row.local.is_none() {
                    self.install(row.key.clone());
                    return None;
                }
                let name = row.local.clone()?;
                return self.uninstall(name);
            }
            if (778..902).contains(&x) && self.display(row).url.starts_with("https://") {
                let url = self.display(row).url.clone();
                thread::spawn(move || unsafe {
                    ShellExecuteW(
                        null_mut(),
                        wide("open").as_ptr(),
                        wide(&url).as_ptr(),
                        null(),
                        null(),
                        SW_SHOWNORMAL,
                    );
                });
            }
        }
        None
    }
}
