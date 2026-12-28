//! Lighting: top-first stack, layer inspector and selection-to-mask workflow.
use super::*;
use rgb_hub::compositor::*;
use slint::platform::Key as K;

pub(super) mod panel;
mod typing;
use typing::{reaction_group, GROUPS};
mod picker;
use picker::{Choice, Filter, Interactive, Picker};
pub(super) fn reaction_name(kind: Reaction) -> &'static str {
    Interactive::Keyboard(kind).name()
}
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Default)]
enum View {
    #[default]
    Stack,
    Effects,
    Interactive,
    Zones,
}

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Name,
    Hex,
    Search,
}

#[derive(Default)]
pub(super) struct Layers {
    pub(super) open: bool,
    pub(super) selected: usize,
    pub(super) selection: std::collections::BTreeSet<(usize, usize)>,
    pub(super) import_error: Option<String>,
    view: View,
    reaction_group: Option<usize>,
    page: usize,
    picker: Picker,
    input: Option<Field>,
    name: String,
    hex: String,
    slider: Option<Track>,
}

#[derive(Clone, Copy)]
struct Track {
    key: Slider,
    x: i32,
    width: i32,
}

#[derive(Clone, Copy)]
enum Slider {
    Speed,
    Intensity,
    Opacity,
    Fade,
    Region(usize),
    Fps,
    Smoothing,
}

impl Slider {
    fn range(self) -> (i32, i32) {
        match self {
            Self::Speed => (10, 300),
            Self::Opacity | Self::Intensity | Self::Smoothing => (0, 100),
            Self::Fade => (0, 5000),
            Self::Region(0 | 1) => (0, 99),
            Self::Region(_) => (1, 100),
            Self::Fps => (1, 60),
        }
    }
}

impl Track {
    fn set(self, mix: &mut Mix, index: usize, x: i32) {
        let (min, max) = self.key.range();
        let dx = (x - self.x).clamp(0, self.width);
        let value = min + ((max - min) * dx + self.width / 2) / self.width;
        match self.key {
            Slider::Speed => mix.layers[index].speed = value as u16,
            Slider::Opacity | Slider::Intensity => mix.layers[index].opacity = value as u8,
            Slider::Fade => mix.fade_ms = value as u32,
            key => {
                let Source::Screen(screen) = &mut mix.layers[index].source else {
                    return;
                };
                match key {
                    Slider::Region(k) => {
                        let r = &mut screen.region;
                        r[k] = value as u8;
                        // Moving an origin can shrink its extent, but never past one percent.
                        let axis = k % 2;
                        r[axis + 2] = r[axis + 2].min(100 - r[axis]);
                    }
                    Slider::Fps => screen.fps = value as u8,
                    Slider::Smoothing => screen.smoothing = value as u8,
                    _ => unreachable!(),
                }
            }
        }
    }
}

enum Action {
    EditBase,
    TestReaction,
    NoReaction,
    ReactionGroup(usize),
    SearchPage(i32),
    Select(usize),
    Show(usize),
    Move(usize),
    Add,
    Copy,
    Remove,
    Page(usize),
    Browse(View),
    Filter(Filter),
    Effect(Choice),
    Import,
    Settings,
    ResetSearch,
    Source(Source),
    Mask(Option<String>),
    Input(Field),
    Save,
    Clear,
    Manage,
    Palette,
    Slide(Track),
    KeyboardAccess,
    ScreenAccess,
    RefreshScreens,
    Monitor(usize),
    Edges(bool),
    Blend(Blend),
}

fn rgb(color: u32) -> [u8; 3] {
    [(color >> 16) as u8, (color >> 8) as u8, color as u8]
}

impl Layers {
    pub(super) fn show_stack(&mut self) {
        self.open = true;
        self.focus(self.selected);
    }

    pub(super) fn close(&mut self) {
        // Keep the selected layer when browsing the Effects library.
        *self = Self {
            selected: self.selected,
            ..Default::default()
        };
    }

    fn index(&self, p: &Profile) -> usize {
        self.selected.min(p.mix.layers.len() - 1)
    }

    fn rows(layout: Layout) -> usize {
        // Keep the footer and page arrows visible even on short, wide displays.
        ((layout.h - 146 - layout.bar() - 50) / 50).max(1) as usize
    }

    fn focus(&mut self, index: usize) {
        self.reaction_group = None;
        self.input = None;
        self.import_error = None;
        self.view = View::Stack;
        self.selected = index;
        self.page = 0;
    }

    fn issue(&self, p: &Profile) -> Option<&'static str> {
        if self.name.trim().is_empty() || self.selection.is_empty() {
            return None;
        }
        if p.scene.zones.named.contains_key(self.name.trim()) {
            return Some("Nom déjà utilisé");
        }
        if self.selection.iter().any(|&(i, led)| {
            !p.scene
                .items
                .get(i)
                .is_some_and(|item| !item.hidden && led < item.count)
        }) {
            return Some("Sélection invalide");
        }
        None
    }

    fn save_zone(&mut self, p: &mut Profile) {
        let name = self.name.trim();
        if self.selection.is_empty() || name.is_empty() || self.issue(p).is_some() {
            self.input = Some(Field::Name);
            return;
        }
        let i = self.index(p);
        Arc::make_mut(&mut p.scene)
            .zones
            .named
            .insert(name.into(), std::mem::take(&mut self.selection));
        Arc::make_mut(&mut p.mix).layers[i].zone = Some(name.into());
        self.name.clear();
        self.input = None;
        self.focus(i);
    }

    fn apply_hex(&mut self, p: &mut Profile) -> bool {
        if self.hex.len() != 6 {
            return false;
        }
        let i = self.index(p);
        if let Ok(value) = u32::from_str_radix(&self.hex, 16) {
            Arc::make_mut(&mut p.mix).layers[i].source = Source::Solid(rgb(value));
        }
        true
    }
}

impl App {
    pub(super) fn focus_layer(&mut self, index: usize) {
        self.layers = Layers::default();
        self.layers.open = true;
        self.layers.focus(index);
    }

    pub(super) fn draw_layers(&self, c: &Canvas, p: &Profile) {
        let frames = self.shared.lock().unwrap().layer_frames.clone();
        self.layers.controls(self, p, Some(&frames), Some(c), None);
    }

    pub(super) fn layers_click(&mut self, x: i32, y: i32, _ctrl: bool) {
        let mut state = self.shared.lock().unwrap();
        let p = &mut state.p;
        let hit = self.layers.controls(self, p, None, None, Some((x, y)));
        let editor = &mut self.layers;
        let i = editor.index(p);
        editor.import_error = None;
        if editor.input.take() == Some(Field::Hex) {
            editor.apply_hex(p);
        }
        let Some(action) = hit else { return };
        let n = p.mix.layers.len();
        match action {
            Action::EditBase => {
                drop(state);
                self.layers.close();
                self.hover = -1;
                self.sync_page();
            }
            Action::TestReaction => {
                drop(state);
                self.test_reaction();
            }
            Action::NoReaction => {
                // Keep speed, intensity and palette for the next selection.
                Arc::make_mut(&mut p.mix).layers[i].visible = false;
                state.pulses = Default::default();
            }
            Action::ReactionGroup(group) => editor.reaction_group = Some(group),
            Action::SearchPage(step) => self.search.turn(step),
            Action::Select(index) => editor.focus(index),
            Action::Show(index) => {
                let layer = &mut Arc::make_mut(&mut p.mix).layers[index];
                layer.visible = !layer.visible;
            }
            Action::Move(index) => {
                Arc::make_mut(&mut p.mix).layers.swap(i, index);
                editor.focus(index);
            }
            Action::Add | Action::Copy if n < MAX_LAYERS => {
                let mut new = if matches!(action, Action::Copy) {
                    p.mix.layers[i].clone()
                } else {
                    Layer {
                        source: Source::Solid(rgb(MINT)),
                        ..Layer::default()
                    }
                };
                if let Source::Script { instance, .. } = &mut new.source {
                    *instance = p.mix.next_instance();
                }
                Arc::make_mut(&mut p.mix).layers.insert(i + 1, new);
                editor.focus(i + 1);
            }
            Action::Remove if n > 1 => {
                Arc::make_mut(&mut p.mix).layers.remove(i);
                editor.focus(i.min(n - 2));
            }
            Action::Remove | Action::Add | Action::Copy => {}
            Action::Page(page) if editor.view == View::Stack => {
                editor.focus(n - 1 - page * Layers::rows(self.layout))
            }
            Action::Page(page) => {
                editor.page = page;
                if editor.view == View::Effects {
                    editor.input = Some(Field::Search);
                }
            }
            Action::Browse(view) => {
                if editor.view == view || view == View::Stack {
                    editor.focus(i);
                } else {
                    editor.view = view;
                    editor.page = 0;
                    if view == View::Effects {
                        editor.picker = Picker::default();
                        editor.input = Some(Field::Search);
                    } else if view == View::Interactive
                        && matches!(p.mix.layers[i].source, Source::Screen(_))
                    {
                        self.refresh_screens = true;
                    }
                }
            }
            Action::Effect(choice) => {
                drop(state);
                self.choose_layer_effect(choice);
            }
            Action::Filter(filter) => {
                editor.picker.filter = filter;
                editor.page = 0;
                editor.input = Some(Field::Search);
            }
            Action::ResetSearch => {
                editor.picker.query.clear();
                editor.picker.update_search();
                editor.page = 0;
                editor.input = Some(Field::Search);
            }
            Action::Settings => {
                self.layer_settings = true;
                if editor.view == View::Effects {
                    editor.input = Some(Field::Search);
                }
            }
            Action::Import => {
                self.import_layer = true;
                editor.input = Some(Field::Search);
            }
            Action::Source(source) => {
                let l = &mut Arc::make_mut(&mut p.mix).layers[i];
                match source {
                    Source::Gradient => {
                        l.palette.get_or_insert_with(Palette::default);
                    }
                    Source::Solid(_) => l.palette = None,
                    _ => {}
                }
                l.source = source;
                editor.focus(i);
            }
            Action::Mask(zone) => {
                Arc::make_mut(&mut p.mix).layers[i].zone = zone;
                editor.focus(i);
            }
            Action::Input(field) => {
                editor.input = Some(field);
                editor.hex.clear();
            }
            Action::Save => editor.save_zone(p),
            Action::Clear => {
                editor.selection.clear();
                editor.name.clear();
            }
            Action::Manage => {
                editor.selection.clear();
                editor.name.clear();
                editor.focus(i);
                self.tab = 1;
                self.stage.open = true;
                self.stage.tool = stage::Tool::Zones;
            }
            Action::Palette => self.palette.open(&p.mix, i),
            Action::Slide(slider) => {
                self.drag = 13;
                editor.slider = Some(slider);
                slider.set(Arc::make_mut(&mut p.mix), i, x);
            }
            Action::KeyboardAccess => self.keyboard_enabled = !self.keyboard_enabled,
            Action::ScreenAccess => self.screen_enabled = !self.screen_enabled,
            Action::RefreshScreens => self.refresh_screens = true,
            Action::Monitor(_) | Action::Edges(_) => {
                if let Source::Screen(screen) = &mut Arc::make_mut(&mut p.mix).layers[i].source {
                    match action {
                        Action::Monitor(n) => screen.display.clone_from(&self.screen_list[n].0),
                        Action::Edges(edges) => screen.edges = edges,
                        _ => unreachable!(),
                    }
                }
            }
            Action::Blend(blend) => Arc::make_mut(&mut p.mix).layers[i].blend = blend,
        }
    }

    pub(super) fn layers_move(&mut self, x: i32, _y: i32) {
        if self.drag == 13 {
            if let Some(slider) = self.layers.slider {
                let mut state = self.shared.lock().unwrap();
                let i = self.layers.index(&state.p);
                slider.set(Arc::make_mut(&mut state.p.mix), i, x);
            }
        }
    }

    pub(super) fn layers_key(&mut self, ch: char) -> bool {
        if self.typing_active(&self.shared.lock().unwrap().p) {
            if ch == char::from(K::Escape) {
                self.layers.close();
                return true;
            }
            if ch == ' ' {
                return true;
            }
        }
        if self.layers.input == Some(Field::Search) {
            return self.layer_search_key(ch);
        }
        let editor = &mut self.layers;
        let Some(field) = editor.input else {
            if editor.view == View::Interactive
                && [K::LeftArrow, K::PageUp, K::RightArrow, K::PageDown]
                    .into_iter()
                    .any(|k| char::from(k) == ch)
            {
                let g = self.shared.lock().unwrap();
                if let Source::Reactive(kind) = g.p.mix.layers[editor.index(&g.p)].source {
                    let group = editor
                        .reaction_group
                        .unwrap_or_else(|| reaction_group(kind));
                    let step = if ch == char::from(K::LeftArrow) || ch == char::from(K::PageUp) {
                        -1
                    } else {
                        1
                    };
                    if !g.p.is_manual() && !self.search.typing.trim().is_empty() {
                        self.search.turn(step);
                        return true;
                    }
                    editor.reaction_group =
                        Some((group as i32 + step).rem_euclid(GROUPS.len() as i32) as usize);
                    return true;
                }
            }
            if ch == char::from(K::Escape) && editor.view != View::Stack {
                let state = self.shared.lock().unwrap();
                editor.focus(editor.index(&state.p));
                return true;
            }
            return false;
        };
        if ch == char::from(K::Escape) {
            editor.input = None;
        } else if ch == char::from(K::Return) || ch == char::from(K::Tab) {
            let mut state = self.shared.lock().unwrap();
            match field {
                Field::Name if ch == char::from(K::Return) => editor.save_zone(&mut state.p),
                Field::Hex if !editor.apply_hex(&mut state.p) => {}
                _ => editor.input = None,
            }
        } else if ch == char::from(K::Backspace) {
            match field {
                Field::Hex => editor.hex.pop(),
                Field::Name => editor.name.pop(),
                Field::Search => unreachable!(),
            };
        } else if field == Field::Hex {
            if ch.is_ascii_hexdigit() && editor.hex.len() < 6 {
                editor.hex.push(ch.to_ascii_uppercase());
            }
        } else if !ch.is_control()
            && !('\u{e000}'..='\u{f8ff}').contains(&ch)
            && editor.name.chars().count() < 128
        {
            editor.name.push(ch);
        }
        true
    }
}
