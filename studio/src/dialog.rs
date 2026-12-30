use super::*;

#[derive(Default)]
pub(super) enum Edit {
    #[default]
    None,
    #[cfg(target_os = "macos")]
    InputGuide,
    Output(&'static str, Vec<output_form::Field>),
    Restore(Box<Profile>),
    #[cfg(target_os = "macos")]
    Audio(String),
    Parameter {
        instance: Option<u64>,
        script: String,
        key: String,
        value: String,
    },
}

fn row(label: &str, value: &str, options: &[&str], secret: bool) -> FieldRow {
    FieldRow {
        x: 0,
        y: 0,
        w: 670,
        label: label.into(),
        value: value.into(),
        secret,
        index: options.iter().position(|o| *o == value).unwrap_or_default() as i32,
        options: ModelRc::new(VecModel::from(
            options.iter().map(|o| (*o).into()).collect::<Vec<_>>(),
        )),
    }
}
fn show(ui: &Studio, title: &str, msg: &str, action: &str, rows: Vec<FieldRow>) {
    ui.set_fields(ModelRc::new(VecModel::from(rows)));
    ui.set_message(msg.into());
    ui.set_problem(Default::default());
    ui.set_action(action.into());
    ui.set_dialog(title.into());
}

impl Edit {
    #[cfg(target_os = "macos")]
    pub(super) fn input_guide(
        &mut self,
        ui: &Studio,
        pending: &mut bool,
        open_failed: impl FnOnce() -> bool,
        granted: impl FnOnce() -> bool,
    ) {
        if !*pending || !ui.get_dialog().is_empty() || !ui.window().is_visible() || !open_failed() {
            return;
        }
        *pending = false;
        if granted() {
            return;
        }
        *self = Self::InputGuide;
        ui.set_dismiss_label(tr("Plus tard").into());
        let steps = [
            tr("macOS bloque le contrôle RGB de certains claviers et souris sans cette autorisation."),
            "",
            tr("1. Ouvre Réglages Système → Confidentialité et sécurité → Surveillance de l’entrée."),
            tr("2. Active RGB Nexus Studio (ou nexus-studio). Si nécessaire, ajoute-le avec le bouton +."),
            tr("3. Quitte complètement Studio depuis la barre des menus, puis relance-le."),
        ];
        show(ui, tr("Autoriser le contrôle RGB sur Mac"), &steps.join("\n"), tr("Réglages"), vec![]);
    }

    pub(super) fn change(&mut self, ui: &Studio, i: usize, text: String) {
        match self {
            Self::Output(_, values) => {
                if let Some(v) = values.get_mut(i) {
                    v.value = if crop(v.key) {
                        text.trim()
                            .replace(',', ".")
                            .parse::<f64>()
                            .map(|n| (n / 100.).to_string())
                            .unwrap_or_default()
                    } else {
                        text
                    };
                    ui.set_preview(ModelRc::new(VecModel::from(preview(values))));
                }
            }
            #[cfg(target_os = "macos")]
            Self::Audio(name) => *name = text,
            Self::Parameter { value, .. } => *value = text,
            _ => {}
        }
    }

    pub(super) fn accept(&self, app: &mut App, ui: &Studio) -> Result<(), String> {
        match self {
            #[cfg(target_os = "macos")]
            Self::InputGuide => {
                if !platform::open_input_settings() {
                    return Err(tr("Ouvre les Réglages Système manuellement.").into());
                }
            }
            Self::Output(id, values) => output_form::save(
                id,
                &values.iter().map(|f| f.value.clone()).collect::<Vec<_>>(),
            )?,
            #[cfg(target_os = "macos")]
            Self::Audio(name) => {
                audio::choose(if name == "Off" { "" } else { name })?;
                app.shared.lock().unwrap().restart_audio = true;
            }
            Self::Restore(p) => backup::restore(app, (**p).clone())?,
            Self::Parameter {
                script,
                key,
                value,
                instance,
            } => {
                let v = if ui.get_color_mode() {
                    let c = ui.get_swatch();
                    format!("#{:02x}{:02x}{:02x}", c.red(), c.green(), c.blue())
                } else {
                    value.chars().take(256).collect()
                };
                set_parameter(
                    &mut app.shared.lock().unwrap().p,
                    script,
                    *instance,
                    key,
                    json!(v),
                );
                app.save();
            }
            Self::None => {}
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    pub(super) fn audio(&mut self, ui: &Studio) {
        let names = audio::choices();
        let mut options = vec!["Off"];
        let system = audio::system_supported();
        if system {
            options.push(audio::SYSTEM);
        }
        for name in &names {
            if names.iter().filter(|n| *n == name).count() == 1 && name != "Off" {
                options.push(name);
            }
        }
        let current =
            audio::selection().unwrap_or_else(|| if system { audio::SYSTEM } else { "Off" }.into());
        let name = if options.contains(&current.as_str()) {
            current.as_str()
        } else {
            "Off"
        };
        *self = Self::Audio(name.into());
        let message = if system {
            "Choose System audio for Mac playback and allow audio capture when prompted. Off disables capture. The microphone is never selected automatically."
        } else {
            "System audio requires macOS 14.2 or newer. Choose a routed audio device or microphone instead."
        };
        show(
            ui,
            "Audio input",
            message,
            "Apply",
            vec![row("Input device", name, &options, false)],
        );
    }

    pub(super) fn output(&mut self, ui: &Studio, f: &'static keyboards::Family) {
        match output_form::load(f.id) {
            Ok(fields) => self.configure(ui, f, fields),
            Err(e) => show(ui, f.title, &e, "", vec![]),
        }
    }

    pub(super) fn configure(
        &mut self,
        ui: &Studio,
        f: &'static keyboards::Family,
        fields: Vec<output_form::Field>,
    ) {
        let rows = fields
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let value = if crop(v.key) {
                    format!("{}", number(&v.value) * 100.)
                } else {
                    v.value.clone()
                };
                let label = v.label.replace("(0–1)", "(%)");
                let mut field = row(
                    &label,
                    &value,
                    v.choices,
                    matches!(v.key, "token" | "password"),
                );
                (field.x, field.y, field.w) = match v.key {
                    "brightness" => (12, 33, 142),
                    "fps" => (166, 33, 146),
                    "mode" => (362, 33, 145),
                    "rotation" => (520, 33, 143),
                    "mirror" => (520, 91, 143),
                    "x" => (362, 177, 145),
                    "y" => (520, 177, 143),
                    "width" => (362, 236, 145),
                    "height" => (520, 236, 143),
                    _ => (12, 119 + 56 * i as i32, 300),
                };
                field
            })
            .collect();
        ui.set_preview(ModelRc::new(VecModel::from(preview(&fields))));
        *self = Self::Output(f.id, fields);
        show(ui, f.title, f.models, "Save", rows);
    }

    pub(super) fn transfer(&mut self, app: &App, ui: &Studio, save: bool) {
        let mut handle = || -> Result<(), String> {
            let Some(path) = platform::choose_backup(save)? else {
                return Ok(());
            };
            if save {
                let p = app.shared.lock().unwrap().p.clone();
                backup::export(&path, &p)?;
                show(ui, "Settings exported", &path.to_string_lossy(), "", vec![]);
            } else {
                let (p, message) = backup::prepare_import(&path, &app.market)?;
                *self = Self::Restore(Box::new(p));
                show(ui, "Import settings", &message, "Replace", vec![]);
            }
            Ok(())
        };
        if let Err(e) = (handle)() {
            show(ui, "Profile backup", &e, "", vec![])
        }
    }

    pub(super) fn parameter(&mut self, app: &mut App, ui: &Studio, x: i32, y: i32) -> bool {
        let mut state = app.shared.lock().unwrap();
        let p = &mut state.p;
        let Some((id, values, instance)) = app.field_target(p) else {
            return false;
        };
        let per = app.fields_per_page();
        let pages = app.fields.len().div_ceil(per);
        let dx = x - app.layout.panel() - 1;
        if app.schema != id || !(0..245).contains(&dx) {
            return true;
        }
        let nav = app.layout.field_nav();
        if pages > 1 && (nav..nav + 36).contains(&y) {
            if dx >= 207 {
                app.field_page = (app.field_page + 1) % pages;
            }
            if dx < 38 {
                app.field_page = (app.field_page + pages - 1) % pages;
            }
            return true;
        }
        let dy = y - app.field_top();
        if dy < 0 || dy % 58 >= 52 || dy / 58 >= per as i32 {
            return true;
        }
        let i = app.field_page * per + (dy / 58) as usize;
        let Some(f) = app.fields.get(i) else {
            return true;
        };
        let val = current(values, f);
        let key = f["property"].as_str().unwrap_or("");
        let label = f["label"].as_str().unwrap_or(key);
        match kind(f).as_str() {
            "number" | "hue" => {
                app.drag = 10 + i as i32;
                drop(state);
                app.moving(x, y);
            }
            "boolean" => {
                let value = json!(val != true);
                set_parameter(p, &app.schema, instance, key, value);
                drop(state);
                app.save();
            }
            "media"
                if matches!(
                    builtin::by_id(id).map(|c| &c.renderer),
                    Some(builtin::Renderer::Media(_))
                ) =>
            {
                let script = id.to_owned();
                drop(state);
                match platform::choose_media()
                    .and_then(|file| file.map(|p| store::media::import(&p)).transpose())
                {
                    Ok(Some(hash)) => {
                        set_parameter(
                            &mut app.shared.lock().unwrap().p,
                            &script,
                            instance,
                            key,
                            json!(hash),
                        );
                        app.save();
                    }
                    Ok(None) => {}
                    Err(err) => show(ui, label, &err, "", vec![]),
                }
            }
            ty @ ("color" | "list" | "combobox" | "text" | "textfield") => {
                let value = val.as_str().unwrap_or("");
                *self = Self::Parameter {
                    script: id.to_owned(),
                    instance,
                    key: key.into(),
                    value: value.into(),
                };
                let rows = if ty == "color" {
                    ui.set_color_mode(true);
                    ui.set_swatch(color(
                        u32::from_str_radix(value.trim_start_matches('#'), 16).unwrap_or(0),
                    ));
                    vec![]
                } else {
                    let options = if matches!(ty, "list" | "combobox") {
                        f["values"]
                            .as_str()
                            .unwrap_or("")
                            .split(',')
                            .map(str::trim)
                            .collect()
                    } else {
                        vec![]
                    };
                    vec![row(label, value, &options, false)]
                };
                show(ui, label, "Effect settings", "Apply", rows);
            }
            _ => {}
        }
        true
    }
}

fn crop(k: &str) -> bool {
    matches!(k, "x" | "y" | "width" | "height")
}
fn number(s: &str) -> f32 {
    s.parse().unwrap_or(0.)
}
pub(super) fn preview(fields: &[output_form::Field]) -> Vec<Color> {
    let get = |key: &str| {
        fields
            .iter()
            .find(|f| f.key == key)
            .map_or("", |f| &f.value)
    };
    let [x, y, w, h] = ["x", "y", "width", "height"].map(|k| number(get(k)).clamp(0., 1.));
    let brightness = (number(get("brightness")) / 100.).clamp(0., 1.);
    let mut pixels = Vec::with_capacity(196);
    for j in 0..6 {
        for i in 0..16 {
            let col = if get("mirror") == "true" { 15 - i } else { i };
            let t = if get("mode") == "average" {
                0.5
            } else {
                match get("rotation") {
                    "90" => j as f32 / 5.,
                    "180" => (15 - col) as f32 / 15.,
                    "270" => (5 - j) as f32 / 5.,
                    _ => col as f32 / 15.,
                }
            };
            let t = (x + t * w).min(1.);
            pixels.push(color(tone(
                [
                    (75. + 102. * t) as u8,
                    (235. - 134. * t) as u8,
                    (177. + 78. * t) as u8,
                ],
                brightness,
            )));
        }
    }
    for j in 0..5 {
        for i in 0..20 {
            let (a, b) = ((i as f32 + 0.5) / 20., (j as f32 + 0.5) / 5.);
            pixels.push(color(
                if (x..x + w).contains(&a) && (y..y + h).contains(&b) {
                    0x347963
                } else {
                    0x272d37
                },
            ));
        }
    }
    pixels
}
