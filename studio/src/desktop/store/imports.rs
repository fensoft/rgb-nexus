//! A private, content-addressed copy, never a path supplied by a profile.
//! Keep the thumbnail and source in one atomic file. Listing it does not run JS.
use super::*;
use std::path::Path;

const INVALID: &str = "Lightscript incompatible";
const IO_ERROR: &str = "Import impossible";

pub struct Script {
    pub id: String,
    pub title: String,
    pub preview: Frame,
    pub html: String,
}

fn dir() -> PathBuf {
    market::cache().join("imports")
}

fn file(id: &str) -> Result<PathBuf, String> {
    let key = id.strip_prefix("user:").ok_or(INVALID)?;
    if key.len() != 64 || !key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(INVALID.into());
    }
    Ok(dir().join(format!("{key}.json")))
}

fn identifier(html: &str) -> String {
    format!("user:{:x}", Sha256::digest(html.as_bytes()))
}

pub(in crate::desktop) fn read(id: &str) -> Result<Script, String> {
    // A JSON string can expand each source byte to a six-byte escape.
    let raw = read_limited(&file(id)?, SCRIPT_LIMIT * 6 + 4096)?;
    let mut data: Value = serde_json::from_slice(&raw).map_err(|_| INVALID)?;
    let entry = data.as_object_mut().ok_or(INVALID)?;
    let Some(Value::String(html)) = entry.remove("html") else {
        return Err(INVALID.into());
    };
    if html.len() > SCRIPT_LIMIT || identifier(&html) != id {
        return Err(INVALID.into());
    }
    let title = entry.get("title").and_then(Value::as_str).ok_or(INVALID)?;
    if title.is_empty() || title.chars().count() > 96 || title.chars().any(char::is_control) {
        return Err(INVALID.into());
    }
    let title = title.into();
    let preview: Vec<[u8; 3]> =
        serde_json::from_value(entry.remove("preview").ok_or(INVALID)?).map_err(|_| INVALID)?;
    Ok(Script {
        id: id.into(),
        title,
        preview: preview.try_into().map_err(|_| INVALID)?,
        html,
    })
}

pub fn installed() -> impl Iterator<Item = Script> {
    let mut ids = Vec::new();
    for entry in fs::read_dir(dir()).into_iter().flatten().flatten() {
        if let Some(key) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.strip_suffix(".json"))
        {
            ids.push(format!("user:{key}"));
        }
    }
    ids.sort_unstable();
    ids.into_iter().filter_map(|id| read(&id).ok())
}

pub fn remove(id: &str) -> Result<(), String> {
    fs::remove_file(file(id)?).map_err(|e| e.to_string())
}

pub(in crate::desktop) fn title(html: &str, path: &Path) -> String {
    static TITLE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?is)<title\b[^>]*>([^<]*)</title\s*>").unwrap());
    let name = TITLE
        .captures(html)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim())
        .filter(|s| !s.is_empty())
        .or_else(|| path.file_stem()?.to_str())
        .unwrap_or("Lightscript");
    let text = name.replace("&amp;", "&").replace("&quot;", "\"");
    let clean: String = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(96)
        .collect();
    if clean.is_empty() {
        "Lightscript".into()
    } else {
        clean
    }
}

pub fn import(path: &Path) -> Result<Script, String> {
    if !path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("html") || s.eq_ignore_ascii_case("htm"))
        || !path.is_file()
    {
        return Err(INVALID.into());
    }
    let html = String::from_utf8(read_limited(path, SCRIPT_LIMIT)?).map_err(|_| INVALID)?;
    save(html, path)
}

pub(in crate::desktop) fn save(html: String, path: &Path) -> Result<Script, String> {
    if html.len() > SCRIPT_LIMIT { return Err(INVALID.into()); }
    let id = identifier(&html);
    if let Ok(existing) = read(&id) {
        return Ok(existing);
    }
    if !native::has_script(&html) {
        return Err(INVALID.into());
    }
    // Darkness is valid for a delayed, interactive or audio-driven layer.
    // Same memory, stack and execution limits as the offline catalogue probe.
    let preview = std::panic::catch_unwind(|| native::probe(&html))
        .map_err(|_| INVALID)?
        .map_err(|_| INVALID)?;
    let title = title(&html, path);
    let bytes = serde_json::to_vec(&json!({
        "title": title, "preview": preview.as_slice(), "html": html
    }))
    .map_err(|_| IO_ERROR)?;
    fs::create_dir_all(dir()).map_err(|_| IO_ERROR)?;
    let dest = file(&id)?;
    let tmp = dest.with_extension(format!("{}.tmp", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut out = options.open(&tmp).map_err(|_| IO_ERROR)?;
    let written = out.write_all(&bytes).and_then(|_| out.sync_all());
    drop(out);
    if written.and_then(|_| fs::rename(&tmp, dest)).is_err() {
        let _ = fs::remove_file(tmp);
        return Err(IO_ERROR.into());
    }
    Ok(Script {
        id,
        title,
        preview,
        html,
    })
}
