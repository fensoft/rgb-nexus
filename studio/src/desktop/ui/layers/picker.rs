//! Layer-local browsing never changes the Lighting library's filters or base effect.
use super::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Filter {
    #[default]
    All,
    Installed,
    Native,
}

#[derive(Clone, Copy)]
pub(super) enum Choice {
    Installed(usize),
    Native(usize),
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
        let rows = if filter == Filter::Native {
            &[][..]
        } else {
            market.rows.as_slice()
        };
        let installed = rows.iter().enumerate().filter_map(move |(i, row)| {
            let id = row.local.as_deref().filter(|id| !id.is_empty())?;
            (query.is_empty()
                || id.eq_ignore_ascii_case(query)
                || row.variants().any(|r| r.search.contains(query)))
            .then_some(Choice::Installed(i))
        });
        let native = EFFECTS.iter().enumerate().filter_map(move |(i, fx)| {
            (filter != Filter::Installed && fx.id.contains(native_query))
                .then_some(Choice::Native(i))
        });
        installed.chain(native)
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
                if let Some(id) = self.market.rows[row].local.clone() {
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
