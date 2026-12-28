//! Search is transient UI state. Index on edit, not on every preview frame.
use super::*;
use compositor::Reaction;

pub(super) const TYPING_PAGE: usize = 16;

#[derive(Default)]
pub(super) struct Search {
    pub effects: String,
    effect_hits: Option<Vec<bool>>,
    pub typing: String,
    pub reactions: Vec<Option<Reaction>>,
    pub page: usize,
}

pub(super) fn folded(text: &str) -> String {
    let mut result = String::new();
    for ch in text.chars().flat_map(char::to_lowercase) {
        match ch {
            'à' | 'á' | 'â' | 'ä' | 'ã' => result.push('a'),
            'é' | 'è' | 'ê' | 'ë' => result.push('e'),
            'î' | 'ï' | 'í' | 'ì' => result.push('i'),
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => result.push('o'),
            'ù' | 'û' | 'ü' | 'ú' => result.push('u'),
            'ç' => result.push('c'),
            'œ' => result.push_str("oe"),
            c if c.is_alphanumeric() => result.push(c),
            _ => {}
        }
    }
    result
}

pub(super) fn terms(query: &str) -> Vec<String> {
    query
        .split_whitespace()
        .map(folded)
        .filter(|s| !s.is_empty())
        .collect()
}

fn matches(terms: &[String], text: &str) -> bool {
    let haystack = folded(text);
    terms.iter().all(|word| haystack.contains(word))
}

impl Search {
    pub fn matches_effect(&self, id: usize) -> bool {
        self.effect_hits
            .as_ref()
            .is_none_or(|hits| hits.get(id) == Some(&true))
    }

    pub fn typing_pages(&self) -> usize {
        self.reactions.len().div_ceil(TYPING_PAGE).max(1)
    }

    pub fn turn(&mut self, step: i32) {
        self.page = (self.page as i32 + step).rem_euclid(self.typing_pages() as i32) as usize;
    }
}

impl App {
    pub(super) fn search_effects(&mut self, query: &str) {
        self.search.effects = query.into();
        self.page = 0;
        self.hover = -1;
        let words = terms(query);
        self.search.effect_hits = (!words.is_empty()).then(|| {
            let mut hits: Vec<_> = EFFECTS.iter().map(|fx| matches(&words, fx.id)).collect();
            hits.push(matches(
                &words,
                &format!("fixed solid color couleur fixe {}", tr("Couleur fixe")),
            ));
            hits.extend(
                self.market
                    .rows
                    .iter()
                    .map(|row| row.visible_variants().any(|v| matches(&words, &v.search))),
            );
            hits
        });
    }

    pub(super) fn search_typing(&mut self, query: &str) {
        self.search.typing = query.into();
        self.search.page = 0;
        self.search.reactions.clear();
        let words = terms(query);
        if words.is_empty() {
            return;
        }
        if matches(&words, &format!("None Aucune {}", tr("Aucune"))) {
            self.search.reactions.push(None);
        }
        for &kind in &Reaction::ALL {
            let name = layers::reaction_name(kind);
            if matches(&words, &format!("{name} {} {kind:?}", tr(name))) {
                self.search.reactions.push(Some(kind));
            }
        }
    }
}
