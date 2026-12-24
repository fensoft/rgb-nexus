//! Lighting: top-first stack, layer inspector and selection-to-mask workflow.
use super::*;
use rgb_hub::compositor::*;
use slint::platform::Key as K;

mod panel;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Default)]
enum View {
    #[default]
    Stack,
    Effects,
    Zones,
}

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Name,
    Hex,
}

#[derive(Default)]
pub(super) struct Layers {
    pub(super) open: bool,
    pub(super) selected: usize,
    pub(super) selection: std::collections::BTreeSet<(usize, usize)>,
    view: View,
    page: usize,
    input: Option<Field>,
    name: String,
    hex: String,
    slider: Option<Slider>,
}

#[derive(Clone, Copy)]
enum Slider {
    Speed,
    Opacity,
    Fade,
}

impl Slider {
    fn range(self) -> (i32, i32) {
        match self {
            Self::Speed => (10, 300),
            Self::Opacity => (0, 100),
            Self::Fade => (0, 5000),
        }
    }

    fn set(self, mix: &mut Mix, index: usize, dx: i32) {
        let (min, max) = self.range();
        let value = min + ((max - min) * dx.clamp(0, 230) + 115) / 230;
        match self {
            Self::Speed => mix.layers[index].speed = value as u16,
            Self::Opacity => mix.layers[index].opacity = value as u8,
            Self::Fade => mix.fade_ms = value as u32,
        }
    }
}

enum Action {
    Select(usize),
    Show(usize),
    Move(usize),
    Add,
    Copy,
    Remove,
    Page(usize),
    Browse(View),
    Source(Source),
    Mask(Option<String>),
    Input(Field),
    Save,
    Clear,
    Manage,
    Output,
    Palette,
    Slide(Slider),
    Blend(Blend),
}

fn rgb(color: u32) -> [u8; 3] {
    [(color >> 16) as u8, (color >> 8) as u8, color as u8]
}

impl Layers {
    fn index(&self, p: &Profile) -> usize {
        self.selected.min(p.mix.layers.len() - 1)
    }

    fn rows(layout: Layout) -> usize {
        // Keep the footer and page arrows visible even on short, wide displays.
        ((layout.h - 146 - layout.bar() - 50) / 50).max(1) as usize
    }

    fn focus(&mut self, index: usize) {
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
    pub(super) fn draw_layers(&self, c: &Canvas, p: &Profile) {
        self.layers.controls(self.layout, p, Some(c), None);
    }

    pub(super) fn layers_click(&mut self, x: i32, y: i32, _ctrl: bool) {
        let mut state = self.shared.lock().unwrap();
        let p = &mut state.p;
        let editor = &mut self.layers;
        let i = editor.index(p);
        let hit = editor.controls(self.layout, p, None, Some((x, y)));
        if editor.input.take() == Some(Field::Hex) {
            editor.apply_hex(p);
        }
        let Some(action) = hit else { return };
        let n = p.mix.layers.len();
        match action {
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
                let new = if matches!(action, Action::Copy) {
                    p.mix.layers[i].clone()
                } else {
                    Layer {
                        source: Source::Solid(rgb(MINT)),
                        ..Layer::default()
                    }
                };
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
            Action::Page(page) => editor.page = page,
            Action::Browse(view) => {
                if editor.view == view || view == View::Stack {
                    editor.focus(i);
                } else {
                    editor.view = view;
                    editor.page = 0;
                }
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
            Action::Output => Arc::make_mut(&mut p.scene).enabled = !p.scene.enabled,
            Action::Palette => self.palette.open(&p.mix, i),
            Action::Slide(slider) => {
                self.drag = 13;
                editor.slider = Some(slider);
                slider.set(Arc::make_mut(&mut p.mix), i, x - self.layout.panel() - 14);
            }
            Action::Blend(blend) => Arc::make_mut(&mut p.mix).layers[i].blend = blend,
        }
    }

    pub(super) fn layers_move(&mut self, x: i32, _y: i32) {
        if self.drag == 13 {
            if let Some(slider) = self.layers.slider {
                let mut state = self.shared.lock().unwrap();
                let i = self.layers.index(&state.p);
                slider.set(
                    Arc::make_mut(&mut state.p.mix),
                    i,
                    x - self.layout.panel() - 14,
                );
            }
        }
    }

    pub(super) fn layers_key(&mut self, ch: char) -> bool {
        let editor = &mut self.layers;
        let Some(field) = editor.input else {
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
