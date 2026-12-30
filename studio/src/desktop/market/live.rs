//! Live GitHub discovery. Only metadata is cached; candidate code is never
//! evaluated during search. Installation re-fetches the exact commit and
//! checks the digest before using the same offline probe as local imports.
use super::{cache, imports, plugins::github, Category, Listing, Market};
use crate::desktop::{native, store};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{Cursor, Read},
    path::Path,
    sync::{mpsc, LazyLock},
    thread,
    time::{Duration, Instant},
};
use url::Url;
#[cfg(test)]
mod tests;

const SCRIPT_LIMIT: usize = 2_000_000;
const INDEX_LIMIT: usize = 8_000_000;
const QUERIES: [&str; 11] = [
    "signalrgb effects",
    "signalrgb lightscripts",
    "signalrgb effect",
    "lightscript signalrgb",
    "signalrgb language:HTML",
    "topic:signalrgb language:HTML",
    "signalrgb in:readme lightscript",
    "signalrgb in:readme \"engine.audio\"",
    "\"SignalRGB\" \"audio reactive\" in:readme language:HTML",
    "\"signalrgb\" \"lightscripts\" in:readme",
    "signalrgb in:name language:HTML",
];

fn encoded(path: &str) -> String {
    let mut url = Url::parse("https://github.com/").unwrap();
    url.path_segments_mut()
        .unwrap()
        .pop_if_empty()
        .extend(path.split('/'));
    url.path()[1..].to_string()
}

// Index the primary source and every known mirror independently of branch
// or commit. Hash matching also catches unchanged files in forks and renames.
#[derive(Default)]
struct Ports {
    hashes: HashMap<&'static str, &'static str>,
    sources: HashMap<(String, String), &'static str>,
}
static PORTS: LazyLock<Ports> = LazyLock::new(|| {
    let mut ports = Ports::default();
    for row in store::catalog() {
        let Some(file) = row["converted"].as_str() else {
            continue;
        };
        ports.hashes.insert(row["sha256"].as_str().unwrap(), file);
        ports.sources.insert(
            (
                row["repo"].as_str().unwrap().to_ascii_lowercase(),
                encoded(row["path"].as_str().unwrap()),
            ),
            file,
        );
        for link in row["mirrors"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if let Some((repo, tail)) = link
                .strip_prefix("https://github.com/")
                .and_then(|s| s.split_once("/blob/"))
            {
                if let Some((_, path)) = tail.split_once('/') {
                    ports
                        .sources
                        .insert((repo.to_ascii_lowercase(), path.to_owned()), file);
                }
            }
        }
    }
    ports
});
fn converted(repo: &str, path: &str, hash: &str) -> bool {
    PORTS.hashes.contains_key(hash)
        || PORTS
            .sources
            .contains_key(&(repo.to_ascii_lowercase(), encoded(path)))
}
pub(super) fn has_port(key: &str) -> bool {
    PORTS
        .hashes
        .contains_key(key.strip_prefix("user:").unwrap_or(key))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Entry {
    repo: String,
    commit: String,
    path: String,
    hash: String,
    title: String,
    license: String,
    audio: bool,
    reactive: bool,
}
fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 1024
        && !path.contains('\\')
        && !path.chars().any(char::is_control)
        && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
}
fn hex(s: &str, n: usize) -> bool {
    s.len() == n
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
impl Entry {
    fn valid(&self) -> bool {
        github::repository(&self.repo)
            && valid_path(&self.path)
            && html_path(&self.path)
            && hex(&self.commit, 40)
            && hex(&self.hash, 64)
            && self.title.len() <= 384
            && self.license.len() <= 120
            && !converted(&self.repo, &self.path, &self.hash)
    }
    fn url(&self, raw: bool) -> String {
        let path = encoded(&self.path);
        if raw {
            format!(
                "https://raw.githubusercontent.com/{}/{}/{path}",
                self.repo, self.commit
            )
        } else {
            format!(
                "https://github.com/{}/blob/{}/{path}",
                self.repo, self.commit
            )
        }
    }
    pub(super) fn install(&self) -> Result<(), String> {
        if !self.valid() {
            return Err("Invalid Lightscript source".into());
        }
        self.install_bytes(github::fetch(&self.url(true), SCRIPT_LIMIT)?)
    }
    fn install_bytes(&self, bytes: Vec<u8>) -> Result<(), String> {
        if format!("{:x}", Sha256::digest(&bytes)) != self.hash {
            return Err("Révision modifiée sur GitHub".into());
        }
        let html = String::from_utf8(bytes).map_err(|e| e.to_string())?;
        imports::save(html, Path::new(&self.path)).map(|_| ())
    }
    fn listing(self) -> Listing {
        let category = if self.audio {
            Category::Audio
        } else if self.reactive {
            Category::Reactive
        } else {
            Category::Visual
        };
        Listing {
            key: format!("user:{}", self.hash),
            title: self.title.clone(),
            url: self.url(false),
            repo: self.repo.clone(),
            license: self.license.clone(),
            category,
            search: format!("{} {} {} lightscript", self.title, self.repo, self.path)
                .to_lowercase(),
            triggers: if self.reactive {
                vec![super::Trigger::Event]
            } else {
                vec![]
            },
            source: 1,
            origins: vec![1],
            native: false,
            live: Some(self),
            plugin: None,
            aliases: vec![],
            variant_name: None,
            unavailable: None,
            bundled: None,
            local: None,
            preview: None,
            reason: String::new(),
        }
    }
}
struct Repo {
    name: String,
    branch: String,
    size: u64,
    license: String,
}
fn parse_repo(v: &Value) -> Option<Repo> {
    let name = v["full_name"].as_str()?;
    let branch = v["default_branch"].as_str()?;
    if !github::repository(name) || !valid_path(branch) {
        return None;
    }
    Some(Repo {
        name: name.into(),
        branch: branch.into(),
        size: v["size"].as_u64().unwrap_or_default(),
        license: v["license"]["spdx_id"]
            .as_str()
            .unwrap_or("NOASSERTION")
            .to_string(),
    })
}
fn html_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    (lower.ends_with(".html") || lower.ends_with(".htm"))
        && ![
            "index.html",
            "combiner.html",
            "component_editor.html",
            "preview.html",
            "builder.html",
            "configurator.html",
        ]
        .contains(&lower.rsplit('/').next().unwrap())
        && ![
            "testdata/",
            "test/harness/",
            "node_modules/",
            "tests/fixtures/",
        ]
        .iter()
        .any(|s| lower.contains(s))
}
fn candidate(repo: &Repo, commit: &str, path: &str, bytes: &[u8]) -> Option<Entry> {
    static CANVAS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<canvas\b").unwrap());
    static HINT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)<meta\s+[^>]*(property|author|description)|\bengine\s*[?.]|signalrgb|lightscript|<canvas[^>]*width\s*=\s*['"]?320"#).unwrap()
    });
    if !html_path(path) || !valid_path(path) || bytes.len() > SCRIPT_LIMIT {
        return None;
    }
    let html = std::str::from_utf8(bytes).ok()?;
    if !CANVAS.is_match(html) || !HINT.is_match(html) || !native::has_script(html) {
        return None;
    }
    let hash = format!("{:x}", Sha256::digest(bytes));
    if converted(&repo.name, path, &hash) {
        return None;
    }
    let (category, triggers) = native::classify(html);
    Some(Entry {
        repo: repo.name.clone(),
        commit: commit.into(),
        path: path.into(),
        hash,
        title: imports::title(html, Path::new(path)),
        license: repo.license.clone(),
        audio: category == Category::Audio,
        reactive: !triggers.is_empty(),
    })
}

fn archive(repo: &Repo, bytes: Vec<u8>) -> Result<Vec<Entry>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let rev = std::str::from_utf8(zip.comment())
        .map_err(|e| e.to_string())?
        .to_owned();
    if !hex(&rev, 40) {
        return Err("Missing archive commit".into());
    }
    let mut rows = vec![];
    let mut budget = 32_000_000usize;
    for i in 0..zip.len() {
        let file = zip.by_index(i).map_err(|e| e.to_string())?;
        let Some((_, path)) = file.name().split_once('/') else {
            continue;
        };
        if !html_path(path)
            || !valid_path(path)
            || file.size() > SCRIPT_LIMIT as u64
            || converted(&repo.name, path, "")
        {
            continue;
        }
        let path = path.to_string();
        let mut bytes = vec![];
        file.take(SCRIPT_LIMIT as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        budget = budget.checked_sub(bytes.len()).ok_or("Archive too large")?;
        if let Some(e) = candidate(repo, &rev, &path, &bytes) {
            rows.push(e);
        }
    }
    Ok(rows)
}

fn get_json(url: &str) -> Result<Value, String> {
    serde_json::from_slice(&github::fetch(url, INDEX_LIMIT)?).map_err(|e| e.to_string())
}
fn scan(repo: &Repo) -> Result<Vec<Entry>, String> {
    let branch = encoded(&repo.branch);
    if repo.size <= 15000 {
        let url = format!(
            "https://codeload.github.com/{}/zip/refs/heads/{branch}",
            repo.name
        );
        if let Ok(rows) = github::fetch(&url, 16_000_000).and_then(|bytes| archive(repo, bytes)) {
            return Ok(rows);
        }
    }
    // Avoid downloading assets from large repositories. A tree SHA is not a commit.
    let api = format!("https://api.github.com/repos/{}", repo.name);
    let head = get_json(&format!("{api}/commits/HEAD"))?;
    let rev = head["sha"]
        .as_str()
        .filter(|s| hex(s, 40))
        .ok_or("Missing commit")?;
    let tree = get_json(&format!("{api}/git/trees/{rev}?recursive=1"))?;
    if tree["truncated"] == true {
        return Err("Incomplete repository tree".into());
    }
    let mut rows = vec![];
    let mut budget = 32_000_000usize;
    for file in tree["tree"]
        .as_array()
        .ok_or("Missing tree")?
        .iter()
        .filter(|v| v["type"] == "blob")
    {
        let Some(path) = file["path"].as_str() else {
            continue;
        };
        if !valid_path(path)
            || !html_path(path)
            || file["size"].as_u64().unwrap_or_default() > SCRIPT_LIMIT as u64
            || converted(&repo.name, path, "")
        {
            continue;
        }
        let url = format!(
            "https://raw.githubusercontent.com/{}/{rev}/{}",
            repo.name,
            encoded(path)
        );
        let bytes = github::fetch(&url, SCRIPT_LIMIT)?;
        budget = budget
            .checked_sub(bytes.len())
            .ok_or("Repository too large")?;
        if let Some(e) = candidate(repo, rev, path, &bytes) {
            rows.push(e);
        }
    }
    Ok(rows)
}

fn search_url(query: &str, page: usize) -> String {
    let mut url = Url::parse("https://api.github.com/search/repositories").unwrap();
    url.query_pairs_mut()
        .append_pair("q", query)
        .append_pair("per_page", "100")
        .append_pair("page", &page.to_string());
    url.into()
}

#[derive(Default, Serialize, Deserialize)]
struct Snapshot {
    pushed: String,
    entries: Vec<Entry>,
}
type Index = std::collections::BTreeMap<String, Snapshot>;
fn index_path() -> std::path::PathBuf {
    cache().join("discovery/lightscripts.json")
}
fn index() -> Index {
    let mut bytes = vec![];
    if let Ok(file) = fs::File::open(index_path()) {
        if file
            .take(INDEX_LIMIT as u64 + 1)
            .read_to_end(&mut bytes)
            .is_ok()
            && bytes.len() <= INDEX_LIMIT
        {
            return serde_json::from_slice(&bytes).unwrap_or_default();
        }
    }
    Index::new()
}
pub(super) fn cached() -> Vec<Entry> {
    index().into_values().flat_map(|s| s.entries).collect()
}
fn publish(data: &Index) -> Result<(), String> {
    let path = index_path();
    let bytes = serde_json::to_vec(data).map_err(|e| e.to_string())?;
    if bytes.len() > INDEX_LIMIT {
        return Err("Index too large".into());
    }
    fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    github::publish(&path, &bytes)
}

enum Event {
    Results(Vec<Entry>),
    Progress(usize),
    Finished(bool),
}
fn discover(tx: mpsc::SyncSender<Event>) {
    let mut data = index();
    let mut seen = HashSet::new();
    let mut complete = true;
    let mut pages = HashSet::new();
    let mut next = Instant::now();
    // Search has a separate, low anonymous request quota. Space searches out;
    // archive downloads run between them. Never send text typed in the UI.
    'search: for page in 1..=10 {
        let mut more = false;
        for query in QUERIES {
            if page > 1 && !pages.contains(query) {
                continue;
            }
            thread::sleep(next.saturating_duration_since(Instant::now()));
            next = Instant::now() + Duration::from_secs(7);
            let result = match get_json(&search_url(query, page)) {
                Ok(result) => result,
                Err(_) => {
                    complete = false;
                    break 'search;
                }
            };
            let Some(items) = result["items"].as_array() else {
                complete = false;
                break 'search;
            };
            if result["incomplete_results"] == true {
                complete = false;
            }
            if items.len() == 100 {
                pages.insert(query);
                more = true;
            } else {
                pages.remove(query);
            }
            for item in items {
                let Some(repo) = parse_repo(item) else {
                    continue;
                };
                let key = repo.name.to_ascii_lowercase();
                if !seen.insert(key.clone()) {
                    continue;
                }
                if tx.send(Event::Progress(seen.len())).is_err() {
                    return;
                }
                let pushed = item["pushed_at"].as_str().unwrap_or_default();
                if !pushed.is_empty() && data.get(&key).is_some_and(|s| s.pushed == pushed) {
                    continue;
                }
                let Ok(entries) = scan(&repo) else {
                    complete = false;
                    continue;
                };
                let changed =
                    !entries.is_empty() || data.get(&key).is_some_and(|s| !s.entries.is_empty());
                data.insert(
                    key,
                    Snapshot {
                        pushed: pushed.to_owned(),
                        entries,
                    },
                );
                if changed
                    && tx
                        .send(Event::Results(
                            data.values()
                                .flat_map(|s| s.entries.iter().cloned())
                                .collect(),
                        ))
                        .is_err()
                {
                    return;
                }
            }
            if publish(&data).is_err() {
                complete = false;
            }
        }
        if !more {
            break;
        }
    }
    if complete {
        data.retain(|name, _| seen.contains(name));
        complete = publish(&data).is_ok();
        let _ = tx.send(Event::Results(
            data.into_values().flat_map(|s| s.entries).collect(),
        ));
    }
    let _ = tx.send(Event::Finished(complete));
}

#[derive(Default)]
pub(in crate::desktop) struct Search {
    rx: Option<mpsc::Receiver<Event>>,
    last: Option<Instant>,
    partial: bool,
    count: usize,
}
impl Search {
    pub(in crate::desktop) fn label(&self) -> &'static str {
        if self.rx.is_some() {
            "GitHub…"
        } else if self.partial {
            "GitHub !"
        } else {
            "↻ GitHub"
        }
    }
    pub(in crate::desktop) fn status(&self) -> Option<(&'static str, usize)> {
        if self.rx.is_some() {
            Some(("Dépôts GitHub", self.count))
        } else if self.partial {
            Some(("GitHub · Résultats partiels", self.count))
        } else {
            None
        }
    }
    pub(in crate::desktop) fn start(&mut self) {
        if self.rx.is_some() {
            return;
        }
        self.count = 0;
        let (tx, rx) = mpsc::sync_channel(2);
        self.rx = Some(rx);
        self.last = Some(Instant::now());
        thread::spawn(move || discover(tx));
    }
}
impl Market {
    pub(super) fn merge_live(&mut self, entries: Vec<Entry>) {
        self.rows
            .retain(|row| row.live.is_none() || row.local.is_some());
        let mut known: HashSet<_> = self
            .rows
            .iter()
            .flat_map(Listing::variants)
            .filter(|r| !r.key.starts_with("user:"))
            .map(|r| r.key.clone())
            .collect();
        let installed: HashMap<_, _> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.key.starts_with("user:") && r.local.is_some())
            .map(|(i, r)| (r.key.clone(), i))
            .collect();
        for entry in entries {
            if entry.valid() && known.insert(entry.hash.clone()) {
                let mut listing = entry.listing();
                if let Some(&i) = installed.get(&listing.key) {
                    let old = &self.rows[i];
                    listing.local = old.local.clone();
                    listing.preview = old.preview;
                    listing.category = old.category;
                    listing.triggers.clone_from(&old.triggers);
                    self.rows[i] = listing;
                } else {
                    self.rows.push(listing);
                }
            }
        }
        self.turn(0);
    }
    pub(in crate::desktop) fn poll_lightscripts(&mut self, open: bool) -> bool {
        if self.pending.is_some() {
            return false;
        }
        if open
            && self.source <= 1
            && self
                .lightscripts
                .last
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(3600))
        {
            self.lightscripts.start();
        }
        let Some(rx) = &self.lightscripts.rx else {
            return false;
        };
        let mut latest = None;
        let mut finished = None;
        loop {
            match rx.try_recv() {
                Ok(Event::Progress(n)) => self.lightscripts.count = n,
                Ok(Event::Results(rows)) => latest = Some(rows),
                Ok(Event::Finished(ok)) => {
                    finished = Some(ok);
                    break;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    finished = Some(false);
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        if let Some(ok) = finished {
            self.lightscripts.rx = None;
            self.lightscripts.partial = !ok;
        }
        if let Some(rows) = latest {
            self.merge_live(rows);
            return true;
        }
        false
    }
}
