//! Drop-in packages are data, never native libraries. Discovery reads manifests
//! and checks bytes, but does not instantiate guest code.
use super::{cache, Listing};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};
use wasmi::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, TypedFunc};
pub(super) mod github;
#[cfg(test)]
mod tests;

const MAX_MODULE: usize = 2_000_000;
const MAX_MANIFEST: usize = 16_384;
pub(in crate::desktop) const SOURCE: usize = 7;

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Manifest {
    name: String,
    author: String,
    version: String,
    api: u32,
    sha256: String,
    #[serde(default)]
    license: String,
    #[serde(default)]
    dependencies: Vec<String>,
    #[serde(default)]
    preview: Vec<u32>,
    setting: Option<Setting>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Setting {
    label: String,
    min: i32,
    max: i32,
    default: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plugin {
    manifest: Manifest,
    key: String,
    dir: PathBuf,
    remote: Option<github::Source>,
    valid: bool,
    disabled: bool,
}

pub(in crate::desktop) fn root() -> PathBuf {
    cache().with_file_name("plugins")
}

fn read(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    let mut bytes = vec![];
    fs::File::open(path)
        .and_then(|f| f.take(max as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() > max {
        return Err("File too large".into());
    }
    Ok(bytes)
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

impl Plugin {
    fn parse(raw: &[u8], dir: PathBuf, remote: Option<github::Source>) -> Option<Self> {
        if raw.len() > MAX_MANIFEST {
            return None;
        }
        let m: Manifest = toml::from_str(std::str::from_utf8(raw).ok()?).ok()?;
        let text_ok =
            |s: &str| !s.trim().is_empty() && s.len() <= 120 && !s.chars().any(char::is_control);
        if !text_ok(&m.name)
            || !text_ok(&m.author)
            || !text_ok(&m.version)
            || m.license.len() > 120
            || m.preview.len() > 87
            || m.preview.iter().any(|&v| v > 0xffffff)
            || m.sha256.len() != 64
            || !m
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            || m.setting.as_ref().is_some_and(|s| {
                !text_ok(&s.label)
                    || s.min < -100000
                    || s.max > 100000
                    || s.min >= s.max
                    || !(s.min..=s.max).contains(&s.default)
            })
        {
            return None;
        }
        let mut p = Self {
            manifest: m,
            key: digest(raw),
            dir,
            remote,
            valid: false,
            disabled: false,
        };
        p.refresh();
        Some(p)
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        let bytes = read(&self.dir.join("effect.wasm"), MAX_MODULE)?;
        if digest(&bytes) != self.manifest.sha256 || !bytes.starts_with(b"\0asm\x01\0\0\0") {
            return Err("Invalid WASM or SHA-256 mismatch".into());
        }
        Ok(bytes)
    }
    pub(super) fn refresh(&mut self) {
        self.disabled = self.dir.join(".disabled").exists();
        self.valid = self.valid_module();
    }

    // Stat unchanged packages on each scan; never trust this hint for playback.
    fn valid_module(&self) -> bool {
        use std::{
            collections::HashMap,
            sync::{LazyLock, Mutex},
            time::SystemTime,
        };
        type Stamp = (SystemTime, u64);
        type Checks = HashMap<PathBuf, (Stamp, String, bool)>;
        static CHECKS: LazyLock<Mutex<Checks>> = LazyLock::new(Default::default);
        let path = self.dir.join("effect.wasm");
        let Ok(meta) = path.metadata() else {
            return false;
        };
        let Ok(time) = meta.modified() else {
            return false;
        };
        let stamp = (time, meta.len());
        if let Some((old, hash, valid)) = CHECKS.lock().unwrap().get(&path) {
            if stamp == *old && hash == &self.manifest.sha256 {
                return *valid;
            }
        }
        let valid = self.bytes().is_ok_and(|bytes| {
            use wasmi::{ExternType, ValType::I32};
            let Ok(module) = Module::new(&Engine::default(), bytes) else {
                return false;
            };
            module.imports().len() == 0
                && matches!(module.get_export("pixel"),
                Some(ExternType::Func(f)) if f.params()==[I32;4] && f.results()==[I32])
        });
        let mut checks = CHECKS.lock().unwrap();
        if checks.len() >= 2048 {
            checks.clear();
        }
        checks.insert(path, (stamp, self.manifest.sha256.clone(), valid));
        valid
    }
    pub(super) fn unsupported(&self) -> Option<&'static str> {
        if self.manifest.api != 1 || !self.manifest.dependencies.is_empty() {
            Some("WASM · API non prise en charge")
        } else if self.remote.is_none() && !self.valid {
            Some("WASM · module invalide")
        } else {
            None
        }
    }
    pub(super) fn installed(&self) -> bool {
        self.valid && !self.disabled && self.unsupported().is_none()
    }
    pub(in crate::desktop) fn drop_in(&self) -> bool {
        self.dir.parent() == Some(root().as_path())
    }
    pub(super) fn id(&self) -> String {
        format!("wasm:{}", self.key)
    }
    pub(in crate::desktop) fn fields(&self) -> Vec<Value> {
        self.manifest.setting.iter().map(|s| json!({"property":"value","type":"number","label":s.label,
            "min":s.min.to_string(),"max":s.max.to_string(),"default":s.default.to_string(),"initial":s.default})).collect()
    }
    fn listing(self) -> Listing {
        let m = &self.manifest;
        let repo = format!("{} · {}", m.author, m.version);
        let preview = (!m.preview.is_empty()).then(|| {
            std::array::from_fn(|i| {
                let [_, r, g, b] = m.preview[i * m.preview.len() / 87].to_be_bytes();
                [r, g, b]
            })
        });
        Listing {
            live: None,
            aliases: vec![],
            origins: vec![SOURCE],
            source: SOURCE,
            unavailable: self.unsupported(),
            native: false,
            title: m.name.clone(),
            variant_name: None,
            search: format!("{} {repo} wasm", m.name).to_lowercase(),
            repo,
            url: self
                .remote
                .as_ref()
                .map_or_else(String::new, github::Source::url),
            category: super::Category::Visual,
            triggers: vec![],
            local: self.installed().then(|| self.id()),
            bundled: None,
            license: m.license.clone(),
            key: self.id(),
            reason: String::new(),
            preview,
            plugin: Some(self),
        }
    }
    pub(super) fn install(&self) -> Result<(), String> {
        self.install_with(github::Source::download)
    }
    fn install_with(
        &self,
        download: impl FnOnce(&github::Source) -> Result<Vec<u8>, String>,
    ) -> Result<(), String> {
        if self.unsupported().is_some() {
            return Err("Unsupported WASM".into());
        }
        if let Some(source) = &self.remote {
            let bytes = download(source)?;
            if digest(&bytes) != self.manifest.sha256 {
                return Err("SHA-256 mismatch".into());
            }
            let value = self.manifest.setting.as_ref().map_or(0, |s| s.default);
            Instance::compile(&bytes, value)?.frame(0., &[[160, 100]])?;
            fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
            github::publish(&self.dir.join("effect.wasm"), &bytes)?;
            github::publish(&self.dir.join("plugin.toml"), source.raw.as_bytes())?;
        } else {
            self.bytes()?;
        }
        if self.disabled {
            fs::remove_file(self.dir.join(".disabled")).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    pub(super) fn uninstall(&self) -> std::io::Result<()> {
        if self.dir.parent() == Some(cache().join("plugins").as_path()) {
            fs::remove_file(self.dir.join("effect.wasm"))?;
            let _ = fs::remove_file(self.dir.join("plugin.toml"));
            Ok(())
        } else {
            // Never delete files from a user's drop-in folder.
            fs::File::create_new(self.dir.join(".disabled")).map(|_| ())
        }
    }
}

fn directories(root: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    paths.sort();
    paths
}
fn scan(root: &Path) -> Vec<Plugin> {
    directories(root)
        .into_iter()
        .filter_map(|dir| {
            let raw = read(&dir.join("plugin.toml"), MAX_MANIFEST).ok()?;
            Plugin::parse(&raw, dir, None)
        })
        .collect()
}

fn discover() -> Vec<Plugin> {
    let mut plugins = std::collections::BTreeMap::new();
    for p in scan(&cache().join("plugins"))
        .into_iter()
        .chain(github::cached())
        .chain(scan(&root()))
    {
        plugins.insert(p.key.clone(), p);
    }
    let mut rows: Vec<_> = plugins.into_values().collect();
    rows.sort_by(|a, b| a.manifest.name.cmp(&b.manifest.name));
    rows
}

#[derive(Default)]
pub(super) struct Discovery {
    pending: Option<mpsc::Receiver<Vec<Plugin>>>,
    last: Option<Instant>,
    online: Option<(Instant, Vec<String>)>,
    fetching: Option<mpsc::Receiver<()>>,
}
impl Discovery {
    pub(super) fn invalidate(&mut self) {
        self.last = None;
        self.pending = None;
    }
}
impl super::Market {
    pub(in crate::desktop) fn poll_plugins(&mut self) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let state = &mut self.discovery;
        if let Some(rx) = &state.pending {
            let result = rx.try_recv();
            if matches!(result, Err(mpsc::TryRecvError::Empty)) {
                return false;
            }
            state.pending = None;
            let Ok(entries) = result else { return false };
            if self
                .rows
                .iter()
                .filter_map(|r| r.plugin.as_ref())
                .eq(entries.iter())
            {
                return false;
            }
            self.rows.retain(|r| r.plugin.is_none());
            self.rows.extend(entries.into_iter().map(Plugin::listing));
            self.turn(0);
            return true;
        }
        if state
            .fetching
            .as_ref()
            .is_some_and(|rx| !matches!(rx.try_recv(), Err(mpsc::TryRecvError::Empty)))
        {
            state.fetching = None;
            state.last = None;
        }
        if state
            .last
            .is_some_and(|t| t.elapsed() < Duration::from_secs(5))
        {
            return false;
        }
        state.last = Some(Instant::now());
        let repos = github::repos();
        if !repos.is_empty()
            && state.fetching.is_none()
            && state
                .online
                .as_ref()
                .is_none_or(|(t, old)| *old != repos || t.elapsed() >= Duration::from_secs(900))
        {
            state.online = Some((Instant::now(), repos.clone()));
            let (tx, rx) = mpsc::channel();
            state.fetching = Some(rx);
            std::thread::spawn(move || {
                github::refresh(repos);
                let _ = tx.send(());
            });
        }
        if !root().exists()
            && !cache().join("plugins").exists()
            && !self.rows.iter().any(|r| r.plugin.is_some())
        {
            return false;
        }
        let (tx, rx) = mpsc::channel();
        state.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(discover());
        });
        false
    }
}
pub(super) fn listings() -> impl Iterator<Item = Listing> {
    discover().into_iter().map(Plugin::listing)
}

pub(in crate::desktop) struct Instance {
    store: Store<StoreLimits>,
    pixel: TypedFunc<(i32, i32, i32, i32), i32>,
    value: i32,
}
impl Instance {
    pub(in crate::desktop) fn load(id: &str, values: &Value) -> Result<Self, String> {
        // Resolve just this revision. A profile cannot supply a filesystem path.
        if !rgb_hub::compositor::script_id(id) {
            return Err("Invalid plugin ID".into());
        }
        let key = id.strip_prefix("wasm:").ok_or("Invalid plugin ID")?;
        let p = directories(&root())
            .into_iter()
            .rev()
            .chain(std::iter::once(cache().join("plugins").join(key)))
            .find_map(|dir| {
                let raw = read(&dir.join("plugin.toml"), MAX_MANIFEST).ok()?;
                if digest(&raw) != key {
                    return None;
                }
                Plugin::parse(&raw, dir, None)
            })
            .filter(Plugin::installed)
            .ok_or("WASM plugin not installed")?;
        Self::new(&p, values)
    }
    fn new(p: &Plugin, values: &Value) -> Result<Self, String> {
        let value = p.manifest.setting.as_ref().map_or(0, |s| {
            values["value"]
                .as_f64()
                .map_or(s.default, |n| n.round() as i32)
                .clamp(s.min, s.max)
        });
        Self::compile(&p.bytes()?, value)
    }
    fn compile(bytes: &[u8], value: i32) -> Result<Self, String> {
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let limits = StoreLimitsBuilder::new()
            .memory_size(8 * 1024 * 1024)
            .memories(1)
            .tables(1)
            .table_elements(4096)
            .build();
        let mut store = Store::new(&engine, limits);
        store.limiter(|s| s);
        let error = |e: wasmi::Error| e.to_string();
        store.set_fuel(1_000_000).map_err(error)?;
        let module = Module::new(&engine, bytes).map_err(error)?;
        let instance = Linker::new(&engine)
            .instantiate_and_start(&mut store, &module)
            .map_err(error)?;
        let pixel = instance.get_typed_func(&store, "pixel").map_err(error)?;
        Ok(Self {
            store,
            pixel,
            value,
        })
    }
    pub(in crate::desktop) fn frame(
        &mut self,
        t: f64,
        points: &[[u16; 2]],
    ) -> Result<Vec<[u8; 3]>, String> {
        self.store.set_fuel(2_000_000).map_err(|e| e.to_string())?;
        points
            .iter()
            .map(|&[x, y]| {
                let rgb = self
                    .pixel
                    .call(&mut self.store, (x.into(), y.into(), t as i32, self.value))
                    .map_err(|e| e.to_string())?;
                let [_, r, g, b] = rgb.to_be_bytes();
                Ok([r, g, b])
            })
            .collect()
    }
}
