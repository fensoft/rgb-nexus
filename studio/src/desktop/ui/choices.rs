use super::*;
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Keyboard,
    Model,
    Language,
}
pub struct Choices {
    pub kind: Kind,
    pub query: String,
    pub page: usize,
    items: Vec<(String, String, String)>,
    hits: Vec<usize>,
}
const COUNT: usize = 9;
type Boards = BTreeMap<String, (String, Vec<String>)>;
fn boards() -> &'static Boards {
    static DATA: std::sync::OnceLock<Boards> = std::sync::OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../../../../assets/locales/keyboards.json")).unwrap())
}
pub fn legends(id: &str) -> Vec<Key> {
    let mut keys = layout();
    if let Some((_, letters)) = boards().get(id) {
        for (i, ch) in (16..29)
            .chain(34..47)
            .chain(51..62)
            .chain(64..74)
            .zip(letters)
        {
            keys[i].name = ch.clone();
        }
    }
    keys
}
pub fn board_name(id: &str) -> String {
    let Some((name, keys)) = boards().get(id) else {
        return "AZERTY".into();
    };
    format!("{}   ·   {}", keys[13..19].join("").to_uppercase(), name)
}
fn fold(s: &str) -> String {
    s.to_lowercase()
        .replace(['é', 'è', 'ê', 'ë'], "e")
        .replace(['à', 'â', 'ä'], "a")
        .replace(['ö', 'ô'], "o")
        .replace(['ü', 'û'], "u")
        .replace('ç', "c")
}
impl Choices {
    pub fn new(kind: Kind) -> Self {
        let mut items = Vec::new();
        let priority: &[&str] = if kind == Kind::Model {
            items = models::items();
            &[
                "tkl", "full", "mini", "arrows", "compact", "dense", "left", "split", "split60",
                "ortho", "pad", "mac", "macfull",
            ]
        } else if kind == Kind::Keyboard {
            for id in boards().keys() {
                let name = board_name(id);
                let alias = match id.as_str() {
                    "0000040c" | "0001040c" | "0002040c" => "français france",
                    "00000409" => "anglais américain english USA",
                    "00000407" => "allemand deutsch",
                    "00000809" => "anglais UK",
                    "00000419" => "russe",
                    "0000040a" => "espagnol",
                    _ => "",
                };
                items.push((
                    id.clone(),
                    name.clone(),
                    fold(&format!("{id} {name} {alias}")),
                ));
            }
            &[
                "0000040c", "0001040c", "00000409", "00000809", "00000407", "0002040c", "00010409",
                "colemak", "workman",
            ]
        } else {
            let langs: BTreeMap<String, String> =
                serde_json::from_str(include_str!("../../../../assets/locales/languages.json")).unwrap();
            for (id, name) in langs {
                items.push((id.clone(), name.clone(), fold(&format!("{id} {name}"))));
            }
            &[
                "fr", "en", "de", "es", "it", "pt", "nl", "zh", "ja", "ko", "ru", "ar",
            ]
        };
        items.sort_by_cached_key(|(id, name, _)| {
            (
                priority
                    .iter()
                    .position(|k| k == id)
                    .unwrap_or(if has_pack(id) { 100 } else { 200 }),
                name.to_lowercase(),
            )
        });
        Self {
            kind,
            query: String::new(),
            page: 0,
            hits: (0..items.len()).collect(),
            items,
        }
    }
    pub fn input(&mut self, c: u32) {
        if c == 8 {
            self.query.pop();
        } else if let Some(ch) = char::from_u32(c) {
            if !ch.is_control() && self.query.len() < 100 {
                self.query.push(ch);
            }
        }
        let q = fold(&self.query);
        self.hits = (0..self.items.len())
            .filter(|&i| q.split_whitespace().all(|w| self.items[i].2.contains(w)))
            .collect();
        self.hits
            .sort_by_key(|&i| !self.items[i].0.eq_ignore_ascii_case(&q));
        self.page = 0;
    }
    pub fn turn(&mut self, d: i32) {
        self.page = (self.page as i32 + d).rem_euclid(self.hits.len().div_ceil(COUNT).max(1) as i32)
            as usize;
    }
    pub fn pick(&self, i: usize) -> Option<String> {
        Some(self.items[*self.hits.get(self.page * COUNT + i)?].0.clone())
    }
    pub fn draw(&self, c: &Canvas, p: &Profile) {
        c.rect(204, 66, 883, 597, 16, BG);
        c.rect(215, 78, 684, 42, 12, MINT);
        c.rect(216, 79, 682, 40, 12, PANEL);
        c.label(
            231,
            83,
            650,
            16,
            WHITE,
            &format!(
                "{}  │",
                if self.query.is_empty() {
                    tr("Rechercher")
                } else {
                    &self.query
                }
            ),
        );
        c.button(915, 81, 157, "Annuler", false);
        for (j, &i) in self
            .hits
            .iter()
            .skip(self.page * COUNT)
            .take(COUNT)
            .enumerate()
        {
            let (id, name, _) = &self.items[i];
            let y = 136 + j as i32 * 51;
            let lang = self.kind == Kind::Language;
            let on = id
                == match self.kind {
                    Kind::Model => &p.model,
                    Kind::Language => &p.language,
                    Kind::Keyboard => &p.keyboard,
                };
            c.rect(215, y, 858, 46, 12, if on { 0x203b37 } else { PANEL });
            c.label(
                230,
                y + 7,
                105,
                14,
                MINT,
                if self.kind == Kind::Model {
                    if id.contains(':') {
                        "Preset"
                    } else {
                        "Layout"
                    }
                } else {
                    id
                },
            );
            c.label(345, y + 7, if lang { 500 } else { 709 }, 16, WHITE, name);
            if lang {
                c.label(852, y + 7, 213, 14, DIM, coverage(id));
            }
        }
        if self.hits.is_empty() {
            c.label(225, 200, 600, 18, DIM, "Aucun résultat");
        }
        c.label(
            217,
            613,
            580,
            15,
            DIM,
            &format!(
                "{} / {}    ·    {}",
                self.hits.len(),
                self.items.len(),
                tr("Recherche par nom ou code")
            ),
        );
        c.button(851, 611, 48, "‹", false);
        c.button(1025, 611, 48, "›", false);
        c.text(
            899,
            611,
            126,
            36,
            15,
            WHITE,
            &format!(
                "{} / {}",
                self.page + 1,
                self.hits.len().div_ceil(COUNT).max(1)
            ),
            true,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps() {
        for id in boards().keys() {
            assert_eq!(legends(id).len(), 87);
        }
        assert_eq!(legends("00000409")[34].name, "Q");
        assert_eq!(legends("0000040c")[34].name, "A");
        assert_eq!(legends("00000407")[39].name, "Z");
        assert_eq!(legends("00000409")[76].name, "Ctrl");
        let mut c = Choices::new(Kind::Keyboard);
        for ch in "bepo".chars() {
            c.input(ch as u32);
        }
        assert_eq!(c.pick(0).as_deref(), Some("0002040c"));
    }
    #[test]
    fn search_models() {
        let mut c = Choices::new(Kind::Model);
        for ch in "wooting 60".chars() {
            c.input(ch as u32);
        }
        assert_eq!(c.pick(0).as_deref(), Some("mini:wooting-60he"));
    }
    #[test]
    fn ansi_61_fn_right() {
        let mut c = Choices::new(Kind::Model);
        for ch in "ansi 61 fn right".chars() {
            c.input(ch as u32);
        }
        let id = c.pick(0).expect("missing 60% preset");
        let keys = models::shape(&id, legends("00000409"));
        assert_eq!(keys.iter().filter(|k| k.w > 0).count(), 61);
        assert_eq!(keys[73].name, "/ ↑");
        assert_eq!(keys[83].x + keys[83].w, keys[74].x + keys[74].w);
        assert!((keys[73].x - keys[81].x).abs() <= 1);
        assert_eq!(
            [80, 81, 82, 83].map(|i| keys[i].name.as_str()),
            ["Alt ←", "Menu ↓", "Ctrl →", "Fn"]
        );
        let fr = legends("0000040c");
        let up = format!("{} ↑", fr[73].name);
        assert_eq!(models::shape(&id, fr)[73].name, up);
    }
    #[test]
    fn languages() {
        let mut c = Choices::new(Kind::Language);
        assert!(c.hits.len() > 8000);
        for ch in "pt-br".chars() {
            c.input(ch as u32);
        }
        assert_eq!(c.pick(0).as_deref(), Some("pt-BR"));
    }
}

pub fn language_name(id: &str) -> String {
    let langs: BTreeMap<String, String> =
        serde_json::from_str(include_str!("../../../../assets/locales/languages.json")).unwrap();
    let name = langs
        .get(id)
        .map(|s| s.split(" · ").next().unwrap_or(id))
        .unwrap_or(id);
    format!("{name}  ({id})")
}
