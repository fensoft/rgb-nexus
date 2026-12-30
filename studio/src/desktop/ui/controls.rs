use super::*;
pub(super) const EFFECT_CONTROLS_Y: i32 = 154;
pub(super) const SWATCH_Y: i32 = EFFECT_CONTROLS_Y + 42;
const LAYER_CONTROLS_Y: i32 = 212;
#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub w: i32,
    pub h: i32,
}
impl Layout {
    pub fn filter_bounds(self, i: usize) -> (i32, i32) {
        const EDGES: [i32; 7] = [0, 76, 182, 276, 390, 448, 578];
        let left = EDGES[i] * self.width() / 578;
        let right = EDGES[i + 1] * self.width() / 578;
        (212 + left, right - left - 5)
    }
    pub(super) fn header_search_x(self) -> i32 {
        self.panel() - 30 - (self.width() / 2 - 60).clamp(240, 390)
    }
    pub fn panel(self) -> i32 {
        self.w - 280
    }
    pub fn width(self) -> i32 {
        self.panel() - 242
    }
    pub fn cols(self) -> i32 {
        self.width() / 190
    }
    pub fn pitch(self) -> i32 {
        self.width() / self.cols()
    }
    pub fn board(self) -> i32 {
        self.width().min(1000)
    }
    pub fn board_x(self) -> i32 {
        212 + (self.width() - self.board()) / 2
    }
    pub fn bar(self) -> i32 {
        88 + self.board() * 280 / 866
    }
    pub fn grid(self) -> i32 {
        self.bar() + 42
    }
    pub fn count(self) -> usize {
        (self.cols() * ((self.h - 98 - self.grid()) / 46).max(1)) as usize
    }
    pub fn empty_hint_y(self) -> i32 {
        self.grid() + 8
    }
    pub(super) fn field_nav(self) -> i32 {
        self.h - 100
    }
    fn fields(self, top: i32) -> usize {
        ((self.field_nav() - top) / 58).max(1) as usize
    }
    pub fn card(self, x: i32, y: i32) -> Option<(usize, bool)> {
        let (dx, dy) = (x - 212, y - self.grid());
        let pitch = self.pitch();
        if dx < 0 || dy < 0 || dx >= pitch * self.cols() || dx % pitch >= pitch - 7 || dy % 46 >= 42
        {
            return None;
        }
        let idx = (dy / 46 * self.cols() + dx / pitch) as usize;
        (idx < self.count()).then_some((idx, dx % pitch >= pitch - 33))
    }
}
fn prop(f: &Value, k: &str) -> f64 {
    f[k].as_str()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if k == "max" {
            if kind(f) == "hue" {
                360.
            } else {
                100.
            }
        } else {
            0.
        })
}
pub(super) fn kind(f: &Value) -> String {
    f["type"].as_str().unwrap_or("").to_ascii_lowercase()
}
pub(super) fn current<'a>(values: &'a Value, f: &'a Value) -> &'a Value {
    values
        .get(f["property"].as_str().unwrap_or(""))
        .unwrap_or(&f["initial"])
}
// A modal editor can outlive a selection. Address the original script by
// persistent instance, not by stack position or the shared catalog ID.
pub(super) fn set_parameter(
    p: &mut Profile,
    script: &str,
    instance: Option<u64>,
    key: &str,
    value: Value,
) {
    if let Some(target) = instance {
        for layer in &mut Arc::make_mut(&mut p.mix).layers {
            if let compositor::Source::Script {
                id,
                params,
                instance,
            } = &mut layer.source
            {
                if *instance == target && id == script {
                    let mut next = params.clone();
                    next[key] = value;
                    if compositor::valid_params(&next) {
                        *params = next;
                    }
                    return;
                }
            }
        }
    } else if p.script == script {
        p.params[script][key] = value;
    }
}
fn slider(f: &Value, x: i32) -> Value {
    let (a, b) = (prop(f, "min"), prop(f, "max"));
    let step = prop(f, "step");
    let step = if step > 0. { step } else { 1. };
    let v = a + ((b - a) * x.clamp(0, 230) as f64 / 230. / step).round() * step;
    json!(v.min(b).max(a))
}
impl App {
    pub(super) fn field_top(&self) -> i32 {
        if self.layer_settings { LAYER_CONTROLS_Y } else { EFFECT_CONTROLS_Y }
    }

    pub(super) fn fields_per_page(&self) -> usize {
        self.layout.fields(self.field_top())
    }

    pub(super) fn field_target<'a>(
        &self,
        p: &'a Profile,
    ) -> Option<(&'a str, &'a Value, Option<u64>)> {
        if self.layers.open && self.layer_settings {
            if let compositor::Source::Script {
                id,
                params,
                instance,
            } = &p.mix.layers.get(self.layers.selected)?.source
            {
                return Some((id, params, Some(*instance)));
            }
            return None;
        }
        (p.mode == 2).then(|| (p.script.as_str(), &p.params[&p.script], None))
    }

    pub(super) fn draw_layer_settings(&self, c: &Canvas, p: &Profile) {
        let x = self.layout.panel();
        c.rect(x, 76, 258, self.layout.h - 96, 18, PANEL);
        c.button(x + 7, 85, 244, "← Calques", false);
        let Some((id, _, _)) = self.field_target(p) else {
            return;
        };
        let name = self
            .market
            .rows
            .iter()
            .find(|r| r.installed_as(id))
            .map_or(tr("Effet absent"), |r| r.title.as_str());
        c.text(x + 9, 131, 240, 28, 17, WHITE, name, false);
        c.text(
            x + 9,
            162,
            240,
            26,
            13,
            MINT,
            &format!(
                "{}  ·  #{:02}",
                tr("Réglages du calque"),
                self.layers.selected + 1
            ),
            false,
        );
        c.rect(x + 9, 198, 240, 1, 1, 0x353d49);
        self.draw_fields(c, p);
    }

    pub(super) fn sync_fields(&mut self) {
        let script = {
            let s = self.shared.lock().unwrap();
            let Some((id, _, _)) = self.field_target(&s.p) else {
                return;
            };
            id.to_owned()
        };
        if self.schema == script {
            return;
        }
        self.fields.clear();
        self.field_page = 0;
        if let Some(card) = builtin::by_id(&script) {
            self.fields.clone_from(&card.fields);
            if let builtin::Renderer::Canvas(info) = card.renderer {
                lights::filter_controls(info, &mut self.fields);
            }
        } else if let Some(plugin) = self.market.rows.iter().find(|r| r.installed_as(&script)).and_then(|r| r.plugin.as_ref()) {
            self.fields = plugin.fields();
        } else if let Ok(html) = store::load_installed(&script) {
            self.fields = compiled::for_source(&html).map_or_else(
                || native::metadata(&html, &Value::Null).0,
                native::pack_fields,
            );
        }
        self.schema = script;
    }
    pub(super) fn draw_fields(&self, c: &Canvas, p: &Profile) {
        let x = self.layout.panel() + 1;
        let per = self.fields_per_page();
        let Some((id, values, _)) = self.field_target(p) else {
            return;
        };
        if self.schema != id || self.fields.is_empty() {
            c.label(
                x,
                self.field_top() + 3,
                244,
                15,
                DIM,
                if self.schema != id {
                    "…"
                } else {
                    "Sans paramètres"
                },
            );
            return;
        }
        for (j, f) in self
            .fields
            .iter()
            .skip(per * self.field_page)
            .take(per)
            .enumerate()
        {
            let y = self.field_top() + j as i32 * 58;
            let v = current(values, f);
            c.rect(x, y, 245, 52, 8, PANEL);
            let name = f["label"].as_str().or(f["property"].as_str()).unwrap_or("");
            c.text(
                x + 7,
                y + 3,
                if v.is_number() { 171 } else { 231 },
                21,
                14,
                WHITE,
                name,
                false,
            );
            let mut label = match v {
                Value::Bool(b) => {
                    if *b {
                        "● ON".into()
                    } else {
                        "○ OFF".into()
                    }
                }
                Value::Number(n) => format!("{}", n.as_f64().unwrap_or_default()),
                _ => format!("{}  ▾", v.as_str().unwrap_or("")),
            };
            if kind(f) == "media" {
                label = if v.as_str().unwrap_or("").is_empty() {
                    "Choisir un fichier…"
                } else {
                    "Changer de fichier…"
                }
                .into();
            }
            if kind(f) == "sensor" {
                label = v.as_str().unwrap_or("—").into();
            }
            if let Some(n) = v.as_f64() {
                let a = prop(f, "min");
                let b = prop(f, "max");
                let w = ((n - a) / (b - a) * 230.).clamp(0., 230.) as i32;
                c.rect(x + 7, y + 35, 230, 4, 3, 0x354151);
                c.rect(x + 7, y + 35, w, 4, 3, MINT);
                c.rect(x + 7 + w.clamp(0, 224), y + 32, 6, 10, 4, WHITE);
                c.rect(x + 183, y + 6, 59, 15, 4, PANEL);
                c.text(x + 183, y + 6, 59, 15, 12, MINT, &label, true);
            } else {
                if kind(f) == "color" {
                    if let Ok(col) = u32::from_str_radix(
                        label
                            .trim_start_matches('#')
                            .split_whitespace()
                            .next()
                            .unwrap_or(""),
                        16,
                    ) {
                        c.rect(x + 203, y + 29, 32, 14, 5, col);
                    }
                }
                c.text(x + 7, y + 27, 227, 19, 14, MINT, &label, false);
            }
        }
        let pages = self.fields.len().div_ceil(per);
        if pages > 1 {
            let y = self.layout.field_nav();
            c.button(x, y, 38, "‹", false);
            c.text(
                x + 38,
                y,
                169,
                36,
                14,
                DIM,
                &format!("{} / {}", self.field_page + 1, pages),
                true,
            );
            c.button(x + 207, y, 38, "›", false);
        }
    }
    pub(super) fn adjust_field(&self, p: &mut Profile, x: i32) {
        let idx = (self.drag - 10) as usize;
        if let Some(f) = self.fields.get(idx) {
            if let Some((id, _, instance)) = self.field_target(p) {
                if id == self.schema {
                    set_parameter(
                        p,
                        &self.schema,
                        instance,
                        f["property"].as_str().unwrap(),
                        slider(f, x - self.layout.panel() - 8),
                    );
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_to_auto_preserves_an_independent_script_only_manual_stack() {
        use compositor::{Blend, Layer, Source};
        let mut p = Profile::default();
        p.set_manual(true);
        Arc::make_mut(&mut p.scene).enabled = true;
        Arc::make_mut(&mut p.mix).layers = vec![Layer {
            source: Source::Script {
                id: "AudioSpectrum.html".into(),
                instance: 1,
                params: json!({"radius":200}),
            },
            blend: Blend::Add,
            speed: 300,
            palette: Some(Default::default()),
            ..Default::default()
        }];
        let original = p.mix.clone();
        let mut app = App::with_state(initial(p));
        assert!(app.layers.open);
        app.click(73, 670, false);
        app.click(745, 266, false);
        app.click(73, 112, false);
        app.page = 0;
        app.click(260, app.layout.grid() + 15, false);
        let selected = app.shared.lock().unwrap().p.clone();
        assert_eq!(selected.effect, 0);
        assert_eq!(selected.playback_mix().layers, [Layer::default()]);
        assert!(!selected.is_manual());
        let mut saved = Profile::parse(&selected.encode());
        assert_eq!(saved.playback_mix().layers, [Layer::default()]);
        saved.set_manual(true);
        assert_eq!(saved.mix, original);
        app.click(73, 670, false);
        app.click(970, 266, false);
        assert_eq!(app.shared.lock().unwrap().p.playback_mix(), &original);
        assert!(!app.shared.lock().unwrap().p.solo);
    }

    #[test]
    fn a_visible_base_keeps_its_zone_overlays_while_a_covered_one_is_bypassed() {
        use compositor::{Blend, Layer, Source};
        let mut p = Profile::default();
        let app = App::with_state(initial(p.clone()));
        Arc::make_mut(&mut p.mix).layers.push(Layer {
            source: Source::Solid([1; 3]),
            zone: Some("ZQSD".into()),
            ..Default::default()
        });
        app.choose(&mut p, 0);
        assert!(!p.solo);
        Arc::make_mut(&mut p.mix).layers[1].zone = None;
        app.choose(&mut p, 1);
        assert!(p.solo);
        p.solo = false;
        Arc::make_mut(&mut p.mix).layers[1].blend = Blend::Add;
        app.choose(&mut p, 2);
        assert!(!p.solo);
        Arc::make_mut(&mut p.mix).layers[0].visible = false;
        app.choose(&mut p, 3);
        assert!(p.solo);
    }

    #[test]
    fn card_plus_adds_an_independent_layer_without_changing_base_or_star() {
        let mut app = App::with_state(initial(Profile::default()));
        app.set_composition_manual(true);
        app.click(930, 286, false);
        assert!(!app.layers.open);
        app.page = 0;
        let x = 212 + app.layout.pitch() - 20;
        let y = app.layout.grid();
        let before = app.shared.lock().unwrap().p.clone();
        app.click(x, y + 11, false);
        assert_ne!(app.shared.lock().unwrap().p.favorites, before.favorites);
        assert!(!app.layers.open);
        app.click(x, y + 31, false);
        assert!(app.layers.open);
        let after = app.shared.lock().unwrap().p.clone();
        assert_eq!(before.effect, after.effect);
        assert_eq!(
            after.mix.layers[1].source,
            compositor::Source::Native(EFFECTS[0].id.into())
        );
        app.click(321, app.layout.bar() + 122, false);
        app.click(930, 286, false);
        assert!(!app.layers.open);
        {
            let mut s = app.shared.lock().unwrap();
            Arc::make_mut(&mut s.p.mix)
                .layers
                .resize(compositor::MAX_LAYERS, Default::default());
        }
        let full = app.shared.lock().unwrap().p.clone();
        app.click(x, y + 31, false);
        assert!(!app.layers.open);
        assert!(*app.shared.lock().unwrap().p.mix == *full.mix);
        assert_eq!(app.shared.lock().unwrap().p.effect, full.effect);
    }

    #[test]
    fn layer_parameters_do_not_follow_the_base_or_another_copy_after_reordering() {
        let id = "AudioSpectrum.html";
        let mut p = Profile::default();
        p.mode = 2;
        p.script = id.into();
        p.params[id] = json!({"gain":10});
        for instance in [1, 2] {
            Arc::make_mut(&mut p.mix).layers.push(compositor::Layer {
                source: compositor::Source::Script {
                    id: id.into(),
                    instance,
                    params: json!({"gain":20}),
                },
                ..Default::default()
            });
        }
        let mut app = App::with_state(initial(p.clone()));
        app.focus_layer(1);
        app.layer_settings = true;
        app.schema = id.into();
        app.fields = vec![json!({"property":"gain","type":"number","min":"0","max":"100"})];
        app.drag = 10;
        app.adjust_field(&mut p, app.layout.panel() + 8 + 115);
        assert_eq!(app.field_target(&p).unwrap().1["gain"], 50.);
        Arc::make_mut(&mut p.mix).layers.swap(1, 2);
        set_parameter(&mut p, id, Some(1), "color", json!("#ffffff"));
        assert_eq!(app.field_target(&p).unwrap().1, &json!({"gain":20}));
        app.layers.selected = 2;
        assert_eq!(app.field_target(&p).unwrap().1["color"], "#ffffff");
        assert_eq!(p.params[id], json!({"gain":10}));
        assert_eq!(Profile::parse(&p.encode()).mix, p.mix);
    }
    #[test]
    fn grid() {
        for l in [Layout { w: 1100, h: 720 }, Layout { w: 1920, h: 1009 }] {
            for i in 0..l.count() as i32 {
                let x = 212 + i % l.cols() * l.pitch();
                let y = l.grid() + i / l.cols() * 46;
                assert_eq!(l.card(x + 10, y + 10), Some((i as usize, false)));
                assert_eq!(l.card(x + l.pitch() - 20, y + 8), Some((i as usize, true)));
                assert!(y + 42 <= l.h - 98);
            }
            assert!(l.count() >= 18);
            assert!(l.fields(LAYER_CONTROLS_Y) >= 7);
            assert!(l.fields(EFFECT_CONTROLS_Y) >= 8);
        }
    }
    #[test]
    fn lighting_clearance() {
        for w in [1100, 1366, 1920, 2560, 3840] {
            for h in 720..=2160 {
                let l = Layout { w, h };
                assert!(l.empty_hint_y() >= l.bar() + 36);
                assert!(l.empty_hint_y() + 32 <= h - 94);
                for top in [EFFECT_CONTROLS_Y, LAYER_CONTROLS_Y] {
                    let last_bottom = top + (l.fields(top) as i32 - 1) * 58 + 52;
                    assert!(last_bottom + 6 <= l.field_nav());
                }
                assert!(l.field_nav() + 36 <= h - 58);
            }
        }
    }
    #[test]
    fn limits() {
        let f = json!({"type":"number","min":"-5","max":"5","step":"0.5"});
        assert_eq!(slider(&f, 115), json!(0.0));
        assert_eq!(slider(&f, 350), json!(5.0));
    }
}
