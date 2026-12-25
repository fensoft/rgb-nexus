//! Saved layouts deliberately use an allowlist, not a filtered Profile backup.
use super::*;
use std::{io, path::Path};

const INVALID: &str = "Disposition invalide";
const SAVE_ERROR: &str = "Échec de sauvegarde";
const LIBRARY_BYTES: usize = 32 * 1024 * 1024;
const FILE_BYTES: usize = 8 * 1024 * 1024;
pub(super) const MAX_ROWS: usize = 128;
pub(super) const NAME_LEN: usize = 40;
pub(in super::super) type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone)]
pub(super) struct Saved {
    pub name: String,
    pub scene: Arc<scene::Scene>,
    pub thumb: OnceCell<Vec<u32>>,
    model: String,
    keyboard: String,
    auto_model: bool,
    offsets: Vec<(i32, i32)>,
}

impl Saved {
    pub fn capture(name: &str, p: &Profile) -> Self {
        Self {
            name: name.into(),
            scene: p.scene.clone(),
            thumb: OnceCell::new(),
            model: p.model.clone(),
            keyboard: p.keyboard.clone(),
            auto_model: p.auto_model,
            offsets: p.offsets.clone(),
        }
    }

    pub fn apply(&self, p: &mut Profile, live: &[scene::Surface]) {
        let enabled = p.scene.enabled;
        p.scene = self.scene.clone();
        if p.scene.enabled != enabled {
            Arc::make_mut(&mut p.scene).enabled = enabled;
        }
        workspace::reconcile(&mut p.scene, live);
        p.switch_model(self.model.clone());
        p.auto_model = self.auto_model;
        p.keyboard.clone_from(&self.keyboard);
        p.offsets.clone_from(&self.offsets);
    }

    fn value(&self) -> Value {
        json!({"name":self.name, "scene":self.scene.as_ref(), "model":self.model,
            "keyboard":self.keyboard, "auto_model":self.auto_model, "keys":self.offsets})
    }

    fn parse(mut v: Value) -> Result<Self> {
        let name = v["name"].as_str().ok_or(INVALID)?.trim().to_owned();
        let model = v["model"].as_str().ok_or(INVALID)?.to_owned();
        let keyboard = v["keyboard"].as_str().ok_or(INVALID)?.to_owned();
        let auto_model = v["auto_model"].as_bool().ok_or(INVALID)?;
        let offsets: Vec<(i32, i32)> =
            serde_json::from_value(v["keys"].take()).map_err(|_| INVALID)?;
        let scene: scene::Scene = serde_json::from_value(v["scene"].take()).map_err(|_| INVALID)?;
        if !valid_name(&name)
            || !workspace::valid_scene(&scene)
            || !models::items().iter().any(|r| r.0 == model)
            || keyboard.is_empty()
            || keyboard.len() > 64
            || keyboard.chars().any(char::is_control)
            || offsets.len() != models::shape(&model, layout()).len().max(104)
            || offsets
                .iter()
                .any(|&(x, y)| !(-900..=900).contains(&x) || !(-300..=300).contains(&y))
        {
            return Err(INVALID);
        }
        // Apply the same per-key bounds as the live profile loader.
        let mut p = Profile::default();
        p.model = model;
        p.keyboard = keyboard;
        p.auto_model = auto_model;
        p.scene = Arc::new(scene);
        p.restore_positions(&json!(offsets));
        Ok(Self::capture(&name, &p))
    }

    pub fn portable(&self) -> Value {
        let mut layout = self.value();
        strip_identity(&mut layout);
        json!({"format":"rgb-nexus/layout", "version":1, "layout":layout})
    }

    pub fn import(mut v: Value) -> Result<Self> {
        if v["format"] != "rgb-nexus/layout" || v["version"] != 1 {
            return Err(INVALID);
        }
        let mut layout = v["layout"].take();
        strip_identity(&mut layout);
        Self::parse(layout)
    }
}

fn strip_identity(layout: &mut Value) {
    if let Some(items) = layout
        .pointer_mut("/scene/items")
        .and_then(Value::as_array_mut)
    {
        for item in items {
            if let Some(obj) = item.as_object_mut() {
                obj.remove("binding");
            }
        }
    }
    if let Some(desk) = layout
        .pointer_mut("/scene/desk")
        .and_then(Value::as_object_mut)
    {
        desk.remove("image");
    }
}

pub(super) fn valid_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= NAME_LEN
        && !name.chars().any(char::is_control)
}

pub(super) fn library_path() -> PathBuf {
    Profile::path().with_file_name("layouts.json")
}

pub(super) fn library_value(rows: &[Saved]) -> Value {
    json!({"format":"rgb-nexus/layouts", "version":1,
        "layouts":rows.iter().map(Saved::value).collect::<Vec<_>>()})
}

pub(super) fn decode_library(mut v: Value) -> Result<Vec<Saved>> {
    if v["format"] != "rgb-nexus/layouts" || v["version"] != 1 {
        return Err(INVALID);
    }
    let rows = v["layouts"].as_array_mut().ok_or(INVALID)?;
    if rows.len() > MAX_ROWS {
        return Err(INVALID);
    }
    let mut names = std::collections::HashSet::new();
    rows.drain(..)
        .map(|row| {
            let saved = Saved::parse(row)?;
            names
                .insert(saved.name.to_lowercase())
                .then_some(saved)
                .ok_or(INVALID)
        })
        .collect()
}

fn read_json(file: fs::File, limit: usize) -> Result<Value> {
    let mut bytes = vec![];
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| INVALID)?;
    if bytes.len() > limit {
        return Err(INVALID);
    }
    serde_json::from_slice(&bytes).map_err(|_| INVALID)
}

pub(in super::super) fn atomic_write(path: &Path, value: &Value, limit: usize) -> Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| SAVE_ERROR)?;
    if bytes.len() > limit {
        return Err("Bibliothèque pleine");
    }
    let tmp = path.with_extension(format!("layout.{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp).map_err(|_| SAVE_ERROR)?;
    let result = file.write_all(&bytes).and_then(|_| file.sync_all());
    drop(file);
    if result.and_then(|_| fs::rename(&tmp, path)).is_err() {
        let _ = fs::remove_file(tmp);
        return Err(SAVE_ERROR);
    }
    Ok(())
}

pub(super) fn read_library(path: &Path) -> Result<Vec<Saved>> {
    match fs::File::open(path) {
        Ok(file) => read_json(file, LIBRARY_BYTES).and_then(decode_library),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(_) => Err(INVALID),
    }
}

pub(super) fn save_library(path: &Path, rows: &[Saved]) -> Result<()> {
    fs::create_dir_all(path.parent().ok_or(SAVE_ERROR)?).map_err(|_| SAVE_ERROR)?;
    atomic_write(path, &library_value(rows), LIBRARY_BYTES)
}

pub(in super::super) fn check_path(path: &Path) -> Result<()> {
    let protected = "Fichier protégé";
    backup::verify_destination(path).map_err(|_| protected)?;
    // Include aliases of existing settings, and case variants of names that
    // have not been created yet. Both native file pickers target JSON.
    let normalized = |p: &Path| {
        p.canonicalize()
            .unwrap_or_else(|_| {
                p.parent()
                    .and_then(|dir| dir.canonicalize().ok())
                    .zip(p.file_name())
                    .map_or_else(|| p.to_owned(), |(dir, name)| dir.join(name))
            })
            .to_string_lossy()
            .to_lowercase()
    };
    let target = normalized(path);
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        || [
            library_path(),
            Profile::path(),
            Profile::path().with_extension("pre-scene.json"),
            keyboards::settings_path(),
            Profile::path().with_file_name("calibration.json"),
            crate::desktop::automation::path(),
        ]
        .iter()
        .any(|p| normalized(p) == target)
    {
        return Err(protected);
    }
    Ok(())
}

pub(super) fn import_file(path: &Path) -> Result<Saved> {
    check_path(path)?;
    Saved::import(read_json(
        fs::File::open(path).map_err(|_| "Import impossible")?,
        FILE_BYTES,
    )?)
}

pub(super) fn export_file(path: &Path, saved: &Saved) -> Result<()> {
    check_path(path)?;
    atomic_write(path, &saved.portable(), FILE_BYTES).map_err(|_| "Export impossible")
}
