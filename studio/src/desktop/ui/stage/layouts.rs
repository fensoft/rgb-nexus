//! A layout is a named snapshot of the workspace, never an effect profile.
use super::*;
use std::cell::OnceCell;

mod panel;
pub(super) mod storage;
use storage::*;
#[cfg(test)]
mod tests;

const PRESETS: [&str; 4] = ["Gaming", "Bureau", "Ambilight", "Sim Racing"];
const PAGE: usize = 4;

#[derive(Clone, Copy, PartialEq)]
enum Command {
    Page(i32),
    Load(usize),
    Preset(&'static str),
    Previous,
    New,
    Rename,
    Duplicate,
    Replace,
    Delete,
    Import,
    Export,
    Accept,
    Cancel,
}

#[derive(Default)]
pub(super) struct Layouts {
    // Opening the tab is read-only. In particular, do not create an empty
    // library at startup or overwrite a file that failed to decode.
    library: OnceCell<Result<Vec<Saved>>>,
    selected: Option<usize>,
    page: usize,
    previous: Option<Saved>,
    prompt: Option<Command>,
    name: String,
    message: &'static str,
}

fn persistent() -> bool {
    !cfg!(test) && !std::env::args_os().any(|a| a == "--self-test" || a == "--smoke-window")
}

impl Layouts {
    pub(super) fn clear_thumbnails(&mut self) {
        if let Some(Ok(rows)) = self.library.get_mut() {
            for row in rows {
                row.thumb.take();
            }
        }
    }

    pub(super) fn dismiss(&mut self) {
        self.prompt = None;
        self.name.clear();
        self.message = "";
    }

    fn rows(&self) -> Result<&[Saved]> {
        self.library
            .get_or_init(|| {
                if persistent() {
                    read_library(&library_path()).map_err(|_| "Bibliothèque illisible")
                } else {
                    Ok(vec![])
                }
            })
            .as_deref()
            .map_err(|&e| e)
    }

    fn commit(&mut self, rows: Vec<Saved>, selected: Option<usize>) -> Result<()> {
        if rows.len() > MAX_ROWS {
            return Err("Bibliothèque pleine");
        }
        if persistent() {
            let path = library_path();
            if library_value(&read_library(&path)?) != library_value(self.rows()?) {
                self.library.take();
                self.selected = None;
                self.dismiss();
                return Err("Bibliothèque modifiée · réessaie");
            }
            save_library(&path, &rows)?;
        }
        self.page =
            selected.unwrap_or_else(|| (self.page * PAGE).min(rows.len().saturating_sub(1))) / PAGE;
        self.selected = selected;
        self.library = OnceCell::from(Ok(rows));
        self.dismiss();
        Ok(())
    }

    fn append(&mut self, mut saved: Saved) -> Result<()> {
        let mut rows = self.rows()?.to_vec();
        let base = saved.name.clone();
        let mut n = 1;
        while rows
            .iter()
            .any(|row| row.name.to_lowercase() == saved.name.to_lowercase())
        {
            n += 1;
            let suffix = format!(" ({n})");
            saved.name = base
                .chars()
                .take(NAME_LEN - suffix.len())
                .collect::<String>()
                + &suffix;
        }
        rows.push(saved);
        let last = rows.len() - 1;
        self.commit(rows, Some(last))
    }

    fn accept(&mut self, p: &Profile) -> Result<()> {
        let Some(cmd) = self.prompt else {
            return Ok(());
        };
        let mut rows = self.rows()?.to_vec();
        let name = self.name.trim();
        if matches!(cmd, Command::New | Command::Rename)
            && (!valid_name(name)
                || rows.iter().enumerate().any(|(i, row)| {
                    !(cmd == Command::Rename && Some(i) == self.selected)
                        && row.name.to_lowercase() == name.to_lowercase()
                }))
        {
            return Err("Nom vide ou déjà utilisé");
        }
        if cmd == Command::New {
            return self.append(Saved::capture(name, p));
        }
        let Some(i) = self.selected.filter(|&i| i < rows.len()) else {
            return Ok(());
        };
        match cmd {
            Command::Rename => rows[i].name = name.into(),
            Command::Replace => rows[i] = Saved::capture(&rows[i].name, p),
            Command::Delete => {
                rows.remove(i);
                return self.commit(rows, None);
            }
            _ => return Ok(()),
        }
        self.commit(rows, Some(i))
    }
}

impl App {
    fn switch_layout(&mut self, saved: Saved) {
        let shared = self.shared.clone();
        let mut s = shared.lock().unwrap();
        self.stage.layouts.previous = Some(Saved::capture("", &s.p));
        let live = s.surfaces.clone();
        saved.apply(&mut s.p, &live);
        s.identify = None;
        self.keys = models::shape(&s.p.model, legends(&s.p.keyboard));
        drop(s);
        self.selected.clear();
        self.stage.edit = Edit::default();
        self.stage.zones = Default::default();
        self.stage.strips = Default::default();
        self.stage.custom = Default::default();
        self.stage.check = Default::default();
        self.fit_stage();
    }

    fn layout_command(&mut self, cmd: Command, ctrl: bool) -> Result<()> {
        use Command::*;
        let p = self.shared.lock().unwrap().p.clone();
        let ui = &mut self.stage.layouts;
        ui.message = "";
        let selected = ui.selected.and_then(|i| ui.rows().ok()?.get(i)).cloned();
        match cmd {
            Page(step) => {
                let count = ui.rows()?.len().div_ceil(PAGE).max(1);
                ui.page = (ui.page as i32 + step).rem_euclid(count as i32) as usize;
                ui.selected = None;
            }
            Load(i) => {
                if let Some(saved) = ui.rows()?.get(i).cloned() {
                    ui.selected = Some(i);
                    if !ctrl {
                        self.switch_layout(saved);
                    }
                }
            }
            Preset(name) => {
                ui.selected = None;
                self.switch_layout(template(&p, name));
            }
            Previous => {
                if let Some(saved) = ui.previous.take() {
                    ui.selected = None;
                    self.switch_layout(saved);
                }
            }
            New => {
                ui.rows()?;
                ui.name.clear();
                ui.prompt = Some(cmd);
            }
            Rename | Replace | Delete => {
                if let Some(saved) = selected {
                    ui.name = saved.name;
                    ui.prompt = Some(cmd);
                }
            }
            Duplicate => {
                if let Some(saved) = selected {
                    ui.append(saved)?;
                }
            }
            Export => {
                if let Some(path) =
                    crate::platform::choose_layout(true).map_err(|_| "Export impossible")?
                {
                    let chosen =
                        selected.unwrap_or_else(|| Saved::capture(tr("Disposition actuelle"), &p));
                    export_file(&path, &chosen)?;
                    ui.message = "Disposition exportée";
                }
            }
            Import => {
                ui.rows()?;
                if let Some(path) =
                    crate::platform::choose_layout(false).map_err(|_| "Import impossible")?
                {
                    let saved = import_file(&path)?;
                    ui.append(saved.clone())?;
                    self.switch_layout(saved);
                }
            }
            Accept => ui.accept(&p)?,
            Cancel => ui.dismiss(),
        }
        Ok(())
    }

    pub(super) fn layouts_panel(&self, c: &Canvas, _p: &Profile, _view: View, panel: Box2) {
        self.stage.layouts.controls(Some(c), None, panel);
    }

    pub(super) fn layouts_click(
        &mut self,
        x: i32,
        y: i32,
        ctrl: bool,
        _view: View,
        panel: Box2,
    ) -> bool {
        if !inside(panel, x, y) {
            self.stage.layouts.dismiss();
            return false;
        }
        if let Some(cmd) = self.stage.layouts.controls(None, Some((x, y)), panel) {
            if let Err(e) = self.layout_command(cmd, ctrl) {
                self.stage.layouts.message = e;
            }
        }
        true
    }

    pub(super) fn layouts_key(&mut self, ch: char) -> bool {
        use slint::platform::Key;
        let ui = &mut self.stage.layouts;
        let Some(cmd) = ui.prompt else { return false };
        if ch == char::from(Key::Escape) {
            ui.dismiss();
        } else if ch == char::from(Key::Return) {
            if let Err(e) = self.layout_command(Command::Accept, false) {
                self.stage.layouts.message = e;
            }
        } else if matches!(cmd, Command::New | Command::Rename) {
            ui.message = "";
            if ch == char::from(Key::Backspace) {
                ui.name.pop();
            } else if !ch.is_control()
                && !('\u{e000}'..='\u{f8ff}').contains(&ch)
                && ui.name.chars().count() < NAME_LEN
            {
                ui.name.push(ch);
            }
        }
        true
    }
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Placement {
    Placement {
        x,
        y,
        w,
        h,
        ..Default::default()
    }
}

fn geometry(preset: &str) -> (Placement, Placement, Placement, Placement) {
    match preset {
        "Bureau" => (
            rect(325, 55, 350, 410),
            rect(275, 590, 450, 270),
            rect(765, 626, 70, 200),
            rect(165, 490, 670, 58),
        ),
        "Ambilight" => (
            rect(170, 38, 660, 655),
            rect(303, 752, 394, 215),
            rect(739, 763, 54, 170),
            rect(135, 690, 730, 40),
        ),
        "Sim Racing" => (
            rect(90, 60, 820, 414),
            rect(320, 738, 360, 219),
            rect(778, 710, 72, 206),
            rect(232, 505, 536, 177),
        ),
        _ => (
            rect(285, 24, 430, 462),
            rect(80, 555, 540, 336),
            rect(735, 597, 90, 248),
            rect(52, 914, 896, 58),
        ),
    }
}

// Templates adapt to the existing inventory. Never add virtual outputs or
// move a locked device, and keep the item order (zone addresses use indices).
fn template(p: &Profile, preset: &str) -> Saved {
    let mut saved = Saved::capture(preset, p);
    let s = Arc::make_mut(&mut saved.scene);
    let (screen, keyboard, mouse, rail) = geometry(preset);
    s.desk.show_monitor = true;
    s.desk.monitor = screen;
    let mut lines = 0;
    let mut placed = Vec::new();
    for (i, item) in s.items.iter_mut().enumerate() {
        if item.locked {
            continue;
        }
        let mut r = match (item.family.as_str(), item.shape) {
            ("qck" | "mp750", _) => rect(mouse.x - 68, mouse.y - 63, mouse.w + 136, mouse.h + 126),
            ("kone" | "viper" | "g203", _) => mouse,
            (_, scene::Shape::Keys) => keyboard,
            (_, scene::Shape::Line) => {
                lines += 1;
                item.bend = if preset == "Sim Racing" { -90 } else { 0 };
                item.corner = false;
                item.strip = Default::default();
                if preset == "Ambilight" && lines == 1 {
                    item.strip = scene::Strip::rectangle();
                    screen
                } else {
                    rail
                }
            }
            (_, scene::Shape::Point) => rect(if i % 2 == 0 { 44 } else { 877 }, 220, 79, 148),
            (_, _) => rect(38, 163, 183, 270),
        };
        for _ in 0..placed.len() {
            if !placed.contains(&r) {
                break;
            }
            r.x = (r.x + 31) % (1001 - r.w);
            r.y = (r.y + 55) % (1001 - r.h);
        }
        placed.push(r);
        item.rect = r;
        item.unrotated = None;
        item.aspect = None;
    }
    saved
}
