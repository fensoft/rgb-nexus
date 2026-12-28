//! Layer-local browsing never changes the Lighting library's filters or base effect.
use super::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Filter {
    #[default]
    All,
    Installed,
    Audio,
    Reactive,
    Native,
}

#[derive(Clone, Copy)]
pub(super) enum Choice {
    Installed(usize),
    Native(usize),
    Interactive(Interactive),
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Interactive {
    Keyboard(Reaction),
    Screen,
}

impl Interactive {
    pub(super) fn from_source(source: &Source) -> Option<Self> {
        match source {
            Source::Reactive(kind) => Some(Self::Keyboard(*kind)),
            Source::Screen(_) => Some(Self::Screen),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Keyboard(Reaction::Typing) => "Frappe",
            Self::Keyboard(Reaction::Ripple) => "Onde",
            Self::Keyboard(Reaction::Heatmap) => "Carte de chaleur",
            Self::Keyboard(Reaction::Echo) => "Échos",
            Self::Keyboard(Reaction::Cross) => "Croix",
            Self::Keyboard(Reaction::Comet) => "Comète",
            Self::Keyboard(Reaction::Rain) => "Pluie",
            Self::Keyboard(Reaction::Nova) => "Nova",
            Self::Keyboard(Reaction::Frost) => "Givre",
            Self::Keyboard(Reaction::Embers) => "Braises",
            Self::Keyboard(Reaction::Prism) => "Prisme",
            Self::Keyboard(Reaction::Diamond) => "Losange",
            Self::Keyboard(Reaction::Orbit) => "Orbite",
            Self::Keyboard(Reaction::Sweep) => "Balayage",
            Self::Keyboard(Reaction::Lightning) => "Éclair",
            Self::Keyboard(Reaction::Halo) => "Halo",
            Self::Keyboard(Reaction::Sonar) => "Sonar",
            Self::Keyboard(Reaction::Tidal) => "Marée",
            Self::Keyboard(Reaction::Shockwave) => "Onde de choc",
            Self::Keyboard(Reaction::Hourglass) => "Sablier",
            Self::Keyboard(Reaction::Spiral) => "Spirale",
            Self::Keyboard(Reaction::Whirlpool) => "Tourbillon",
            Self::Keyboard(Reaction::Portal) => "Portail",
            Self::Keyboard(Reaction::Radar) => "Balise",
            Self::Keyboard(Reaction::Vortex) => "Vortex",
            Self::Keyboard(Reaction::Square) => "Carré",
            Self::Keyboard(Reaction::Hexagon) => "Hexagone",
            Self::Keyboard(Reaction::Triangle) => "Triangle",
            Self::Keyboard(Reaction::Starburst) => "Étoile",
            Self::Keyboard(Reaction::Pinwheel) => "Moulin",
            Self::Keyboard(Reaction::Petals) => "Pétales",
            Self::Keyboard(Reaction::Snowflake) => "Flocon",
            Self::Keyboard(Reaction::Heart) => "Cœur",
            Self::Keyboard(Reaction::Butterfly) => "Papillon",
            Self::Keyboard(Reaction::Infinity) => "Infini",
            Self::Keyboard(Reaction::TwinJets) => "Jets jumeaux",
            Self::Keyboard(Reaction::Boomerang) => "Boomerang",
            Self::Keyboard(Reaction::Corkscrew) => "Hélice",
            Self::Keyboard(Reaction::Zigzag) => "Zigzag",
            Self::Keyboard(Reaction::Laser) => "Laser",
            Self::Keyboard(Reaction::Railgun) => "Canon",
            Self::Keyboard(Reaction::Slingshot) => "Fronde",
            Self::Keyboard(Reaction::Ricochet) => "Ricochet",
            Self::Keyboard(Reaction::Zipper) => "Fermeture",
            Self::Keyboard(Reaction::Pendulum) => "Balancier",
            Self::Keyboard(Reaction::Fireflies) => "Lucioles",
            Self::Keyboard(Reaction::Volcano) => "Volcan",
            Self::Keyboard(Reaction::Fountain) => "Fontaine",
            Self::Keyboard(Reaction::Waterfall) => "Cascade",
            Self::Keyboard(Reaction::Snowfall) => "Neige",
            Self::Keyboard(Reaction::Aurora) => "Aurore",
            Self::Keyboard(Reaction::Blossom) => "Floraison",
            Self::Keyboard(Reaction::SolarFlare) => "Éruption",
            Self::Keyboard(Reaction::Wind) => "Rafale",
            Self::Keyboard(Reaction::MeteorShower) => "Météores",
            Self::Keyboard(Reaction::Pixels) => "Pixels",
            Self::Keyboard(Reaction::Checker) => "Damier",
            Self::Keyboard(Reaction::Barcode) => "Code-barres",
            Self::Keyboard(Reaction::Glitch) => "Parasites",
            Self::Keyboard(Reaction::Matrix) => "Matrice de LED",
            Self::Keyboard(Reaction::Binary) => "Binaire",
            Self::Keyboard(Reaction::Circuit) => "Circuit",
            Self::Keyboard(Reaction::Equalizer) => "Égaliseur",
            Self::Keyboard(Reaction::Scanline) => "Balayage CRT",
            Self::Keyboard(Reaction::Synthwave) => "Synthwave",
            Self::Screen => "Ambilight",
        }
    }

    pub(super) fn family(self) -> &'static str {
        match self {
            Self::Keyboard(_) => "Activité clavier",
            Self::Screen => "Capture d’écran",
        }
    }
}

#[derive(Default)]
pub(super) struct Picker {
    pub(super) filter: Filter,
    pub(super) query: String,
    needle: String,
    native_needle: String,
}

impl Picker {
    pub(super) fn update_search(&mut self) {
        self.needle = self.query.trim().to_lowercase();
        self.native_needle = self.needle.replace(' ', "-");
    }

    // Keep only row indices. Resolve names and previews only for visible results,
    // and don't cache indices across Marketplace installs/removals.
    pub(super) fn choices<'a>(
        &'a self,
        market: &'a market::Market,
    ) -> impl Iterator<Item = Choice> + Clone + 'a {
        let filter = self.filter;
        let query = self.needle.as_str();
        let native_query = self.native_needle.as_str();
        let scripts = |builtin: bool| {
            market.rows.iter().enumerate().filter_map(move |(i, row)| {
                if row.native != builtin {
                    return None;
                }
                if (filter == Filter::Native && !row.native)
                    || (filter == Filter::Installed && row.native)
                {
                    return None;
                }
                let id = row.local.as_deref().filter(|id| !id.is_empty())?;
                if (filter == Filter::Audio && row.category != market::Category::Audio)
                    || (filter == Filter::Reactive && row.category != market::Category::Reactive)
                {
                    return None;
                }
                (query.is_empty()
                    || id.eq_ignore_ascii_case(query)
                    || row.visible_variants().any(|r| r.search.contains(query)))
                .then_some(Choice::Installed(i))
            })
        };
        let native = EFFECTS.iter().enumerate().filter_map(move |(i, fx)| {
            (matches!(filter, Filter::All | Filter::Native) && fx.id.contains(native_query))
                .then_some(Choice::Native(i))
        });
        let interactive = [
            (
                Interactive::Keyboard(Reaction::Typing),
                "typing frappe clavier keyboard",
            ),
            (
                Interactive::Keyboard(Reaction::Ripple),
                "ripple onde clavier keyboard",
            ),
            (
                Interactive::Keyboard(Reaction::Heatmap),
                "heatmap heat map carte de chaleur clavier keyboard",
            ),
            (Interactive::Screen, "ambilight capture écran ecran screen"),
        ]
        .into_iter()
        .filter_map(move |(kind, aliases)| {
            (matches!(filter, Filter::All | Filter::Native | Filter::Reactive)
                && (aliases.contains(query)
                    || tr(kind.name()).to_lowercase().contains(query)
                    || tr(kind.family()).to_lowercase().contains(query)))
            .then_some(Choice::Interactive(kind))
        });
        // Keep installed scripts and the original first page easy to reach.
        // All keyboard presets are also available directly from Typing.
        let more = Reaction::ALL
            .into_iter()
            .skip(3)
            .filter_map(move |reaction| {
                let kind = Interactive::Keyboard(reaction);
                (matches!(filter, Filter::All | Filter::Native | Filter::Reactive)
                    && (query.is_empty()
                        || tr(kind.name()).to_lowercase().contains(query)
                        || tr(kind.family()).to_lowercase().contains(query)
                        || format!("{reaction:?}").to_lowercase().contains(query)
                        || "typing keyboard".contains(query)))
                .then_some(Choice::Interactive(kind))
            });
        // When searching, keep keyboard variants ahead of equally named
        // ambient effects (e.g. Fireflies). Do not bury the original catalog
        // behind sixty-five reactions when just browsing.
        let searching = !query.is_empty();
        interactive
            .chain(more.clone().take(if searching { usize::MAX } else { 0 }))
            .chain(scripts(false))
            .chain(native)
            .chain(scripts(true))
            .chain(more.take(if searching { 0 } else { usize::MAX }))
    }
}

impl App {
    pub(in super::super) fn assign_script(&mut self, id: String) {
        let mut state = self.shared.lock().unwrap();
        let p = &mut state.p;
        let i = self.layers.index(p);
        if !matches!(&p.mix.layers[i].source, Source::Script { id: current, .. } if current == &id)
        {
            let source = Source::Script {
                instance: p.mix.next_instance(),
                params: script_params(&p.params[&id]),
                id,
            };
            Arc::make_mut(&mut p.mix).layers[i].source = source;
        }
        self.layers.focus(i);
    }

    pub(super) fn choose_layer_effect(&mut self, choice: Choice) {
        match choice {
            Choice::Installed(row) => {
                let id = {
                    let state = self.shared.lock().unwrap();
                    let p = &state.p;
                    let row = &self.market.rows[row];
                    match &p.mix.layers[self.layers.index(p)].source {
                        Source::Script { id, .. } if row.installed_as(id) => Some(id.clone()),
                        _ => row.playback_id(p).map(str::to_owned),
                    }
                };
                if let Some(id) = id {
                    self.assign_script(id);
                }
            }
            Choice::Native(effect) => {
                let mut state = self.shared.lock().unwrap();
                let i = self.layers.index(&state.p);
                Arc::make_mut(&mut state.p.mix).layers[i].source =
                    Source::Native(EFFECTS[effect].id.into());
                self.layers.focus(i);
            }
            Choice::Interactive(kind) => {
                let mut state = self.shared.lock().unwrap();
                let i = self.layers.index(&state.p);
                if !state.p.is_manual() && matches!(kind, Interactive::Keyboard(_)) {
                    state.enable_typing_output();
                    Arc::make_mut(&mut state.p.mix).layers[i].visible = true;
                }
                // Reselecting the same source opens settings without resetting a crop or blend.
                if Interactive::from_source(&state.p.mix.layers[i].source) != Some(kind) {
                    let layer = &mut Arc::make_mut(&mut state.p.mix).layers[i];
                    (layer.source, layer.blend) = match kind {
                        Interactive::Keyboard(reaction) => (
                            Source::Reactive(reaction),
                            if matches!(layer.source, Source::Reactive(_)) {
                                layer.blend
                            } else {
                                Blend::Add
                            },
                        ),
                        Interactive::Screen => (Source::Screen(Screen::default()), Blend::Normal),
                    };
                }
                self.layers.focus(i);
                self.layers.view = View::Interactive;
                drop(state);
                if kind == Interactive::Screen {
                    self.refresh_screens = true;
                } else {
                    self.test_reaction();
                }
            }
        }
    }

    pub(super) fn layer_search_key(&mut self, ch: char) -> bool {
        let is = |k: K| ch == char::from(k);
        let editor = &mut self.layers;
        editor.import_error = None;
        if is(K::Escape) {
            editor.focus(editor.selected);
        } else if is(K::Tab) {
            editor.input = None;
        } else if is(K::Return)
            || is(K::PageUp)
            || is(K::PageDown)
            || is(K::LeftArrow)
            || is(K::RightArrow)
        {
            let mut choices = editor.picker.choices(&self.market);
            let size = Layers::rows(self.layout) * self.layout.cols() as usize;
            let last = choices.clone().count().saturating_sub(1) / size;
            let page = editor.page.min(last);
            if is(K::Return) {
                let choice = choices.nth(page * size);
                drop(choices);
                if let Some(choice) = choice {
                    self.choose_layer_effect(choice);
                }
            } else if is(K::PageUp) || is(K::LeftArrow) {
                editor.page = page.saturating_sub(1);
            } else {
                editor.page = (page + 1).min(last);
            }
        } else {
            if is(K::Backspace) {
                editor.picker.query.pop();
            } else if !ch.is_control()
                && !('\u{e000}'..='\u{f8ff}').contains(&ch)
                && editor.picker.query.chars().count() < 128
            {
                editor.picker.query.push(ch);
            } else {
                return true;
            }
            editor.picker.update_search();
            editor.page = 0;
        }
        true
    }
}
