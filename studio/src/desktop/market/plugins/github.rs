//! Only repositories explicitly listed by the user are queried. Pin raw
//! downloads to a resolved commit, not a moving branch or a tree object.
use super::*;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub(super) struct Source {
    repo: String,
    commit: String,
    folder: String,
    pub(super) raw: String,
}

fn segment(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
pub(in crate::desktop::market) fn repository(s: &str) -> bool {
    s.split_once('/')
        .is_some_and(|(owner, name)| segment(owner) && segment(name))
}
pub(super) fn repos() -> Vec<String> {
    let Ok(data) = read(&root().join("sources.txt"), MAX_MANIFEST) else {
        return vec![];
    };
    String::from_utf8_lossy(&data)
        .lines()
        .map(str::trim)
        .filter(|s| repository(s))
        .take(16)
        .map(str::to_owned)
        .collect()
}
fn index(repo: &str) -> PathBuf {
    cache()
        .join("discovery")
        .join(format!("{}.json", digest(repo.as_bytes())))
}
pub(in crate::desktop::market) fn fetch(url: &str, max: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(12))
        .build()
        .get(url)
        .set("User-Agent", "RGB-Nexus-Studio")
        .call()
        .map_err(|e| e.to_string())?
        .into_reader()
        .take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > max {
        return Err("File too large".into());
    }
    Ok(bytes)
}
impl Source {
    fn valid(&self) -> bool {
        repository(&self.repo)
            && self.commit.len() == 40
            && self.commit.bytes().all(|b| b.is_ascii_hexdigit())
            && self.folder.len() <= 256
            && (self.folder.is_empty()
                || self
                    .folder
                    .strip_suffix('/')
                    .is_some_and(|s| s.split('/').all(segment)))
    }
    pub(super) fn url(&self) -> String {
        format!(
            "https://github.com/{}/tree/{}/{}",
            self.repo, self.commit, self.folder
        )
    }
    fn raw_url(&self, name: &str) -> String {
        format!(
            "https://raw.githubusercontent.com/{}/{}/{}{name}",
            self.repo, self.commit, self.folder
        )
    }
    pub(super) fn download(&self) -> Result<Vec<u8>, String> {
        if !self.valid() {
            return Err("Invalid GitHub source".into());
        }
        fetch(&self.raw_url("effect.wasm"), MAX_MODULE)
    }
}
pub(in crate::desktop::market) fn publish(path: &Path, data: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)
        .and_then(|_| fs::rename(tmp, path))
        .map_err(|e| e.to_string())
}
fn collect(
    repo: &str,
    get: impl Fn(&str, usize) -> Result<Vec<u8>, String>,
) -> Result<Vec<Source>, String> {
    if !repository(repo) {
        return Err("Invalid repository".into());
    }
    let head = get(
        &format!("https://api.github.com/repos/{repo}/commits/HEAD"),
        2_000_000,
    )?;
    let head: Value = serde_json::from_slice(&head).map_err(|e| e.to_string())?;
    let commit = head["sha"].as_str().ok_or("Missing commit")?;
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid commit".into());
    }
    let bytes = get(
        &format!("https://api.github.com/repos/{repo}/git/trees/{commit}?recursive=1"),
        2_000_000,
    )?;
    let tree: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if tree["truncated"] == true {
        return Err("Incomplete repository tree".into());
    }
    let mut entries = vec![];
    for item in tree["tree"].as_array().ok_or("Missing tree")? {
        if item["type"] != "blob" {
            continue;
        }
        let Some(folder) = item["path"]
            .as_str()
            .and_then(|s| s.strip_suffix("plugin.toml"))
        else {
            continue;
        };
        let mut src = Source {
            repo: repo.into(),
            commit: commit.into(),
            folder: folder.into(),
            raw: String::new(),
        };
        if !src.valid() {
            continue;
        }
        if entries.len() >= 64 {
            return Err("Too many plugins".into());
        }
        src.raw = String::from_utf8(get(&src.raw_url("plugin.toml"), MAX_MANIFEST)?)
            .map_err(|e| e.to_string())?;
        entries.push(src);
    }
    Ok(entries)
}

pub(super) fn refresh(repos: Vec<String>) {
    for repo in repos {
        if let Ok(entries) = collect(&repo, fetch) {
            let path = index(&repo);
            if let Ok(bytes) = serde_json::to_vec(&entries) {
                let _ = fs::create_dir_all(path.parent().unwrap());
                let _ = publish(&path, &bytes);
            }
        }
    }
}
pub(super) fn cached() -> Vec<Plugin> {
    let mut out = vec![];
    for repo in repos() {
        let Ok(bytes) = read(&index(&repo), 2_000_000) else {
            continue;
        };
        let Ok(entries) = serde_json::from_slice::<Vec<Source>>(&bytes) else {
            continue;
        };
        for src in entries.into_iter().take(64) {
            if src.repo != repo || !src.valid() {
                continue;
            }
            let dir = cache().join("plugins").join(digest(src.raw.as_bytes()));
            if let Some(p) = Plugin::parse(src.raw.as_bytes(), dir, Some(src.clone())) {
                out.push(p);
            }
        }
    }
    out
}

#[test]
fn repository_scan_pins_modules_and_skips_unsafe_paths() {
    let rev = "a".repeat(40);
    let list=collect("org/repo",|url,_|{
        if url.ends_with("/commits/HEAD") {return Ok(json!({"sha":rev}).to_string().into_bytes());}
        if url==format!("https://api.github.com/repos/org/repo/git/trees/{rev}?recursive=1") {
            return Ok(json!({"sha":"different-tree-id","tree":[{"type":"blob","path":"one/plugin.toml"},{"type":"blob","path":"../plugin.toml"},{"type":"blob","path":"notplugin.toml"}]}).to_string().into_bytes());
        }
        assert_eq!(url,format!("https://raw.githubusercontent.com/org/repo/{rev}/one/plugin.toml"));
        Ok(vec![])
    }).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(
        list[0].raw_url("effect.wasm"),
        format!("https://raw.githubusercontent.com/org/repo/{rev}/one/effect.wasm")
    );
    for bad in [
        "../repo",
        "org/name?query",
        "https://example.org",
        "foo/bar/baz",
    ] {
        assert!(!repository(bad));
    }
}
