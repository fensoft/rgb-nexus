use super::*;
use std::sync::LazyLock;

const PAGE: usize = 10;
const TOP: i32 = 112;
const ROW: i32 = 46;
include!(concat!(env!("OUT_DIR"), "/games.rs"));

struct Game {
    title: &'static str,
    apis: &'static [&'static str; APIS.len()],
    index: String,
}

static GAMES: LazyLock<Vec<Game>> = LazyLock::new(|| {
    ROWS.iter()
        .map(|&(title, ref apis)| {
            let mut index = search::folded(title);
            for (api, &mark) in APIS.iter().zip(apis) {
                if mark != "?" {
                    index.push(' ');
                    index.push_str(&search::folded(api));
                }
            }
            Game { title, apis, index }
        })
        .collect()
});

#[derive(Default)]
pub(super) struct Catalog {
    pub open: bool,
    pub query: String,
    hits: Vec<usize>,
    index: usize,
}

fn status(mark: &str) -> (&'static str, u32) {
    match mark {
        "YES" => ("Documenté", MINT),
        "HIST" => ("Historique", 0xffc777),
        "MOD" => ("Mod requis", 0xc3acff),
        "LISTED" => ("Répertorié", 0x9fc6ff),
        "PLAN" => ("Annoncé", 0x9fc6ff),
        _ => ("Non vérifié", DIM),
    }
}

impl Catalog {
    pub fn search(&mut self, query: &str) {
        self.query = query.into();
        let terms = search::terms(query);
        self.hits = GAMES
            .iter()
            .enumerate()
            .filter(|(_, game)| terms.iter().all(|word| game.index.contains(word)))
            .map(|(i, _)| i)
            .collect();
        let phrase = terms.concat();
        if !phrase.is_empty() {
            self.hits.sort_by_key(|&i| {
                let title = GAMES[i].index.split(' ').next().unwrap_or_default();
                (
                    title != phrase,
                    !title.starts_with(&phrase),
                    !title.contains(&phrase),
                )
            });
        }
        self.index = 0;
    }

    fn selected(&self) -> Option<&'static Game> {
        self.hits.get(self.index).map(|&i| &GAMES[i])
    }

    pub fn turn(&mut self, step: i32) {
        let last = self.hits.len().saturating_sub(1) / PAGE;
        let page = (self.index / PAGE)
            .saturating_add_signed(step as isize)
            .min(last);
        if page != self.index / PAGE {
            self.index = page * PAGE;
        }
    }

    pub fn key(&mut self, ch: char) {
        use slint::platform::Key as K;
        if ch == char::from(K::Escape) {
            self.open = false;
        } else if ch == char::from(K::PageDown) {
            self.turn(1);
        } else if ch == char::from(K::PageUp) {
            self.turn(-1);
        } else if ch == char::from(K::UpArrow) {
            self.index = self.index.saturating_sub(1);
        } else if ch == char::from(K::DownArrow) && self.index + 1 < self.hits.len() {
            self.index += 1;
        }
    }

    fn width(l: Layout) -> i32 {
        (l.w - 255) / 2
    }

    pub fn click(&mut self, l: Layout, x: i32, y: i32) -> bool {
        if (450..620).contains(&x) && (19..55).contains(&y) {
            self.open = !self.open;
            if self.open {
                self.search("");
            }
            return true;
        }
        if !self.open {
            return false;
        }
        let width = Self::width(l);
        if (215..215 + width).contains(&x) && (TOP..TOP + ROW * PAGE as i32).contains(&y) {
            let i = self.index / PAGE * PAGE + ((y - TOP) / ROW) as usize;
            if i < self.hits.len() {
                self.index = i;
            }
        } else if (586..622).contains(&y) && self.hits.len() > PAGE {
            if (215..337).contains(&x) {
                self.turn(-1);
            } else if (215 + width - 122..215 + width).contains(&x) {
                self.turn(1);
            }
        }
        true
    }

    pub fn draw(&self, c: &Canvas, l: Layout) {
        c.button(450, 19, 170, "‹  Retour aux entrées", false);
        let width = Self::width(l);
        let x = 230 + width;
        let page = self.index / PAGE;
        let total = self.hits.len();
        c.label(
            215,
            72,
            width,
            16,
            MINT,
            &format!("{}   ·   {total} / {}", tr("Catalogue RGB"), GAMES.len()),
        );
        let Some(game) = self.selected() else {
            c.text(215, 240, l.w - 240, 48, 23, WHITE, "Aucun résultat", true);
            c.text(
                215,
                288,
                l.w - 240,
                32,
                16,
                DIM,
                "Essaie un titre ou une API comme Chroma.",
                true,
            );
            return;
        };
        for (row, &i) in self.hits.iter().skip(page * PAGE).take(PAGE).enumerate() {
            let y = TOP + ROW * row as i32;
            let active = row == self.index % PAGE;
            c.rect(
                215,
                y,
                width,
                ROW - 4,
                10,
                if active { 0x203b37 } else { PANEL },
            );
            let ink = if active { MINT } else { WHITE };
            c.literal_text(231, y, width - 54, ROW - 4, 16, ink, GAMES[i].title, false);
            c.text(
                215 + width - 36,
                y,
                29,
                ROW - 4,
                19,
                if active { MINT } else { DIM },
                "›",
                true,
            );
        }
        if total > PAGE {
            if page > 0 {
                c.button(215, 586, 122, "Précédent", false);
            }
            c.text(
                337,
                586,
                width - 244,
                36,
                15,
                DIM,
                &format!("{} / {}", page + 1, total.div_ceil(PAGE)),
                true,
            );
            if page + 1 < total.div_ceil(PAGE) {
                c.button(215 + width - 122, 586, 122, "Suivant", false);
            }
        }
        c.label(x, 72, width, 16, DIM, "Compatibilité du jeu");
        c.rect(x, TOP, width, 510, 15, PANEL);
        let inner = width - 36;
        let title = game.title;
        if title.chars().count() > 32 {
            let mid = title
                .char_indices()
                .filter(|(_, ch)| ch.is_whitespace())
                .min_by_key(|(i, _)| i.abs_diff(title.len() / 2))
                .map_or(title.len(), |(i, _)| i);
            for (i, line) in [&title[..mid], title[mid..].trim()].iter().enumerate() {
                c.literal_text(
                    x + 18,
                    123 + 23 * i as i32,
                    inner,
                    23,
                    17,
                    WHITE,
                    line,
                    false,
                );
            }
        } else {
            c.literal_text(x + 18, 122, inner, 48, 19, WHITE, title, false);
        }
        c.rect(x + 18, 180, inner, 1, 0, 0x303740);
        for (i, api) in APIS.iter().enumerate() {
            let y = 188 + i as i32 * 41;
            let (label, ink) = status(game.apis[i]);
            c.label(x + 18, y, inner - 137, 15, WHITE, api);
            c.text(x + width - 147, y, 129, 32, 14, ink, label, true);
        }
        c.rect(x + 18, 560, inner, 1, 0, 0x303740);
        c.label(
            x + 18,
            577,
            inner,
            13,
            DIM,
            "Non vérifié ne signifie pas incompatible.",
        );
        c.label(
            215,
            629,
            l.w - 240,
            13,
            DIM,
            "Sources du 16/12/2026 · Intégrations documentées, non testées dans Studio.",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_keeps_evidence_levels_and_games_without_verified_apis() {
        let mut catalog = Catalog::default();
        for (title, api, expected) in [
            ("Diablo IV", 3, "YES"),
            ("Grand Theft Auto V", 2, "HIST"),
            ("Assetto Corsa", 0, "MOD"),
            ("ArcheAge", 0, "LISTED"),
        ] {
            catalog.search(title);
            let game = catalog.selected().unwrap();
            assert_eq!(game.title, title);
            assert_eq!(game.apis[api], expected);
        }
        catalog.search("rocket league aurora");
        assert!(catalog.selected().is_none());
        catalog.search("rocket league");
        let game = catalog.selected().unwrap();
        assert_eq!(game.title, "Rocket League");
        assert!(game.apis.iter().all(|&mark| mark == "?"));
        catalog.search("");
        catalog.turn(i32::MAX);
        let last = ROWS.len() - 1;
        assert_eq!(catalog.index, last / PAGE * PAGE);
        catalog.key(slint::platform::Key::DownArrow.into());
        catalog.turn(1);
        assert_eq!(catalog.index, (last / PAGE * PAGE + 1).min(last));
    }

    #[test]
    fn catalog_search_does_not_change_effects_or_wled() {
        let mut app = App::with_state(initial(Profile::default()));
        app.tab = 2;
        app.search_effects("plasma");
        let before = app.shared.lock().unwrap().p.clone();
        app.click(505, 35, false);
        assert!(app.games.open);
        assert_eq!(app.games.hits.len(), ROWS.len());
        app.games.search("Diáblo  iv corsair");
        assert_eq!(app.games.selected().unwrap().title, "Diablo IV");
        app.games.search("factorio logitech");
        assert_eq!(app.games.selected().unwrap().title, "Factorio");
        app.games.search("factorio icue");
        assert!(app.games.selected().is_none());
        app.click(940, 600, false);
        assert!(app.games.open);
        app.games.search("i, zombie");
        assert_eq!(app.games.selected().unwrap().title, "I, Zombie");
        app.games.search("");
        app.games.turn(1);
        assert_eq!(app.games.index, PAGE);
        app.click(245, 163, false);
        assert_eq!(app.games.index, PAGE + 1);
        app.click(505, 35, false);
        assert!(!app.games.open);
        assert_eq!(app.search.effects, "plasma");
        assert!(app.shared.lock().unwrap().p == before);
    }
}
