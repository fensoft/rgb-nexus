use super::*;
use std::sync::mpsc::{self, TryRecvError};

#[test]
fn native_thumbnails_cache_only_static_preview_frames() {
    let first = static_native_thumbnail(0);
    assert!(std::ptr::eq(first, static_native_thumbnail(0)));
    assert_eq!(first.1, EFFECTS[0].render(1.35));
    let app = App::with_state(initial(Profile::default()));
    assert_eq!(app.thumbnail(0, None, 0).1, first.1);
    assert_eq!(app.thumbnail(0, Some(2.5), 0).1, EFFECTS[0].render(2.5));
}

pub(super) struct ImportJob {
    result: mpsc::Receiver<Result<store::imports::Script, String>>,
    target: std::sync::Weak<compositor::Mix>,
    index: usize,
}
#[test]
fn import_started_before_returning_to_auto_cannot_replace_the_auto_base() {
    let mut app = App::with_state(initial(Profile::default()));
    app.set_composition_manual(true);
    let job = ImportJob {
        result: mpsc::channel().1,
        target: Arc::downgrade(&app.shared.lock().unwrap().p.mix),
        index: 0,
    };
    assert!(app.import_target_matches(&job));
    app.set_composition_manual(false);
    assert!(!app.import_target_matches(&job));
}

#[test]
fn switching_composition_does_not_restore_an_uninstalled_base() {
    let mut app = App::with_state(initial(Profile::default()));
    app.set_composition_manual(true);
    {
        let mut state = app.shared.lock().unwrap();
        state.p.mode = 2;
        state.p.script = "Removed.html".into();
    }
    app.set_composition_manual(false);
    app.set_composition_manual(true);
    let state = app.shared.lock().unwrap();
    assert_eq!(state.p.mode, 0);
    assert!(state.p.script.is_empty());
}
pub const TINT: [u32; 6] = [WHITE, 0xffac78, MINT, 0xcfa0ff, 0x82c9ff, 0xffc674];

pub(super) fn preset_index(market: &market::Market, key: &str) -> Option<usize> {
    EFFECTS.iter().position(|fx| fx.id == key).or_else(|| {
        market
            .rows
            .iter()
            .position(|row| row.installed_as(key))
            .map(|index| EFFECTS.len() + 1 + index)
    })
}

pub(super) fn preset_name(market: &market::Market, index: usize) -> String {
    if let Some(fx) = EFFECTS.get(index) {
        let name = fx.id.replace('-', " ");
        name[0..1].to_uppercase() + &name[1..]
    } else {
        market.rows[index - EFFECTS.len() - 1]
            .display_title()
            .to_owned()
    }
}

fn static_native_thumbnail(i: usize) -> &'static (String, Frame) {
    static CACHE: std::sync::OnceLock<Vec<std::sync::OnceLock<(String, Frame)>>> =
        std::sync::OnceLock::new();
    let cache = CACHE.get_or_init(|| {
        (0..EFFECTS.len())
            .map(|_| std::sync::OnceLock::new())
            .collect()
    });
    cache[i].get_or_init(|| {
        let e = &EFFECTS[i];
        let name = e.id.replace('-', " ");
        (name[0..1].to_uppercase() + &name[1..], e.render(1.35))
    })
}

impl App {
    // The small + on an effect card must not first switch the base effect.
    // Resolve the card against the same filtered page as the one drawn.
    pub(super) fn add_library_layer(&mut self, card: Option<usize>) {
        use compositor::{Layer, Source, MAX_LAYERS};
        let mut state = self.shared.lock().unwrap();
        let p = &mut state.p;
        if !p.is_manual() || p.mix.layers.len() >= MAX_LAYERS {
            return;
        }
        let choice = if let Some(j) = card {
            let Some(&id) = self.ids(p).get(self.page * self.layout.count() + j) else {
                return;
            };
            Some(id)
        } else {
            (0..=EFFECTS.len() + self.market.rows.len()).find(|&id| self.selected_id(p, id))
        };
        let Some(id) = choice else { return };
        let source = if let Some(effect) = EFFECTS.get(id) {
            Source::Native(effect.id.into())
        } else if id == EFFECTS.len() {
            Source::Solid([(p.fixed >> 16) as u8, (p.fixed >> 8) as u8, p.fixed as u8])
        } else {
            let script = self.market.rows[id - EFFECTS.len() - 1]
                .playback_id(p)
                .unwrap_or_default();
            if script.is_empty() {
                return;
            }
            Source::Script {
                id: script.to_owned(),
                params: compositor::script_params(&p.params[script]),
                instance: p.mix.next_instance(),
            }
        };
        let speed = if id < EFFECTS.len() {
            p.speed as u16
        } else {
            100
        };
        let index = p.mix.layers.len();
        p.solo = false;
        Arc::make_mut(&mut p.mix).layers.push(Layer {
            source,
            speed,
            ..Layer::default()
        });
        drop(state);
        self.hover = -1;
        self.layer_settings = false;
        self.focus_layer(index);
    }

    pub(super) fn import_layer_script(&mut self) {
        if self.importing.is_some() {
            return;
        }
        let result = crate::platform::choose_script().and_then(|path| {
            let Some(file) = path else { return Ok(()) };
            let (send, result) = mpsc::channel();
            thread::Builder::new()
                .name("RGB HTML import".into())
                .stack_size(4 * 1024 * 1024)
                .spawn(move || {
                    let _ = send.send(store::imports::import(&file));
                })
                .map_err(|_| "Import impossible".to_string())?;
            self.importing = Some(ImportJob {
                result,
                target: Arc::downgrade(&self.shared.lock().unwrap().p.mix),
                index: self.layers.selected,
            });
            Ok(())
        });
        if let Err(message) = result {
            self.layers.import_error = Some(tr(&message).into());
        }
    }

    fn import_target_matches(&self, job: &ImportJob) -> bool {
        let state = self.shared.lock().unwrap();
        // The first manual copy can share its Arc with Auto until the first edit.
        state.p.is_manual()
            && self.tab == 0
            && self.layers.open
            && self.layers.selected == job.index
            && !self.palette.active
            && !self.layer_settings
            && job.target.as_ptr() == Arc::as_ptr(&state.p.mix)
    }

    pub(super) fn poll_import(&mut self) -> bool {
        let Some(job) = self.importing.as_ref() else {
            return false;
        };
        let result = match job.result.try_recv() {
            Ok(v) => v,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("Import impossible".into()),
        };
        // Never overwrite a different layer if the user moved on during
        // validation. A successful import still belongs in the library.
        let assign = self.import_target_matches(job);
        self.importing = None;
        match result {
            Ok(script) => {
                let id = self.market.register_script(script);
                self.library_changed();
                if assign {
                    self.assign_script(id);
                    self.save();
                }
            }
            Err(message) => self.layers.import_error = Some(tr(&message).into()),
        }
        true
    }
    pub(super) fn library_changed(&mut self) {
        if !self.search.effects.is_empty() {
            self.search_effects(&self.search.effects.clone());
        }
        self.schema.clear();
        let mut g = self.shared.lock().unwrap();
        g.library_revision = g.library_revision.wrapping_add(1);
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
        let mut ids: Vec<_> = (0..=EFFECTS.len() + self.market.rows.len())
            .filter(|&i| i <= EFFECTS.len() || !self.code(i).is_empty())
            .filter(|&i| self.matches_library_filters(i))
            .filter(|&i| self.search.matches_effect(i))
            .filter(|&i| !self.only_favs || self.favorite(p, i))
            .collect();
        // Keep the palette one click away without reordering All or changing saved IDs.
        if self.filter == 1 {
            if let Some(index) = ids.iter().position(|&id| id == EFFECTS.len()) {
                ids[..=index].rotate_right(1);
            }
        }
        ids
    }
    pub(super) fn selected_id(&self, p: &Profile, i: usize) -> bool {
        match p.mode {
            0 => i == p.effect,
            1 => i == EFFECTS.len(),
            _ => {
                i > EFFECTS.len() && self.market.rows[i - EFFECTS.len() - 1].installed_as(&p.script)
            }
        }
    }
    pub(super) fn choose(&self, p: &mut Profile, i: usize) {
        if !p.is_manual() {
            p.play_effect();
        }
        if i < EFFECTS.len() {
            p.mode = 0;
            p.effect = i;
        } else if i == EFFECTS.len() {
            p.mode = 1;
        } else {
            p.mode = 2;
            if let Some(id) = self.market.rows[i - EFFECTS.len() - 1].playback_id(p) {
                p.script = id.into();
            }
        }
    }
    pub(super) fn thumbnail(&self, i: usize, time: Option<f32>, fixed: u32) -> (String, Frame) {
        if let Some(e) = EFFECTS.get(i) {
            let (name, preview) = static_native_thumbnail(i);
            return (name.clone(), time.map_or(*preview, |time| e.render(time)));
        }
        if i == EFFECTS.len() {
            return (
                tr("Couleur fixe").into(),
                [[(fixed >> 16) as u8, (fixed >> 8) as u8, fixed as u8]; 87],
            );
        }
        let row = &self.market.rows[i - EFFECTS.len() - 1];
        (
            self.filters.variant(row).display_title().to_owned(),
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
        self.filters = Default::default();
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
        if let Kind::Preset(key) = list.kind {
            let action = if let Some(name) = id.strip_prefix("profile:") {
                automation::FnAction::SavedProfile(name.to_owned())
            } else {
                automation::FnAction::Preset(id)
            };
            self.picker = None;
            self.automate(automation::Action::X51(key, action));
            return;
        }
        let mut s = self.shared.lock().unwrap();
        match list.kind {
            Kind::Preset(_) => unreachable!(),
            Kind::Keyboard => {
                self.keys = models::shape(&s.p.model, legends(&id));
                s.p.keyboard = id;
            }
            Kind::Model => {
                s.p.auto_model = false;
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

#[test]
fn library_tabs_describe_behavior_and_favorites_remain_independent() {
    let mut app = App::with_state(initial(Profile::default()));
    app.layers.open = false;
    let p = Profile::default();
    for row in &mut app.market.rows {
        row.local = Some(format!("market:{}", row.key));
    }
    let y = app.layout.bar() + 16;
    for (tab, want, exclude) in [
        (1, "KITT", "Hardware Monitor"),
        (2, "Audio Pack", "Foudre"),
        (3, "Hardware Monitor", "KITT"),
        (3, "Better SignalRGB Screen Capture", "KITT"),
    ] {
        let (x, w) = app.layout.filter_bounds(tab);
        app.click(x + w / 2, y, false);
        let ids = app.ids(&p);
        if tab == 1 {
            assert_eq!(
                ids.first(),
                Some(&EFFECTS.len()),
                "Solid color leads Classic"
            );
            assert!(ids.contains(&0));
        }
        let has = |title: &str| {
            ids.iter().any(|&i| {
                i > EFFECTS.len() && app.market.rows[i - EFFECTS.len() - 1].title == title
            })
        };
        assert!(has(want) && !has(exclude), "{want}");
    }
    app.click(app.layout.filter_bounds(4).0 + 10, y, false);
    assert!(app.only_favs);
    assert_eq!(app.filter, 3);
}

#[test]
fn lightscript_filter_distinguishes_waves_and_keeps_saved_solid_color() {
    let alias = "market:9d49774cc94ddad106f39cfb64cd570bfbba51b77711f82da4f6737a5f62b660";
    let mut profile = Profile::default();
    profile.mode = 2;
    profile.script = alias.into();
    profile.params[alias] = json!({"color": "#1337aa"});
    profile.extra_favs.push(alias.into());
    let mut app = App::with_state(initial(profile.clone()));
    app.filters.sources = vec![1];
    let ids = app.ids(&profile);
    let waves: Vec<_> = ids
        .iter()
        .map(|&id| &app.market.rows[id - EFFECTS.len() - 1])
        .filter(|row| row.title == "Rainbow Wave")
        .collect();
    assert_eq!(waves.len(), 2);
    assert!(waves
        .iter()
        .any(|row| row.variant_tag() == Some("Cuttlefish")));
    assert!(waves
        .iter()
        .any(|row| row.variant_tag() == Some("Lightloom")));
    let selected: Vec<_> = ids
        .into_iter()
        .filter(|&id| app.selected_id(&profile, id))
        .collect();
    assert_eq!(selected.len(), 1);
    let id = selected[0];
    assert!(app.favorite(&profile, id));
    app.choose(&mut profile, id);
    assert_eq!(profile.script, alias);
    assert_eq!(profile.params[alias]["color"], "#1337aa");
    app.toggle_star(&mut profile, id);
    assert!(!app.favorite(&profile, id));
}

#[test]
fn legacy_colorpalette_profile_shows_only_the_primary_implementation() {
    let mut profile = Profile::default();
    let alias = "market:3ad92829a35a852113d39b736d9d37c2de88055171b273e91fbbfa27fba7f06d";
    profile.mode = 2;
    profile.script = alias.into();
    profile.params[alias] = json!({"gain": 53});
    profile.extra_favs.push(alias.into());
    let mut app = App::with_state(initial(profile.clone()));
    let id = app
        .ids(&profile)
        .into_iter()
        .find(|&i| app.selected_id(&profile, i))
        .unwrap();
    assert_eq!(app.thumbnail(id, None, 0).0, "Rainbow");
    assert_eq!(app.market.rows[id - EFFECTS.len() - 1].source, 3);
    assert!(app.favorite(&profile, id));
    app.filters.sources = vec![6];
    assert!(!app.ids(&profile).contains(&id));
    app.filters.sources = vec![3];
    assert!(app.ids(&profile).contains(&id));
    app.choose(&mut profile, id);
    assert_eq!(profile.script, alias);
    assert_eq!(profile.params[&profile.script]["gain"], 53);
    app.toggle_star(&mut profile, id);
    assert!(!app.favorite(&profile, id));
}
