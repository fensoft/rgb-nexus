//! The automation editor keeps only temporary input. The runtime validates
//! and persists accepted actions; opening a tab never applies a rule.
use super::*;
use crate::desktop::automation::{self, Action, Automation, Config, Hotkey};

mod panel;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Profiles,
    Apps,
    Schedule,
    Startup,
    Shortcuts,
}

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Name,
    App,
    Day,
    Night,
    Dim,
    Level,
    Off,
}

enum Command {
    Tab(Tab),
    Page(usize),
    Focus(Field),
    LastApp,
    Target(String),
    Slot(usize),
    Edit(Hotkey),
    Submit,
    Confirm(Action),
    Accept,
    Cancel,
    Run(Action),
}

#[derive(Default)]
pub(super) struct Editor {
    tab: Tab,
    page: usize,
    focus: Option<Field>,
    text: String,
    target: String,
    prompt: Option<Action>,
    pending: Option<Profile>,
    slot: usize,
    draft: Option<Hotkey>,
}

fn library_top(tab: Tab) -> i32 {
    if tab == Tab::Profiles {
        184
    } else {
        122
    }
}

fn rows(l: Layout, tab: Tab) -> usize {
    let list = library_top(tab) + 120;
    ((l.h - list - 102) / 60).max(1) as usize
}

impl Editor {
    fn submit(&mut self, cfg: &Config) -> Option<Action> {
        let value = self.text.trim();
        if value.is_empty() {
            return None;
        }
        match self.tab {
            Tab::Profiles => {
                let save = Action::Save(value.into());
                if cfg.profiles.contains_key(value) {
                    self.prompt = Some(save);
                    self.focus = None;
                    None
                } else {
                    Some(save)
                }
            }
            Tab::Apps => Some(Action::Bind(value.into(), self.target.clone())),
            Tab::Schedule => self.focus?.parse(cfg, value),
            _ => None,
        }
    }

    fn handle(&mut self, cmd: Command, a: &Automation) -> Option<Action> {
        use Command::*;
        match cmd {
            Tab(tab) => {
                *self = Self {
                    tab,
                    ..Default::default()
                }
            }
            Page(page) => self.page = page,
            Focus(field) => {
                if !matches!(field, Field::App | Field::Name) {
                    self.text.clear();
                }
                self.focus = Some(field);
            }
            LastApp => {
                self.text.clone_from(&a.last_app);
                self.focus = Some(Field::App);
            }
            Target(name) => self.target = name,
            Slot(slot) => {
                self.slot = slot;
                self.draft = None;
            }
            Edit(key) => self.draft = Some(key),
            Submit => return self.submit(&a.config),
            Confirm(action) => {
                self.prompt = Some(action);
                self.focus = None;
            }
            Accept => return self.prompt.take(),
            Cancel => {
                self.prompt = None;
                self.pending = None;
                self.focus = None;
                self.text.clear();
                self.draft = None;
            }
            Run(action) => return Some(action),
        }
        None
    }
}

impl App {
    pub(super) fn draw_routines(&self, c: &Canvas, p: &Profile) {
        self.routine_controls(Some(c), None, p.level);
    }

    pub(super) fn routines_click(&mut self, x: i32, y: i32) {
        if let Some(cmd) = self.routine_controls(None, Some((x, y)), 0) {
            self.routine_command(cmd);
        }
    }

    fn routine_command(&mut self, cmd: Command) {
        let Some(action) = self.routines.handle(cmd, &self.automation) else {
            if matches!(self.routines.prompt, Some(Action::Save(_)))
                && self.routines.pending.is_none()
            {
                // A schedule can change while the confirmation is on screen.
                self.routines.pending = Some(self.shared.lock().unwrap().p.clone());
            }
            return;
        };
        // Find the correct page in the sorted library after adding a row.
        let saved = match &action {
            Action::Save(name) => Some(name.clone()),
            Action::Bind(id, _) => Some(id.to_lowercase()),
            _ => None,
        };
        if let Some(snapshot) = self.routines.pending.take() {
            self.automate_from(action, &snapshot);
        } else {
            self.automate(action);
        }
        let editor = &mut self.routines;
        let cfg = &self.automation.config;
        if let Some(key) = saved {
            let index = if editor.tab == Tab::Profiles {
                cfg.profiles.keys().position(|name| name == &key)
            } else {
                cfg.apps.keys().position(|id| id == &key)
            };
            let Some(index) = index else { return };
            editor.page = index / rows(self.layout, editor.tab);
        }
        editor.focus = None;
        editor.text.clear();
        editor.draft = None;
    }

    pub(super) fn routines_key(&mut self, ch: char) -> bool {
        use slint::platform::Key;
        let editor = &mut self.routines;
        if ch == char::from(Key::Escape) {
            if editor.focus.is_none() && editor.prompt.is_none() && editor.draft.is_none() {
                return false;
            }
            self.routine_command(Command::Cancel);
        } else if editor.prompt.is_some() {
            // Require a distinct click on Confirm, not a held Return key.
        } else if let Some(field) = editor.focus {
            if ch == char::from(Key::Return) {
                self.routine_command(Command::Submit);
            } else if ch == char::from(Key::Backspace) {
                editor.text.pop();
            } else if !ch.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&ch) {
                let limit = match field {
                    Field::Name => 40,
                    Field::App => 255,
                    Field::Day | Field::Night if ch == ':' || ch.is_ascii_digit() => 5,
                    _ if ch.is_ascii_digit() => 4,
                    _ => 0,
                };
                if editor.text.chars().count() < limit {
                    editor.text.push(ch);
                }
            }
        } else {
            return false;
        }
        true
    }
}
