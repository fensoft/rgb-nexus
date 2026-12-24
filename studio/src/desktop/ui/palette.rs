//! Gradient drafts are independent of both the active layer and saved swatches.
use super::*;
use rgb_hub::compositor::*;

mod panel;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(super) struct Editor {
    pub(super) active: bool,
    layer: usize,
    draft: Palette,
    selected: usize,
    page: usize,
    input: Option<Input>,
    deleting: Option<usize>,
    drag: Option<Drag>,
}

enum Input {
    Name(String),
    Hex(String),
}

#[derive(Clone, Copy)]
enum Drag {
    Stop { pointer: i32, at: u16 },
    Channel(usize),
}

const ROWS: usize = 4;
const LEFT: i32 = 236;
const TOP: i32 = 162;
const TRACK: i32 = LEFT + 41;

fn rgb(v: u32) -> [u8; 3] {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

fn scale(x: i32, width: i32, max: i32) -> i32 {
    (x.clamp(0, width) * max + width / 2) / width
}

fn ramp_width(layout: Layout) -> i32 {
    layout.w - LEFT - 344
}

fn starters() -> &'static [Palette] {
    static STARTERS: std::sync::OnceLock<[Palette; 3]> = std::sync::OnceLock::new();
    STARTERS.get_or_init(|| {
        let gradient = |name: &str, colors: [u32; 3]| Palette {
            name: name.into(),
            stops: [0, 500, 1000]
                .into_iter()
                .zip(colors)
                .map(|(at, v)| Stop { at, color: rgb(v) })
                .collect(),
        };
        [
            Palette::default(),
            gradient("Mango", [0xff3973, 0xff7432, 0xffe26e]),
            gradient("Lagoon", [0x122983, 0x008eef, 0x35ffd0]),
        ]
    })
}

impl Editor {
    pub(super) fn open(&mut self, mix: &Mix, index: usize) {
        *self = Self::default();
        if !mix.valid() {
            return;
        }
        let Some(layer) = mix.layers.get(index) else {
            return;
        };
        self.layer = index;
        self.active = true;
        if let Some(p) = &layer.palette {
            self.draft = p.clone();
            self.page = mix.palettes.iter().position(|v| v == p).unwrap_or(0) / ROWS;
        } else if let Source::Solid(color) = layer.source {
            self.draft.stops[0].color = color;
        }
    }

    fn name(&self) -> &str {
        match &self.input {
            Some(Input::Name(text)) => text.trim(),
            _ => &self.draft.name,
        }
    }

    fn incomplete_hex(&self) -> bool {
        matches!(&self.input, Some(Input::Hex(text)) if !text.is_empty())
    }

    fn finish_input(&mut self) {
        if let Some(Input::Name(text)) = self.input.take() {
            if !text.trim().is_empty() {
                self.draft.name = text.trim().into();
            }
        }
    }

    fn insert(&mut self, stop: Stop) {
        // A newly placed stop comes last at a hard edge. The indexed swatches
        // below the ramp can still select every stop at that position.
        self.selected = self.draft.stops.partition_point(|v| v.at <= stop.at);
        self.draft.stops.insert(self.selected, stop);
    }

    fn add(&mut self, at: u16) {
        if self.draft.stops.len() < MAX_STOPS {
            self.insert(Stop {
                at,
                color: self.draft.at(at),
            });
        }
    }

    fn reposition(&mut self, at: u16) {
        if self.draft.stops[self.selected].at != at {
            let mut stop = self.draft.stops.remove(self.selected);
            stop.at = at;
            self.insert(stop);
        }
    }

    fn remove(&mut self) {
        if self.draft.stops.len() > 2 {
            self.draft.stops.remove(self.selected);
            self.selected = self.selected.min(self.draft.stops.len() - 1);
        }
    }

    fn adjust(&mut self, width: i32, x: i32) {
        match self.drag {
            Some(Drag::Stop { pointer, at }) => {
                let delta = ((x - pointer) as f64 * 1000. / width as f64).round() as i32;
                self.reposition((i32::from(at) + delta).clamp(0, 1000) as u16);
            }
            Some(Drag::Channel(i)) => {
                self.draft.stops[self.selected].color[i] = scale(x - TRACK, width - 107, 255) as u8;
            }
            None => {}
        }
    }
}

enum Action {
    Add,
    Remove,
    Select(usize),
    Handle(usize),
    Ramp,
    Preset(u32),
    Channel(usize),
    Hex,
    Name,
    Save,
    Page(usize),
    Load(usize),
    Starter(usize),
    Delete(usize),
    Confirm(usize),
    Dismiss,
    Apply,
    Clear,
    Cancel,
}

impl App {
    pub(super) fn draw_palette(&self, c: &Canvas, p: &Profile) {
        self.palette.controls(self.layout, &p.mix, Some(c), None);
    }

    pub(super) fn palette_move(&mut self, x: i32, _y: i32) {
        if self.drag == 14 {
            self.palette.adjust(ramp_width(self.layout), x);
        }
    }

    pub(super) fn palette_click(&mut self, x: i32, y: i32) {
        use Action::*;
        let mut state = self.shared.lock().unwrap();
        let mix = &mut state.p.mix;
        let e = &mut self.palette;
        let action = e.controls(self.layout, mix, None, Some((x, y)));
        self.drag = -1;
        e.drag = None;
        e.deleting = None;
        // Disabled Save / Apply leave partial digits available for correction.
        // Choosing another control explicitly abandons the incomplete color.
        if action.is_none() && e.incomplete_hex() {
            return;
        }
        e.finish_input();
        let Some(action) = action else { return };
        let width = ramp_width(self.layout);
        match action {
            Add => {
                // Bisect the widest open interval, including the end margins.
                let mut start = 0;
                let mut gap = (0, 0);
                for at in e.draft.stops.iter().map(|s| s.at).chain([1000]) {
                    if at - start > gap.1 {
                        gap = (start, at - start);
                    }
                    start = at;
                }
                e.add(gap.0 + gap.1 / 2);
            }
            Remove => e.remove(),
            Select(i) => e.selected = i,
            Handle(i) => {
                e.selected = i;
                e.drag = Some(Drag::Stop {
                    pointer: x,
                    at: e.draft.stops[i].at,
                });
            }
            Ramp => {
                let at = scale(x - LEFT, width, 1000) as u16;
                e.add(at);
                e.drag = Some(Drag::Stop { pointer: x, at });
            }
            Preset(v) => e.draft.stops[e.selected].color = rgb(v),
            Channel(i) => {
                e.drag = Some(Drag::Channel(i));
                e.adjust(width, x);
            }
            Hex => e.input = Some(Input::Hex(String::new())),
            Name => e.input = Some(Input::Name(String::new())),
            Save => {
                let library = &mut Arc::make_mut(mix).palettes;
                let i = library
                    .iter()
                    .position(|v| v.name == e.draft.name)
                    .unwrap_or(library.len());
                if i < library.len() {
                    library[i] = e.draft.clone();
                } else if i < MAX_PALETTES {
                    library.push(e.draft.clone());
                }
                e.page = i / ROWS;
            }
            Page(i) => e.page = i,
            Load(i) | Starter(i) => {
                e.draft = if matches!(action, Load(_)) {
                    mix.palettes[i].clone()
                } else {
                    starters()[i].clone()
                };
                e.selected = 0;
            }
            Delete(i) => e.deleting = Some(i),
            Dismiss => {}
            Confirm(i) => {
                Arc::make_mut(mix).palettes.remove(i);
                e.page = e.page.min(mix.palettes.len().saturating_sub(1) / ROWS);
            }
            Apply | Clear => {
                if let Some(layer) = Arc::make_mut(mix).layers.get_mut(e.layer) {
                    if matches!(action, Apply) {
                        if matches!(layer.source, Source::Solid(_)) {
                            layer.source = Source::Gradient;
                        }
                        layer.palette = Some(e.draft.clone());
                    } else {
                        layer.palette = None;
                    }
                }
                e.active = false;
            }
            Cancel => e.active = false,
        }
        if e.drag.is_some() {
            self.drag = 14;
        }
    }

    pub(super) fn palette_key(&mut self, ch: char) -> bool {
        use slint::platform::Key as K;
        let is = |k: K| ch == char::from(k);
        let e = &mut self.palette;
        if is(K::Escape) {
            if e.input.take().is_none() && e.deleting.take().is_none() {
                e.active = false;
                self.drag = -1;
            }
        } else if is(K::Return) || is(K::Tab) {
            if !e.incomplete_hex() {
                e.finish_input();
            }
        } else if let Some(field) = &mut e.input {
            match field {
                Input::Hex(text) => {
                    if is(K::Backspace) {
                        text.pop();
                    } else if ch.is_ascii_hexdigit() {
                        text.push(ch.to_ascii_uppercase());
                        if text.len() == 6 {
                            // Only hex digits enter the input buffer.
                            e.draft.stops[e.selected].color =
                                rgb(u32::from_str_radix(text, 16).unwrap());
                            e.input = None;
                        }
                    }
                }
                Input::Name(text) => {
                    if is(K::Backspace) {
                        text.pop();
                    } else if !ch.is_control()
                        && !('\u{e000}'..='\u{f8ff}').contains(&ch)
                        && text.chars().count() < 40
                    {
                        text.push(ch);
                    }
                }
            }
        } else if self.drag < 0 && e.deleting.is_none() {
            if is(K::Delete) {
                e.remove();
            }
            if is(K::LeftArrow) || is(K::RightArrow) {
                let at = e.draft.stops[e.selected].at;
                e.reposition(if is(K::LeftArrow) {
                    at.saturating_sub(1)
                } else {
                    (at + 1).min(1000)
                });
            }
        }
        true
    }
}
