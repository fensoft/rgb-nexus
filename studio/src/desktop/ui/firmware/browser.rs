use super::*;
use catalog::{Model, PROVIDERS};

const PER_PAGE: usize = 10;
const FILTERS: [&str; 4] = ["Tous les modèles", "LampArray", "OEM", "Sauvegarde seule"];

#[derive(Default)]
pub(super) struct Browser {
    provider: usize,
    filter: usize,
    query: String,
    page: usize,
}

impl Browser {
    pub(super) fn provider(&self) -> &'static catalog::Provider {
        &PROVIDERS[self.provider]
    }
    fn filter_top() -> i32 {
        285 + 45 * (PROVIDERS.len() as i32 - 1)
    }
    fn rows(&self) -> Vec<&'static Model> {
        (PROVIDERS[self.provider].models)()
            .iter()
            .filter(|m| {
                let visible = match self.filter {
                    1 => m.release.is_some(),
                    2 => m.oem.is_some(),
                    3 => m.release.is_none() && m.oem.is_none(),
                    _ => true,
                };
                visible && m.matches(&self.query)
            })
            .collect()
    }

    fn turn(&mut self, step: i32) {
        let count = self.rows().len().div_ceil(PER_PAGE).max(1);
        self.page = (self.page as i32 + step).rem_euclid(count as i32) as usize;
    }

    fn input(&mut self, ch: char) {
        use slint::platform::Key as K;
        if ch == char::from(K::Backspace) {
            self.query.pop();
        } else if ch == char::from(K::PageDown) || ch == char::from(K::RightArrow) {
            return self.turn(1);
        } else if ch == char::from(K::PageUp) || ch == char::from(K::LeftArrow) {
            return self.turn(-1);
        } else if (ch.is_ascii_alphanumeric() || " -:".contains(ch)) && self.query.len() < 40 {
            self.query.push(ch);
        } else {
            return;
        }
        self.page = 0;
    }

    fn row(i: usize, w: i32) -> (i32, i32, i32) {
        let width = (w - 466) / 2;
        (
            430 + (i % 2) as i32 * (width + 10),
            161 + (i / 2) as i32 * 83,
            width,
        )
    }

    pub(super) fn draw(&self, c: &Canvas, w: i32) {
        c.button(215, 82, 140, "‹  Sorties", false);
        c.label(375, 84, 250, 20, WHITE, "Firmware");
        c.rect(215, 145, 200, 420, 15, PANEL);
        c.label(231, 156, 165, 14, DIM, "Programmateur");
        for (i, p) in PROVIDERS.iter().enumerate() {
            c.button(227, 195 + 45 * i as i32, 176, p.name, i == self.provider);
        }
        c.label(231, Self::filter_top() - 40, 166, 14, DIM, "Disponibilité");
        for (i, label) in FILTERS.iter().enumerate() {
            c.button(
                227,
                Self::filter_top() + i as i32 * 52,
                176,
                label,
                i == self.filter,
            );
        }
        c.rect(585, 82, w - 611, 36, 12, 0x242b34);
        c.label(
            600,
            84,
            w - 670,
            15,
            if self.query.is_empty() { DIM } else { WHITE },
            if self.query.is_empty() {
                "Tape un modèle ou un identifiant USB…"
            } else {
                &self.query
            },
        );
        if !self.query.is_empty() {
            c.button(w - 67, 82, 40, "×", false);
        }
        let rows = self.rows();
        if rows.is_empty() {
            c.label(456, 185, w - 482, 17, DIM, "Aucun résultat");
        }
        for (i, m) in rows
            .iter()
            .skip(self.page * PER_PAGE)
            .take(PER_PAGE)
            .enumerate()
        {
            let (x, y, width) = Self::row(i, w);
            c.rect(x, y, width, 72, 13, PANEL);
            c.label(x + 13, y + 6, width - 42, 16, WHITE, &m.name);
            c.label(
                x + 13,
                y + 34,
                108,
                13,
                DIM,
                &format!("{:04X}:{:04X}", m.spec.vendor_id, m.spec.product_id),
            );
            let tag = match (m.release, m.oem) {
                (Some(_), Some(_)) => "LampArray + OEM",
                (Some(_), None) => "LampArray",
                (None, Some(_)) => "OEM",
                _ => "Sauvegarde seule",
            };
            c.label(
                x + 121,
                y + 34,
                width - 135,
                13,
                if m.boot.is_some() { MINT } else { DIM },
                tag,
            );
            c.text(x + width - 36, y + 7, 30, 30, 20, DIM, "›", true);
        }
        c.label(
            220,
            593,
            200,
            15,
            DIM,
            &format!("{}  ·  {}", PROVIDERS[self.provider].name, rows.len()),
        );
        c.label(
            430,
            593,
            w - 650,
            14,
            DIM,
            "Vérifie le modèle : plusieurs claviers partagent le même ID USB.",
        );
        let pages = rows.len().div_ceil(PER_PAGE);
        if pages > 1 {
            c.button(w - 183, 592, 42, "‹", false);
            c.text(
                w - 141,
                592,
                72,
                36,
                15,
                WHITE,
                &format!("{} / {}", self.page + 1, pages),
                true,
            );
            c.button(w - 69, 592, 42, "›", false);
        }
    }

    pub(super) fn click(&mut self, x: i32, y: i32, w: i32) -> Option<&'static Model> {
        for i in 0..PROVIDERS.len() {
            if hit(x, y, 227, 195 + 45 * i as i32, 176) {
                *self = Self {
                    provider: i,
                    ..Default::default()
                };
                return None;
            }
        }
        for i in 0..FILTERS.len() {
            if hit(x, y, 227, Self::filter_top() + i as i32 * 52, 176) {
                self.filter = i;
                self.page = 0;
                return None;
            }
        }
        if hit(x, y, w - 67, 82, 40) {
            self.query.clear();
            self.page = 0;
        } else if hit(x, y, w - 183, 592, 42) {
            self.turn(-1);
        } else if hit(x, y, w - 69, 592, 42) {
            self.turn(1);
        } else {
            for (i, m) in self
                .rows()
                .into_iter()
                .skip(self.page * PER_PAGE)
                .take(PER_PAGE)
                .enumerate()
            {
                let (l, t, width) = Self::row(i, w);
                if (l..l + width).contains(&x) && (t..t + 72).contains(&y) {
                    return Some(m);
                }
            }
        }
        None
    }
}

impl Manager {
    pub(in crate::desktop::ui) fn key(&mut self, ch: char) {
        if ch == char::from(slint::platform::Key::Escape) {
            self.dismiss();
        } else if self.model.is_none() {
            self.browser.input(ch);
        }
    }
    pub(in crate::desktop::ui) fn scroll(&mut self, step: i32) {
        if self.model.is_none() {
            self.browser.turn(step);
        }
    }
}

#[test]
fn firmware_filter_search_and_paging() {
    let mut b = Browser::default();
    assert_eq!(b.click(450, 178, 1100).unwrap().id, "zuoya-x51");
    b.turn(-1);
    assert_eq!(b.page, 6);
    for ch in "x77".chars() {
        b.input(ch);
    }
    assert_eq!(b.page, 0);
    assert_eq!(b.rows().len(), 2);
    b.click(1045, 95, 1100);
    b.click(267, 354, 1100);
    assert_eq!(b.rows().len(), 8);
    for (id, pid, rev, leds) in [
        ("apayado-k61", 0x013b, 0x2001, 61),
        ("zero-x51", 0x001a, 0x3061, 87),
    ] {
        let m = b.rows().into_iter().find(|m| m.id == id).unwrap();
        assert_eq!(m.usb(), (0x258a, pid));
        assert_eq!(m.revision, Some(rev));
        assert_eq!(m.app(), 28 * 1024);
        assert!(m.boot.is_some());
        let release = m.release.unwrap();
        assert!(release.mono);
        assert_eq!(release.leds, leds);
    }
    b.click(265, 405, 1100);
    assert_eq!(b.rows().len(), 2);
    assert_eq!(b.click(800, 180, 1100).unwrap().id, "apayado-k61");
}
