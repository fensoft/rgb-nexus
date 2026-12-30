use super::super::market::{Market, PAGE};
use super::*;
const DOWNLOAD_X: i32 = 640;
const DOWNLOAD_WIDTH: i32 = 210;
const SOURCE_WIDTH: i32 = 868 / market::SOURCES.len() as i32;

// Keep installed at filter 3 for existing callers.
const FILTERS: [(usize, &str, i32, i32); 5] = [
    (0, "Tous", 566, 67),
    (1, "Audio", 639, 73),
    (2, "Visuel", 718, 76),
    (4, "Interaction/capteur", 800, 169),
    (3, "Installés", 975, 101),
];
impl Market {
    pub(super) fn draw(&self, c: &Canvas, profile: &Profile) {
        let hits = self.matches();
        c.rect(
            215,
            79,
            228,
            40,
            12,
            if self.editing { MINT } else { 0x353c47 },
        );
        c.rect(216, 80, 226, 38, 12, PANEL);
        c.button(450, 81, 105, self.lightscripts.label(), false);
        let query = if self.editing {
            format!("{}│", self.query)
        } else if self.query.is_empty() {
            "Rechercher".into()
        } else {
            self.query.clone()
        };
        c.label(
            228,
            83,
            180,
            15,
            if self.editing { WHITE } else { DIM },
            &query,
        );
        if !self.query.is_empty() {
            c.label(415, 83, 28, 17, WHITE, "×");
        }
        for (i, label, x, w) in FILTERS {
            c.button(x, 81, w, label, self.filter == i);
        }
        for (i, name) in market::SOURCES.iter().enumerate() {
            c.button(
                215 + i as i32 * SOURCE_WIDTH,
                129,
                SOURCE_WIDTH - 6,
                name,
                self.source == i,
            );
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
            if self.source == 0 || self.source == market::plugins::SOURCE {
                c.label(217, 267, 840, 15, DIM, "Dossier des plugins WASM");
                c.label(
                    217,
                    298,
                    840,
                    15,
                    WHITE,
                    &market::plugins::root().display().to_string(),
                );
            }
        }
        for (i, r) in hits.iter().skip(self.page * PAGE).take(PAGE).enumerate() {
            let y = 176 + i as i32 * 61;
            let playing = profile.mode == 2 && r.installed_as(&profile.script);
            c.rect(215, y, 861, 56, 14, if playing { 0x19362f } else { PANEL });
            let (accent, kind) = match r.category {
                market::Category::Audio => (TINT[3], "♫  Audio"),
                market::Category::Visual => (TINT[4], "Visuel"),
                market::Category::Reactive => (TINT[5], "Interaction/capteur"),
            };
            c.rect(228, y + 12, 4, 32, 5, accent);
            c.label(247, y + 1, 388, 17, WHITE, self.display(r).display_title());
            let lic = if r.license == "NOASSERTION" {
                tr("licence non précisée")
            } else {
                &r.license
            };
            c.text(
                247,
                y + 28,
                384,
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
            c.text(634, y + 12, 140, 32, 13, accent, kind, true);
            if !r.url.is_empty() {
                c.button(778, y + 10, 124, "Source  ↗", false);
            }
            let drop_in = r.plugin.as_ref().is_some_and(|p| p.drop_in());
            if r.missing_api().is_some() {
                c.text(916, y + 10, 145, 36, 14, DIM, "Non compatible", true);
            } else if r.local.is_some() {
                c.button(
                    916,
                    y + 10,
                    145,
                    if drop_in {
                        "Désactiver"
                    } else {
                        "Désinstaller"
                    },
                    true,
                );
            } else {
                let busy = self
                    .pending
                    .as_ref()
                    .is_some_and(|job| job.current == r.key);
                if self.pending.is_some() && !busy {
                    c.text(916, y + 10, 145, 36, 14, DIM, "Installer", true);
                    continue;
                }
                c.button(
                    916,
                    y + 10,
                    145,
                    if busy {
                        "Test en cours…"
                    } else if drop_in {
                        "Activer"
                    } else if r.reason.is_empty() {
                        "Installer"
                    } else {
                        "Réessayer"
                    },
                    false,
                );
            }
        }
        let available = hits.iter().filter(|r| r.downloadable()).count();
        let running = self.pending.is_some();
        let bulk = running && self.batch.is_some();
        let cancelling = bulk && self.batch.as_ref().is_some_and(|b| b.cancelled);
        let label = if cancelling {
            tr("Annulation…").to_string()
        } else if bulk {
            tr("Annuler").to_string()
        } else {
            format!("{} ({available})", tr("Tout télécharger"))
        };
        if cancelling || (!bulk && (running || available == 0)) {
            c.rect(DOWNLOAD_X, 614, DOWNLOAD_WIDTH, 36, 13, PANEL);
            c.text(DOWNLOAD_X, 614, DOWNLOAD_WIDTH, 36, 15, DIM, &label, true);
        } else {
            c.button(DOWNLOAD_X, 614, DOWNLOAD_WIDTH, &label, !bulk);
        }
        let status = if let Some(batch) = &self.batch {
            let state = if running {
                tr("Téléchargement")
            } else if batch.cancelled {
                tr("Annulé")
            } else {
                tr("Terminé")
            };
            format!(
                "{state}  {} / {}   ·   {} {}",
                batch.done,
                batch.total,
                batch.failed,
                tr("échecs")
            )
        } else if running {
            tr("Vérification et test hors ligne en cours…").to_string()
        } else if let Some((label, n)) = self.lightscripts.status().filter(|_| self.source <= 1) {
            format!("{} · {n}", tr(label))
        } else {
            format!(
                "{} {}   /   {}     ·     {} {}",
                hits.len(),
                tr("résultats"),
                self.marketplace_rows().count(),
                self.marketplace_rows()
                    .filter(|r| r.local.is_some())
                    .count(),
                tr("installés")
            )
        };
        c.label(216, 617, 246, 14, DIM, &status);
        c.rect(
            471,
            623,
            18,
            18,
            4,
            if self.show_unsupported { MINT } else { DIM },
        );
        c.rect(473, 625, 14, 14, 3, PANEL);
        if self.show_unsupported {
            c.rect(476, 628, 8, 8, 2, MINT);
        }
        c.label(496, 616, 140, 14, WHITE, "Non compatible");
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
        if (614..650).contains(&y) && (DOWNLOAD_X..DOWNLOAD_X + DOWNLOAD_WIDTH).contains(&x) {
            self.editing = false;
            if self.pending.is_some() {
                self.cancel_downloads();
            } else {
                self.download_all();
            }
            return None;
        }
        if self.pending.is_none() {
            self.batch = None;
        }
        self.editing = (215..443).contains(&x) && (79..120).contains(&y);
        if (450..555).contains(&x) && (81..117).contains(&y) {
            self.lightscripts.start();
            return None;
        }
        if self.editing && x >= 409 {
            self.query.clear();
            self.page = 0;
        }
        if let Some((filter, _, _, _)) = FILTERS
            .into_iter()
            .find(|&(_, _, left, w)| (81..117).contains(&y) && (left..left + w).contains(&x))
        {
            self.filter = filter;
            self.page = 0;
        }
        if (614..650).contains(&y) && (466..636).contains(&x) {
            self.show_unsupported = !self.show_unsupported;
            self.page = 0;
        }
        if (129..165).contains(&y)
            && (215..215 + SOURCE_WIDTH * market::SOURCES.len() as i32).contains(&x)
        {
            self.source = ((x - 215) / SOURCE_WIDTH) as usize;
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
                crate::platform::open_url(&self.display(row).url);
            }
        }
        None
    }
}

#[test]
fn unsupported_checkbox_controls_results_and_resets_paging() {
    let mut m = Market::new();
    m.query = "Akemi".into();
    assert!(m.matches().is_empty());
    m.page = 3;
    m.click(525, 630);
    assert_eq!(m.page, 0);
    assert!(m
        .matches()
        .iter()
        .any(|r| r.title == "Akemi" && !r.downloadable()));
    m.click(525, 630);
    assert!(m.matches().is_empty());
}

#[test]
fn marketplace_category_buttons_select_their_drawn_filter() {
    let mut market = Market::new();
    for (index, _, x, w) in FILTERS {
        market.page = 3;
        market.click(x + w / 2, 99);
        assert_eq!((market.filter, market.page), (index, 0));
    }
}
