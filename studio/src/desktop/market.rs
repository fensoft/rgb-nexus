pub(super) use super::native::{Category, Trigger};
use super::store::imports;
mod homonyms;
mod live;
pub(super) mod plugins;
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
};
pub(super) fn cache() -> PathBuf {
    rgb_hub::keyboards::settings_path().with_file_name("market")
}
pub const SOURCES: [&str; 8] = [
    "Tous",
    "Lightscript",
    "Pixelblaze",
    "WLED",
    "LedFx",
    "OpenRGB",
    "FastLED",
    "WASM",
];
pub struct Listing {
    live: Option<live::Entry>,
    pub(super) plugin: Option<plugins::Plugin>,
    aliases: Vec<Listing>,
    pub origins: Vec<usize>,
    pub source: usize,
    unavailable: Option<&'static str>,
    pub native: bool,
    pub title: String,
    variant_name: Option<homonyms::VariantName>,
    pub repo: String,
    pub url: String,
    pub category: Category,
    pub triggers: Vec<Trigger>,
    pub local: Option<String>,
    bundled: Option<String>,
    pub license: String,
    pub key: String,
    pub reason: String,
    pub preview: Option<crate::desktop::Frame>,
    pub(super) search: String,
}
pub struct Market {
    native_modules: bool,
    pub(super) lightscripts: live::Search,
    discovery: plugins::Discovery,
    pub show_unsupported: bool,
    pub rows: Vec<Listing>,
    pub page: usize,
    pub filter: usize,
    pub query: String,
    pub editing: bool,
    pub source: usize,
    pub pending: Option<Downloads>,
    pub batch: Option<Progress>,
}

#[derive(Default)]
pub struct Progress {
    pub total: usize,
    pub done: usize,
    pub failed: usize,
    pub cancelled: bool,
}

pub struct Downloads {
    pub current: String,
    stop: Arc<AtomicBool>,
    events: mpsc::Receiver<DownloadEvent>,
}

enum Download {
    Catalog,
    Bundled,
    Plugin(Box<plugins::Plugin>),
    Live(live::Entry),
}
enum DownloadEvent {
    Started(String),
    Finished(Result<(), String>),
}
pub const PAGE: usize = 7;
impl Listing {
    fn job(&self) -> (String, Download) {
        let job = if let Some(entry) = &self.live {
            Download::Live(entry.clone())
        } else if let Some(plugin) = &self.plugin {
            Download::Plugin(Box::new(plugin.clone()))
        } else if self.bundled.is_some() {
            Download::Bundled
        } else {
            Download::Catalog
        };
        (self.key.clone(), job)
    }
    pub fn display_title(&self) -> &str {
        self.variant_name
            .as_ref()
            .map_or(&self.title, |name| &name.full)
    }

    pub fn variant_tag(&self) -> Option<&str> {
        self.variant_name.as_ref().map(|name| name.tag.as_str())
    }

    fn imported(script: imports::Script) -> Self {
        let source = 1; // Lightscript
        let (category, triggers) = super::native::classify(&script.html);
        Self {
            live: None,
            plugin: None,
            aliases: vec![],
            origins: vec![source],
            source,
            unavailable: None,
            native: false,
            search: format!("{} lightscript local", script.title.to_lowercase()),
            title: script.title,
            variant_name: None,
            repo: "Lightscript".into(),
            url: String::new(),
            category,
            triggers,
            local: Some(script.id.clone()),
            bundled: None,
            license: "Local".into(),
            key: script.id,
            reason: String::new(),
            preview: Some(script.preview),
        }
    }

    pub fn downloadable(&self) -> bool {
        !self.native && self.local.is_none() && self.missing_api().is_none()
    }
    pub fn variants(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self).chain(self.aliases.iter())
    }
    // Native aliases are compatibility IDs, not additional effects or sources.
    pub fn visible_variants(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self).chain(self.aliases.iter().filter(|_| !self.native))
    }
    pub fn variant(&self, source: usize) -> &Self {
        self.visible_variants()
            .find(|r| r.source == source)
            .unwrap_or(self)
    }
    pub fn installed_as(&self, id: &str) -> bool {
        self.variants().any(|v| v.local.as_deref() == Some(id))
    }
    pub fn playback_id(&self, p: &super::Profile) -> Option<&str> {
        let mut preferred = self;
        if self.native {
            for alias in &self.aliases {
                if alias.priority(p) > preferred.priority(p) {
                    preferred = alias;
                }
            }
        }
        preferred.local.as_deref()
    }
    pub fn owns(&self, id: &str) -> bool {
        !self.key.starts_with("user:")
            && id
                .strip_prefix("market:")
                .is_some_and(|k| self.variants().any(|r| r.key == k))
            || self.local.as_deref() == Some(id)
    }
    fn priority(&self, p: &super::Profile) -> (bool, bool, bool, bool) {
        let key = format!("market:{}", self.key);
        (
            self.local.is_some(),
            p.script == key,
            p.params.get(&key).is_some(),
            p.extra_favs.contains(&key),
        )
    }
    fn merge(&mut self, mut other: Self, p: &super::Profile) {
        // The pack generator assigns the implementation to the first occurrence
        // of a recipe and audio flag. Never promote an alias based on a profile.
        if self.native {
            self.aliases.push(other);
            return;
        }
        if other.priority(p) > self.priority(p) {
            std::mem::swap(self, &mut other);
            self.aliases = std::mem::take(&mut other.aliases);
            self.origins = std::mem::take(&mut other.origins);
            if !self.origins.contains(&self.source) {
                self.origins.push(self.source);
            }
        }
        if !self.origins.contains(&other.source) {
            self.origins.push(other.source);
        }
        self.origins.sort_unstable();
        self.aliases.push(other);
    }

    // Limit compatibility notices to the exact revisions tested.
    pub fn missing_api(&self) -> Option<&'static str> {
        if self.local.is_some() {
            return None;
        }
        if self.unavailable.is_some() {
            return self.unavailable;
        }
        match self.key.as_str() {
            "7f136bb0acea15dcde874cb755571d0093f34455c7b9a07ffa4ebcd21de277fb"
            | "34ea351b3f98f7e9abde6355f1fad96f86a94790b28462169386b7b5df24fa35"
            | "0945f2fe2801857bfea1dc0b261521da9d96e5e3bb4b66d7422c384b2f2276cb" => {
                Some("Capture d’écran SignalRGB requise")
            }
            "d28aefcb9addc7655952b370696f3d957291380193758b2117b1deb0e7915a5b" => {
                Some("Module externe manquant : /src/main.ts")
            }
            "f380e64095ceaf225db126e2bc1ec86c40179ec9b3f0389f5bcaa20c80018f9c" => {
                Some("API SignalRGB Vision requise")
            }
            "5ad36d1d4b74238edafc8a2dde14705a01c0950dbf4ac1c0687a9aaee1ae71ce" => {
                Some("iRacing · Windows requis")
            }
            _ => None,
        }
    }

    fn refresh(&mut self) {
        if self.live.is_some() {
            let script = imports::read(&self.key).ok();
            self.preview = script.as_ref().map(|s| s.preview);
            self.local = script.map(|s| s.id);
            return;
        }
        if let Some(plugin) = &mut self.plugin {
            plugin.refresh();
            self.local = plugin.installed().then(|| plugin.id());
            self.unavailable = plugin.unsupported();
            return;
        }
        if self.native {
            self.local = Some(format!("market:{}", self.key));
            self.preview = super::builtin::by_key(&self.key).map(|card| card.preview);
            return;
        }
        self.preview = fs::read(cache().join(format!("{}.rgb", self.key)))
            .ok()
            .filter(|v| v.len() == 261)
            .map(|v| std::array::from_fn(|i| [v[i * 3], v[i * 3 + 1], v[i * 3 + 2]]));
        if let Some(name) = &self.bundled {
            self.local =
                (!cache().join(format!("{}.disabled", self.key)).exists()).then(|| name.clone());
            return;
        }
        if self.url.is_empty()
            || self
                .local
                .as_ref()
                .is_some_and(|s| !s.starts_with("market:"))
        {
            return;
        }
        self.local = None;
        self.reason.clear();
        let dir = cache();
        if !dir.join(format!("{}.html", self.key)).is_file() {
            return;
        }
        let Some(v) = super::store::marker(&self.key) else {
            return;
        };
        if v["ok"] == true {
            self.local = Some(format!("market:{}", self.key));
        } else {
            self.reason = match v["reason"].as_str().unwrap_or_default() {
                s if s.contains("lumière") => "Aucune LED allumée lors du test",
                s if s.contains("getSensorValue") => "Capteurs SignalRGB indisponibles",
                s if s.contains("undefined") => "API SignalRGB indisponible",
                s if s.contains("ColorStop") => "Dégradé non pris en charge",
                s if s.contains("Timeout") || s.contains("bloqué") => "Délai de rendu dépassé",
                s if s.contains("révision") || s.contains("Révision") => {
                    "Révision modifiée sur GitHub"
                }
                _ => "Échec de l’installation ou du rendu",
            }
            .into();
        }
    }
}
impl Market {
    #[cfg(test)]
    pub fn import_script(&mut self, path: &std::path::Path) -> Result<String, String> {
        Ok(self.register_script(imports::import(path)?))
    }
    pub fn register_script(&mut self, script: imports::Script) -> String {
        let id = script.id.clone();
        let listing = Listing::imported(script);
        if let Some(row) = self.rows.iter_mut().find(|r| r.key == id) {
            *row = listing;
        } else {
            self.rows.push(listing);
        }
        id
    }

    pub fn uninstall(&mut self, name: String) -> Option<String> {
        let index = self
            .rows
            .iter()
            .position(|r| r.local.as_ref() == Some(&name))?;
        if self.rows[index].native {
            return None;
        }
        if let Some(plugin) = &self.rows[index].plugin {
            if plugin.uninstall().is_err() {
                self.rows[index].reason = "Désinstallation impossible".into();
                return None;
            }
            self.rows[index].refresh();
            self.discovery.invalidate();
            self.turn(0);
            return Some(name);
        }
        if name.starts_with("user:") {
            if imports::remove(&name).is_err() {
                self.rows[index].reason = "Désinstallation impossible".into();
                return None;
            }
            if self.rows[index].live.is_some() {
                self.rows[index].refresh();
            } else {
                self.rows.remove(index);
            }
            self.turn(0);
            return Some(name);
        }
        let row = &mut self.rows[index];
        // Remove installed copies first, keeping the active representative until last.
        for alias in &mut row.aliases {
            if alias.local.is_some() {
                let path = |ext: &str| cache().join(format!("{}.{ext}", alias.key));
                if fs::remove_file(path("html")).is_err() {
                    row.reason = "Désinstallation impossible".into();
                    return None;
                }
                for ext in ["json", "rgb"] {
                    let _ = fs::remove_file(path(ext));
                }
                alias.refresh();
            }
        }
        let path = |ext: &str| cache().join(format!("{}.{ext}", row.key));
        let result = if row.bundled.is_some() {
            fs::create_dir_all(cache()).and_then(|_| fs::write(path("disabled"), b""))
        } else {
            fs::remove_file(path("html"))
        };
        if result.is_err() {
            row.reason = "Désinstallation impossible".into();
            return None;
        }
        if row.bundled.is_none() {
            for ext in ["json", "rgb"] {
                let _ = fs::remove_file(path(ext));
            }
        }
        row.refresh();
        self.turn(0);
        Some(name)
    }
    pub fn install(&mut self, key: String) {
        if self.pending.is_some() {
            return;
        }
        if let Some(row) = self.rows.iter().find(|r| r.key == key && r.downloadable()) {
            self.batch = None;
            self.start_downloads(vec![row.job()]);
        }
    }

    pub fn download_all(&mut self) {
        if self.pending.is_some() {
            return;
        }
        // Snapshot the filtered, already de-duplicated catalogue, not the page.
        let jobs: Vec<_> = self
            .matches()
            .into_iter()
            .filter(|r| r.downloadable())
            .map(Listing::job)
            .collect();
        if jobs.is_empty() {
            return;
        }
        self.batch = Some(Progress {
            total: jobs.len(),
            ..Progress::default()
        });
        self.start_downloads(jobs);
    }

    pub fn cancel_downloads(&mut self) {
        if let (Some(batch), Some(worker)) = (&mut self.batch, &self.pending) {
            batch.cancelled = true;
            worker.stop.store(true, Ordering::Relaxed);
        }
    }

    // One worker limits peak memory to one script renderer and keeps making
    // progress even when the window is hidden.
    fn start_downloads(&mut self, jobs: Vec<(String, Download)>) {
        self.discovery.invalidate();
        let (send, events) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        self.pending = Some(Downloads {
            current: jobs[0].0.clone(),
            stop: stop.clone(),
            events,
        });
        thread::spawn(move || {
            for (key, job) in jobs {
                if stop.load(Ordering::Relaxed)
                    || send.send(DownloadEvent::Started(key.clone())).is_err()
                {
                    break;
                }
                // Finish any in-flight verified write before cancelling.
                let result = std::panic::catch_unwind(|| {
                    match job {
                        Download::Plugin(plugin) => plugin.install(),
                        Download::Live(entry) => entry.install(),
                        Download::Bundled => fs::remove_file(cache().join(format!("{key}.disabled")))
                            .map_err(|e| e.to_string()),
                        Download::Catalog => super::store::install(&key),
                    }
                })
                .unwrap_or_else(|_| Err("Installation failed".into()));
                if send.send(DownloadEvent::Finished(result)).is_err() {
                    break;
                }
            }
        });
    }

    pub fn poll(&mut self) -> Option<String> {
        let worker = self.pending.as_mut()?;
        let mut installed = None;
        loop {
            match worker.events.try_recv() {
                Ok(DownloadEvent::Started(key)) => worker.current = key,
                Ok(DownloadEvent::Finished(result)) => {
                    let row = self
                        .rows
                        .iter_mut()
                        .find(|r| r.key == worker.current)
                        .expect("catalogue rows are stable during downloads");
                    if let Err(e) = result {
                        row.reason = e;
                    } else {
                        row.reason.clear();
                        row.refresh();
                        if row.local.is_none() && row.reason.is_empty() {
                            row.reason = "Téléchargement impossible".into();
                        }
                    }
                    if let Some(batch) = &mut self.batch {
                        batch.done += 1;
                        batch.failed += usize::from(row.local.is_none());
                    }
                    if row.local.is_some() {
                        installed = row.local.clone();
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    break;
                }
            }
        }
        installed
    }
    #[cfg(test)]
    pub fn new() -> Self {
        Self::for_profile(&super::Profile::parse("{}"))
    }
    pub fn for_profile(profile: &super::Profile) -> Self {
        let mut market = Self::catalog(profile, true);
        market.merge_live(live::cached());
        market
    }
    #[cfg(test)]
    pub(crate) fn without_native_modules() -> Self {
        Self::catalog(&super::Profile::default(), false)
    }
    fn catalog(profile: &super::Profile, native_modules: bool) -> Self {
        let mut seen = std::collections::HashSet::new();
        let mut rows: Vec<Listing> = Vec::new();
        let mut groups = std::collections::HashMap::<(&str, Category, bool), usize>::new();
        for r in super::store::catalog()
            .iter()
            .filter(|r| seen.insert(r["sha256"].as_str().unwrap()))
        {
            let field = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
            let title = field("title");
            let repo = field("repo");
            let search = format!("{} {} {}", title, repo, field("path")).to_lowercase();
            let source = SOURCES.iter().position(|&s| s == repo).unwrap_or(1);
            let key = r["sha256"].as_str().unwrap();
            let trigger = match r["trigger"].as_str() {
                Some("keyboard") => Some(Trigger::Keyboard),
                Some("mouse") => Some(Trigger::Mouse),
                Some("sensor") => Some(Trigger::Sensor),
                Some("game") => Some(Trigger::Game),
                _ if super::screen_effects::registered().any(|(id, _)| id == key) => Some(Trigger::Screen),
                _ if super::store::button_pattern(key)
                    || super::lights::for_key(key).is_some_and(|info| info.taps) => Some(Trigger::Mouse),
                _ if r["interactive"] == true => Some(Trigger::Event),
                _ => None,
            };
            let mut row = Listing {
                live: None,
                plugin: None,
                aliases: vec![],
                origins: vec![source],
                source,
                native: native_modules && super::builtin::by_key(key).is_some(),
                triggers: trigger.into_iter().collect(),
                unavailable: if r["unsupported"] == true {
                    Some(
                        r["incompatibleReason"]
                            .as_str()
                            .unwrap_or("Adaptation non disponible"),
                    )
                } else if r["nativePort"] == true || r["nativeInput"].is_string() {
                    Some("Module natif requis")
                } else {
                    None
                },
                key: field("sha256"),
                reason: String::new(),
                preview: None,
                title,
                variant_name: None,
                repo,
                url: field("url"),
                category: if r["audio"] == true {
                    Category::Audio
                } else if r["interactive"] == true {
                    Category::Reactive
                } else {
                    Category::Visual
                },
                bundled: r["local"].as_str().map(String::from),
                local: r["local"].as_str().map(String::from),
                license: field("license"),
                search,
            };
            row.refresh();
            if let Some(recipe) = r["recipe"].as_str() {
                let id = (recipe, row.category, row.native);
                if let Some(&j) = groups.get(&id) {
                    rows[j].merge(row, profile);
                    continue;
                }
                groups.insert(id, rows.len());
            }
            rows.push(row);
        }
        homonyms::consolidate(&mut rows, profile);
        rows.extend(imports::installed().map(Listing::imported));
        rows.extend(plugins::listings());
        Self {
            native_modules,
            lightscripts: Default::default(),
            discovery: Default::default(),
            show_unsupported: false,
            rows,
            page: 0,
            filter: 0,
            query: String::new(),
            editing: false,
            source: 0,
            pending: None,
            batch: None,
        }
    }
    pub fn display<'a>(&self, row: &'a Listing) -> &'a Listing {
        let q = self.query.to_lowercase();
        if !q.is_empty() {
            if let Some(hit) = row.visible_variants().find(|r| {
                (self.source == 0 || r.source == self.source)
                    && q.split_whitespace().all(|w| r.search.contains(w))
            }) {
                return hit;
            }
        }
        row.variant(self.source)
    }
    pub fn marketplace_rows(&self) -> impl Iterator<Item = &Listing> {
        self.rows.iter().filter(|row| {
            !row.native
                && !(self.native_modules && live::has_port(&row.key))
                && (self.show_unsupported || row.missing_api().is_none())
        })
    }
    pub fn matches(&self) -> Vec<&Listing> {
        let q = self.query.to_lowercase();
        self.marketplace_rows()
            .filter(|r| self.source == 0 || r.origins.contains(&self.source))
            .filter(|r| match self.filter {
                1 => r.category == Category::Audio,
                2 => r.category == Category::Visual,
                4 => r.category == Category::Reactive,
                3 => r.local.is_some(),
                _ => true,
            })
            .filter(|r| {
                q.split_whitespace()
                    .all(|word| r.visible_variants().any(|v| v.search.contains(word)))
            })
            .collect()
    }
    pub fn turn(&mut self, step: i32) {
        let pages = self.matches().len().div_ceil(PAGE).max(1);
        self.page = (self.page as i32 + step).rem_euclid(pages as i32) as usize;
    }
    pub fn input(&mut self, key: u32) {
        if self.pending.is_none() {
            self.batch = None;
        }
        match key {
            8 => {
                self.query.pop();
            }
            13 | 27 => self.editing = false,
            _ => {
                if let Some(ch) = char::from_u32(key) {
                    if !ch.is_control() && self.query.len() < 80 {
                        self.query.push(ch);
                    }
                }
            }
        }
        self.page = 0;
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn local_lightscript_import() {
        // Isolate both native file lookups and the market cache from other tests.
        let Some(root) = std::env::var_os("NEXUS_TEST_LOCAL_SCRIPT") else {
            let root = std::env::temp_dir().join(format!("nexus-import-{}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .env("HOME", &root)
                .env("LOCALAPPDATA", &root)
                .env("NEXUS_TEST_LOCAL_SCRIPT", &root)
                .arg("local_lightscript_import")
                .arg("--nocapture")
                .status()
                .unwrap();
            fs::remove_dir_all(&root).unwrap();
            assert!(status.success());
            return;
        };
        use super::super::store;
        let root = PathBuf::from(root);
        assert!(root.is_absolute() && cache().starts_with(&root));
        store::media::verify_stored_image(&root);
        let path = root.join("incoming.HTML");
        let html = r##"<title>Sea Foam</title><canvas></canvas><script>const ctx=document.querySelector("canvas").getContext("2d");requestAnimationFrame(()=>{ctx.fillStyle=engine.audio.freq[0]?"#00ff88":"#000000";ctx.fillRect(0,0,320,200)});</script>"##;
        let mut m = Market::new();
        let initial = m.rows.len();
        fs::write(&path, html).unwrap();
        let id = m.import_script(&path).unwrap();
        assert_eq!(
            id,
            "user:d39656898b9cf0ab18f0d099b04829449ceeff6a6bfed20d6ddada62942f51f6"
        );
        assert_eq!(m.import_script(&path).unwrap(), id);
        assert_eq!(m.rows.len(), initial + 1);
        fs::write(&path, "original changed").unwrap();
        let mut m = Market::new();
        m.query = "sea foam".into();
        m.filter = 3;
        let row = m.matches().into_iter().find(|r| r.owns(&id)).unwrap();
        assert_eq!(row.title, "Sea Foam");
        assert!(row.category == Category::Audio && row.url.is_empty() && !row.downloadable());
        assert_eq!(row.preview, Some([[0, 255, 136]; 87]));
        assert_eq!(store::load_installed(&id).unwrap(), html);
        assert!(store::load(&format!("user:{}", id[5..].to_uppercase())).is_err());
        assert!(store::load(&format!("market:{}", &id[5..])).is_err());
        let copy = cache().join("imports").join(format!("{}.json", &id[5..]));
        let mut data: serde_json::Value =
            serde_json::from_slice(&fs::read(&copy).unwrap()).unwrap();
        data["html"] = "modified".into();
        fs::write(&copy, data.to_string()).unwrap();
        assert!(store::load(&id).is_err());
        assert!(store::load_installed(&id).is_err());
        fs::write(&copy, "[]").unwrap();
        assert_eq!(Market::new().rows.len(), initial);
        assert_eq!(m.uninstall(id.clone()), Some(id.clone()));
        assert!(!copy.exists());
        assert_eq!(fs::read_to_string(&path).unwrap(), "original changed");
        assert_eq!(Market::new().rows.len(), initial);
        for bad in [
            "user:../incoming",
            "user:",
            "user:../incoming.HTML",
            "user:é",
        ] {
            assert!(store::load_installed(bad).is_err());
            assert!(m.uninstall(bad.into()).is_none());
        }
        for bad in [
            "<html>no script</html>",
            "<script>throw 123</script>",
            "<script>while(true){}</script>",
        ] {
            fs::write(&path, bad).unwrap();
            assert!(m.import_script(&path).is_err());
        }
        fs::write(
            &path,
            "<canvas></canvas><script>setTimeout(()=>{},2000)</script>",
        )
        .unwrap();
        let dark = m.import_script(&path).unwrap();
        assert_eq!(m.uninstall(dark.clone()), Some(dark));
        let mut oversized = html.as_bytes().to_vec();
        oversized.resize(2_000_001, b' ');
        fs::write(&path, oversized).unwrap();
        assert!(m.import_script(&path).is_err());
        let plain = root.join("plain.htm");
        fs::write(&plain, html.replace("<title>Sea Foam</title>", "")).unwrap();
        let plain_id = m.import_script(&plain).unwrap();
        assert_eq!(
            m.rows.iter().find(|r| r.owns(&plain_id)).unwrap().title,
            "plain"
        );
        assert_eq!(m.uninstall(plain_id.clone()), Some(plain_id));
        assert_eq!(m.rows.len(), initial);
        assert_eq!(Market::new().rows.len(), initial);

        let bundled = "AudioSpectrum.html";
        let row = m.rows.iter().find(|r| r.owns(bundled)).unwrap();
        assert!(store::load_installed(bundled).is_ok());
        fs::write(cache().join(format!("{}.disabled", row.key)), b"").unwrap();
        assert!(store::load_installed(bundled).is_err());
        let key = m
            .rows
            .iter()
            .flat_map(Listing::variants)
            .find(|r| r.repo == "WLED" && r.title == "Gravimeter")
            .unwrap()
            .key
            .clone();
        store::install(&key).unwrap();
        let market_id = format!("market:{key}");
        assert!(store::load_installed(&market_id).is_ok());
        fs::write(cache().join(format!("{key}.json")), br#"{"ok":false}"#).unwrap();
        assert!(store::load_installed(&market_id).is_err());
    }

    #[test]
    #[ignore = "requires network and marketplace cache"]
    fn install_from_market() {
        let mut m = Market::without_native_modules();
        let key = m
            .rows
            .iter()
            .find(|r| r.title == "Perlin Hue")
            .unwrap()
            .key
            .clone();
        m.install(key.clone());
        for _ in 0..200 {
            if let Some(script) = m.poll() {
                assert_eq!(script, format!("market:{key}"));
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("installation failed")
    }
    use super::*;
    #[test]
    fn recipe_groups() {
        let mut m = Market::without_native_modules();
        let groups: Vec<_> = m
            .rows
            .iter()
            .filter(|r| r.origins.iter().any(|s| *s == 3 || *s == 4) && r.unavailable.is_none())
            .collect();
        assert_eq!(groups.len(), 214);
        assert_eq!(
            groups
                .iter()
                .filter(|r| r.origins.contains(&3) && r.origins.contains(&4))
                .count(),
            16
        );
        m.query = "Gravimeter".into();
        m.source = 4;
        let row = m.matches()[0];
        assert!(row.variants().any(|v| v.title == "Magnitude"));
        assert_eq!(row.variant(3).title, "Gravimeter");
        assert_eq!(
            m.rows
                .iter()
                .filter(|r| (3..plugins::SOURCE).contains(&r.source) && r.unavailable.is_none())
                .count(),
            243
        );
    }
    #[test]
    fn filters() {
        let mut m = Market::without_native_modules();
        m.show_unsupported = true;
        let total = m.rows.len();
        assert!(total > 100);
        assert!(m.rows.iter().all(|r| r.url.starts_with("https://")
            || r.plugin.is_some()
            || r.unavailable.is_some()
            || r.bundled.is_some()
            || r.key.starts_with("user:")));
        m.filter = 1;
        let audio = m.matches().len();
        assert!(audio > 0);
        m.filter = 2;
        let visual = m.matches().len();
        m.filter = 4;
        assert_eq!(audio + visual + m.matches().len(), total);
        m.filter = 3;
        assert!(m.matches().iter().all(|r| r.local.is_some()));
        m.filter = 0;
        for source in 2..plugins::SOURCE {
            m.source = source;
            let matches = m.matches();
            assert!(matches.len() >= 25);
            assert!(matches.iter().all(|r| r.origins.contains(&source)));
        }
        m.source = 0;
        m.query = "L30K fade".into();
        assert_eq!(m.matches().len(), 2);
        m.turn(-1);
        assert_eq!(m.page, 0);
    }
}

#[test]
fn category_filters_separate_visual_and_reactive_scripts() {
    let mut m = Market::without_native_modules();
    m.filter = 4;
    let hits = m.matches();
    for title in ["Foudre", "Hardware Monitor", "Carte de chaleur", "Sonar"] {
        assert!(hits.iter().any(|r| r.title == title), "{title}");
    }
    assert!(!hits
        .iter()
        .any(|r| r.title == "KITT" || r.title == "Audio Pack"));
    m.filter = 1;
    assert!(m.matches().iter().any(|r| r.title == "Audio Pack"));
    m.filter = 2;
    assert!(!m.matches().iter().any(|r| r.title == "Foudre"));
}

#[test]
fn imported_categories_use_the_script_not_comments_or_listener_order() {
    for (code, want) in [
        (
            "function onCanvasTapped(){};const e=engine; const a=e.audio",
            Category::Audio,
        ),
        ("const s=engine.getSensorValue('fan')", Category::Reactive),
        ("function onCanvasTapped(){}", Category::Reactive),
        ("// engine.audio\nlet phase=Date.now()", Category::Visual),
    ] {
        let listing = Listing::imported(imports::Script {
            id: "user:test".into(),
            title: "test".into(),
            preview: [[0; 3]; 87],
            html: format!("<script>{code}</script>"),
        });
        assert_eq!(listing.category, want);
    }
}

#[test]
fn reviewed_lightscript_duplicates_keep_legacy_ids() {
    let mut p = super::Profile::default();
    let old = "market:9d49774cc94ddad106f39cfb64cd570bfbba51b77711f82da4f6737a5f62b660";
    p.script = old.into();
    p.extra_favs.push(old.into());
    // Live GitHub results can share a title with these reviewed catalog entries.
    let m = Market::catalog(&p, true);
    for title in ["ORGB: Mosaic", "Pixel Fill", "Solar System", "Solid Color"] {
        let rows: Vec<_> = m
            .rows
            .iter()
            .filter(|r| r.source == 1 && r.title == title)
            .collect();
        assert_eq!(rows.len(), 1, "{title}");
        assert_eq!(rows[0].variants().count(), 2, "{title}");
    }
    let solid = m.rows.iter().find(|r| r.owns(old)).unwrap();
    assert!(solid.key.starts_with("094c9e02"));
    assert_eq!(solid.playback_id(&p), Some(old));
    assert!(solid.installed_as(old));
    for title in [
        "Rainbow Wave",
        "Fire",
        "Breathing",
        "Gradient Rotating Line",
        "ORGB: Spectrum Cycling",
        "Screen Ambience",
        "Plasma",
    ] {
        let rows: Vec<_> = m
            .rows
            .iter()
            .filter(|r| r.source == 1 && r.title == title)
            .collect();
        assert_eq!(rows.len(), 2, "{title}");
        assert_ne!(rows[0].display_title(), rows[1].display_title(), "{title}");
        assert_ne!(rows[0].variant_tag(), rows[1].variant_tag(), "{title}");
    }
}

#[test]
fn lightscript_conversions_link_to_the_registered_rust_source() {
    let rows = super::store::catalog();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for row in rows.iter().filter(|r| r["path"].as_str().is_some_and(|s| s.to_lowercase().ends_with(".html") || s.to_lowercase().ends_with(".htm"))) {
        let key = row["sha256"].as_str().unwrap();
        let expected = super::lights::for_key(key).is_some() || row["local"] == "AudioSpectrum.html"
            || super::screen_effects::registered().any(|(k,_)| k == key)
            || row["repo"] == "UniqueMax2005/iracing-shift-rgb";
        let path = row["converted"].as_str();
        assert_eq!(path.is_some(), expected, "{}", row["title"]);
        if let Some(path) = path {
            assert!(path.ends_with(".rs") && fs::read_to_string(root.join(path)).unwrap().contains(key), "{path}: {key}");
        }
    }
}

#[test]
fn rust_revisions_are_library_only_even_for_aliases() {
    let mut m = Market::new();
    m.show_unsupported = true;
    let available = m.matches();
    assert!(available.iter().all(|r| !r.native && !live::has_port(&r.key)));
    assert_eq!(
        available.len() + m.rows.iter().filter(|r| r.native || live::has_port(&r.key)).count(),
        m.rows.len()
    );
    assert!(m.rows.iter().any(|r| r.title == "Random Pack" && r.native));
    assert!(!available.iter().any(|r| r.title == "Random Pack"));
    let row = m
        .rows
        .iter()
        .find(|r| {
            r.variants()
                .any(|v| v.title == "Gravimeter" && v.repo == "WLED")
        })
        .unwrap();
    let id = format!("market:{}", row.key);
    let key = row.key.clone();
    assert_eq!(row.local.as_ref(), Some(&id));
    assert!(row
        .variants()
        .all(|v| v.local.is_some() && !v.downloadable()));
    for filter in 0..=4 {
        m.filter = filter;
        for (src, title) in [(0, ""), (3, "Gravimeter"), (4, "Magnitude")] {
            m.source = src;
            m.query = title.into();
            assert!(!m.matches().iter().any(|r| r.owns(&id)));
        }
    }
    m.install(key);
    assert!(m.pending.is_none());
    assert!(m.uninstall(id).is_none());
}

#[test]
fn only_native_pack_implementations_contribute_source_badges() {
    let m = Market::new();
    let groups: Vec<_> = m
        .rows
        .iter()
        .filter(|r| r.native && r.source >= 3 && r.unavailable.is_none())
        .collect();
    assert_eq!(groups.len(), 243);
    assert_eq!(
        groups
            .iter()
            .map(|r| r.variants().count() - 1)
            .sum::<usize>(),
        105
    );
    for row in &groups {
        assert_eq!(row.origins, [row.source], "{}", row.title);
        for source in 0..SOURCES.len() {
            assert_eq!(row.variant(source).key, row.key);
        }
    }
    assert_eq!(groups.iter().filter(|r| r.source == 6).count(), 10);
}

#[test]
fn ports_have_native_cards_and_remaining_blockers_are_not_downloads() {
    let market = Market::new();
    let mut builtin_count = 0;
    let mut blocked_count = 0;
    for row in &market.rows {
        if row.key.starts_with("user:") || row.plugin.is_some() {
            continue;
        }
        let item = super::store::catalog()
            .iter()
            .find(|r| r["sha256"] == row.key)
            .unwrap();
        if row.native {
            builtin_count += 1;
            assert!(row.local.is_some() && row.missing_api().is_none() && !row.downloadable());
            assert_ne!(item["unsupported"], true, "{}", row.title);
        } else if row.missing_api().is_some() {
            blocked_count += 1;
            assert!(!row.downloadable());
        }
        if item["nativePort"] == true
            || item["nativeInput"].is_string()
            || item["pixelCompat"] == true
        {
            assert!(row.native, "no renderer for {}", row.title);
            assert!(
                row.preview.unwrap().as_flattened().iter().any(|&v| v > 0),
                "empty preview: {}",
                row.title
            );
        }
        if item["unsupported"] == true {
            assert!(item["incompatibleReason"].is_string());
            assert!(!row.native && !row.downloadable());
        }
    }
    println!("{builtin_count} built-in listings; {blocked_count} unavailable");
}
