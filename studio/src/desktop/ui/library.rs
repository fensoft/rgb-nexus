use super::*;
pub const TAGS: [&str; 5] = [
    "Tous",
    "⚙ Rust",
    "■ Fixe",
    "♫ Lightscript audio",
    "◈ Lightscript visuel",
];
pub const TINT: [u32; 5] = [WHITE, 0xffac78, MINT, 0xcfa0ff, 0x82c9ff];
impl App {
    pub(super) fn origin(&self, i: usize) -> usize {
        if i <= EFFECTS.len() {
            0
        } else {
            self.market.rows[i - EFFECTS.len() - 1].source
        }
    }
    pub(super) fn group(&self, id: usize) -> usize {
        if id < EFFECTS.len() {
            1
        } else if id == EFFECTS.len() {
            2
        } else if self.market.rows[id - EFFECTS.len() - 1].audio {
            3
        } else {
            4
        }
    }
    fn code(&self, id: usize) -> &str {
        if id == EFFECTS.len() {
            "fixed"
        } else {
            self.market.rows[id - EFFECTS.len() - 1]
                .local
                .as_deref()
                .unwrap_or("")
        }
    }
    pub(super) fn favorite(&self, p: &Profile, id: usize) -> bool {
        if id < EFFECTS.len() {
            p.favorites.contains(&id)
        } else if id > EFFECTS.len() {
            p.extra_favs
                .iter()
                .any(|k| self.market.rows[id - EFFECTS.len() - 1].owns(k))
        } else {
            p.extra_favs.iter().any(|k| k == self.code(id))
        }
    }
    pub(super) fn ids(&self, p: &Profile) -> Vec<usize> {
        (0..=EFFECTS.len() + self.market.rows.len())
            .filter(|&i| i <= EFFECTS.len() || !self.code(i).is_empty())
            .filter(|&i| {
                self.origin_filter == 0
                    || (i > EFFECTS.len()
                        && self.market.rows[i - EFFECTS.len() - 1]
                            .origins
                            .contains(&self.origin_filter))
            })
            .filter(|&i| self.filter == 0 || self.filter == self.group(i))
            .filter(|&i| !self.only_favs || self.favorite(p, i))
            .collect()
    }
    pub(super) fn selected_id(&self, p: &Profile, i: usize) -> bool {
        match p.mode {
            0 => i == p.effect,
            1 => i == EFFECTS.len(),
            _ => i > EFFECTS.len() && self.code(i) == p.script,
        }
    }
    pub(super) fn choose(&self, p: &mut Profile, i: usize) {
        if i < EFFECTS.len() {
            p.mode = 0;
            p.effect = i;
        } else if i == EFFECTS.len() {
            p.mode = 1;
        } else {
            p.mode = 2;
            p.script = self.code(i).into();
        }
    }
    pub(super) fn thumbnail(&self, i: usize, time: f32, fixed: u32) -> (String, Frame) {
        if let Some(e) = EFFECTS.get(i) {
            let name = e.id.replace('-', " ");
            return (name[0..1].to_uppercase() + &name[1..], e.render(time));
        }
        if i == EFFECTS.len() {
            return (
                tr("Couleur fixe").into(),
                [[(fixed >> 16) as u8, (fixed >> 8) as u8, fixed as u8]; 87],
            );
        }
        let row = &self.market.rows[i - EFFECTS.len() - 1];
        (
            row.variant(self.origin_filter).title.clone(),
            row.preview.unwrap_or([[30, 40, 52]; 87]),
        )
    }
    pub(super) fn toggle_star(&self, p: &mut Profile, i: usize) {
        if i < EFFECTS.len() {
            if self.favorite(p, i) {
                p.favorites.retain(|&j| j != i);
            } else {
                p.favorites.push(i);
            }
        } else if self.favorite(p, i) {
            p.extra_favs.retain(|k| {
                if i > EFFECTS.len() {
                    !self.market.rows[i - EFFECTS.len() - 1].owns(k)
                } else {
                    k != self.code(i)
                }
            });
        } else {
            p.extra_favs.push(self.code(i).into());
        }
    }
    pub(super) fn sync_page(&mut self) {
        self.only_favs = false;
        self.filter = 0;
        self.origin_filter = 0;
        let g = self.shared.lock().unwrap();
        self.page = self
            .ids(&g.p)
            .iter()
            .position(|&i| self.selected_id(&g.p, i))
            .unwrap_or(0)
            / self.layout.count();
    }
    pub(super) fn pick_choice(&mut self, index: usize) {
        let Some(list) = &self.picker else { return };
        let Some(id) = list.pick(index) else { return };
        let mut s = self.shared.lock().unwrap();
        match list.kind {
            Kind::Keyboard => {
                self.keys = models::shape(&s.p.model, legends(&id));
                s.p.keyboard = id;
            }
            Kind::Model => {
                s.p.auto_model=false;
                if s.p.model != id {
                    self.keys = models::shape(&id, legends(&s.p.keyboard));
                    s.p.switch_model(id);
                    self.selected.clear();
                }
            }
            Kind::Language => {
                use_language(&id);
                self.language_name = language_name(&id);
                s.p.language = id;
            }
        }
        drop(s);
        self.picker = None;
        self.save();
    }
    pub(super) fn picker_click(&mut self, x: i32, y: i32) {
        if (136..595).contains(&y) {
            self.pick_choice(((y - 136) / 51) as usize);
        } else if (81..120).contains(&y) && x >= 915 {
            self.picker = None;
        } else if (611..648).contains(&y) {
            if x >= 1025 {
                self.turn(1)
            } else if (851..899).contains(&x) {
                self.turn(-1)
            }
        }
    }
}
