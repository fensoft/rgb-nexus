use super::Value;
use std::{
    fs,
    path::PathBuf,
    thread::{self, JoinHandle},
};
pub(super) fn cache() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("RgbHub/market")
}
pub const SOURCES: [&str; 7] = [
    "Tous",
    "Lightscript",
    "Pixelblaze",
    "WLED",
    "LedFx",
    "OpenRGB",
    "FastLED",
];
pub struct Listing {
    aliases: Vec<Listing>,
    pub origins: Vec<usize>,
    pub source: usize,
    unsupported: bool,
    pub title: String,
    pub repo: String,
    pub url: String,
    pub audio: bool,
    pub local: Option<String>,
    bundled: Option<String>,
    pub license: String,
    pub key: String,
    pub reason: String,
    pub preview: Option<crate::desktop::Frame>,
    search: String,
}
pub struct Market {
    pub rows: Vec<Listing>,
    pub page: usize,
    pub filter: usize,
    pub query: String,
    pub editing: bool,
    pub source: usize,
    pub pending: Option<(String, JoinHandle<Result<(), String>>)>,
}
pub const PAGE: usize = 7;
impl Listing {
    pub fn variants(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self).chain(self.aliases.iter())
    }
    pub fn variant(&self, source: usize) -> &Self {
        self.variants().find(|r| r.source == source).unwrap_or(self)
    }
    pub fn owns(&self, id: &str) -> bool {
        id.strip_prefix("market:")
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
        if self.unsupported {
            return Some(if self.source == 2 {
                "Pixelblaze · API non prise en charge"
            } else {
                "Adaptation non disponible"
            });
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
                Some("Télémétrie iRacing requise")
            }
            _ => None,
        }
    }

    fn refresh(&mut self) {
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
        let Ok(raw) = fs::read(dir.join(format!("{}.json", self.key))) else {
            return;
        };
        let Ok(v) = serde_json::from_slice::<Value>(&raw) else {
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
    pub fn uninstall(&mut self, name: String) -> Option<String> {
        let row = self
            .rows
            .iter_mut()
            .find(|r| r.local.as_ref() == Some(&name))?;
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
        if let Some(r) = self
            .rows
            .iter_mut()
            .find(|r| r.key == key && r.bundled.is_some())
        {
            if fs::remove_file(cache().join(format!("{key}.disabled"))).is_ok() {
                r.reason.clear();
                r.refresh()
            } else {
                r.reason = "Installation impossible".into()
            }
            return;
        }
        if self.pending.is_some() {
            return;
        }
        let id = key.clone();
        self.pending = Some((key, thread::spawn(move || super::store::install(&id))));
    }
    pub fn poll(&mut self) -> Option<String> {
        if !self.pending.as_ref()?.1.is_finished() {
            return None;
        }
        let (key, worker) = self.pending.take()?;
        let result = worker
            .join()
            .unwrap_or_else(|_| Err("Installation failed".into()));
        let row = self.rows.iter_mut().find(|r| r.key == key)?;
        if let Err(e) = result {
            row.reason = e;
            return None;
        }
        row.refresh();
        if row.local.is_none() && row.reason.is_empty() {
            row.reason = "Téléchargement impossible".into();
        }
        row.local.clone()
    }
    #[cfg(test)]
    pub fn new() -> Self {
        Self::for_profile(&super::Profile::parse("{}"))
    }
    pub fn for_profile(profile: &super::Profile) -> Self {
        let data: Value = serde_json::from_str(include_str!("../../../assets/catalogs/lightscripts.json"))
            .expect("catalogue JSON");
        let pixels: Vec<Value> =
            serde_json::from_str(include_str!("../../../assets/catalogs/pixelblaze.json")).unwrap();
        let packs: Vec<Value> = serde_json::from_str(include_str!("../../../assets/catalogs/packs.json")).unwrap();
        let mut seen = std::collections::HashSet::new();
        let mut rows: Vec<Listing> = Vec::new();
        let mut groups = std::collections::HashMap::<(&str, bool), usize>::new();
        for r in data["effects"]
            .as_array()
            .unwrap()
            .iter()
            .chain(&pixels)
            .chain(&packs)
            .filter(|r| seen.insert(r["sha256"].as_str().unwrap()))
        {
            let field = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
            let title = field("title");
            let repo = field("repo");
            let search = format!("{} {} {}", title, repo, field("path")).to_lowercase();
            let source = SOURCES.iter().position(|&s| s == repo).unwrap_or(1);
            let mut row = Listing {
                aliases: vec![],
                origins: vec![source],
                source,
                unsupported: r["unsupported"] == true,
                key: field("sha256"),
                reason: String::new(),
                preview: None,
                title,
                repo,
                url: field("url"),
                audio: r["audio"] == true,
                bundled: r["local"].as_str().map(String::from),
                local: r["local"].as_str().map(String::from),
                license: field("license"),
                search,
            };
            row.refresh();
            if let Some(recipe) = r["recipe"].as_str() {
                let id = (recipe, row.audio);
                if let Some(&j) = groups.get(&id) {
                    rows[j].merge(row, profile);
                    continue;
                }
                groups.insert(id, rows.len());
            }
            rows.push(row);
        }
        Self {
            rows,
            page: 0,
            filter: 0,
            query: String::new(),
            editing: false,
            source: 0,
            pending: None,
        }
    }
    pub fn display<'a>(&self, row: &'a Listing) -> &'a Listing {
        let q = self.query.to_lowercase();
        if !q.is_empty() {
            if let Some(hit) = row.variants().find(|r| {
                (self.source == 0 || r.source == self.source)
                    && q.split_whitespace().all(|w| r.search.contains(w))
            }) {
                return hit;
            }
        }
        row.variant(self.source)
    }
    pub fn matches(&self) -> Vec<&Listing> {
        let q = self.query.to_lowercase();
        self.rows
            .iter()
            .filter(|r| self.source == 0 || r.origins.contains(&self.source))
            .filter(|r| match self.filter {
                1 => r.audio,
                2 => !r.audio,
                3 => r.local.is_some(),
                _ => true,
            })
            .filter(|r| {
                q.split_whitespace()
                    .all(|word| r.variants().any(|v| v.search.contains(word)))
            })
            .collect()
    }
    pub fn turn(&mut self, step: i32) {
        let pages = self.matches().len().div_ceil(PAGE).max(1);
        self.page = (self.page as i32 + step).rem_euclid(pages as i32) as usize;
    }
    pub fn input(&mut self, key: u32) {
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
    #[ignore = "requires network and marketplace cache"]
    fn install_from_market() {
        let mut m = Market::new();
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
        let mut m = Market::new();
        let groups: Vec<_> = m
            .rows
            .iter()
            .filter(|r| r.origins.iter().any(|s| *s == 3 || *s == 4) && !r.unsupported)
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
                .filter(|r| r.source >= 3 && !r.unsupported)
                .count(),
            243
        );
    }
    #[test]
    fn filters() {
        let mut m = Market::new();
        let total = m.rows.len();
        assert!(total > 100);
        assert!(m
            .rows
            .iter()
            .all(|r| r.url.starts_with("https://") || r.bundled.is_some()));
        m.filter = 1;
        let audio = m.matches().len();
        assert!(audio > 0);
        m.filter = 2;
        assert_eq!(audio + m.matches().len(), total);
        m.filter = 3;
        assert!(m.matches().iter().all(|r| r.local.is_some()));
        m.filter = 0;
        for source in 2..SOURCES.len() {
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
