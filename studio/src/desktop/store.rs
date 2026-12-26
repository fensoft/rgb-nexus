use super::*;
pub(super) mod imports;

#[test]
fn original_profile_is_preserved_once() {
    let path = std::env::temp_dir().join(format!("rgb-migration-{}.json", std::process::id()));
    let copy = path.with_extension("pre-scene.json");
    let old = br#"{"model":"tkl","keys":[[1,2]]}"#;
    fs::write(&path, old).unwrap();
    preserve_legacy(&path).unwrap();
    fs::write(&path, "{}").unwrap();
    preserve_legacy(&path).unwrap();
    assert_eq!(fs::read(&copy).unwrap(), old);
    fs::remove_file(copy).unwrap();
    fs::remove_file(path).unwrap();
}

/// Keep the original file byte-for-byte before the first v2 profile save.
pub(super) fn preserve_legacy(path: &std::path::Path) -> std::io::Result<()> {
    let backup = path.with_extension("pre-scene.json");
    if backup.exists() || !path.exists() {
        return Ok(());
    }
    let original = fs::read(path)?;
    if serde_json::from_slice::<Value>(&original).is_ok_and(|v| v["version"] == 2) {
        return Ok(());
    }
    let tmp = path.with_extension("pre-scene.tmp");
    fs::write(&tmp, original)?;
    fs::rename(tmp, backup)
}
use regex::Regex;
use sha2::{Digest, Sha256};
use std::sync::LazyLock;
const SCRIPT_LIMIT: usize = 2_000_000;
static ROWS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let v: Value =
        serde_json::from_str(include_str!("../../../assets/catalogs/lightscripts.json")).unwrap();
    let mut a = v["effects"].as_array().unwrap().clone();
    for src in [
        include_str!("../../../assets/catalogs/pixelblaze.json"),
        include_str!("../../../assets/catalogs/packs.json"),
    ] {
        a.extend(serde_json::from_str::<Vec<Value>>(src).unwrap());
    }
    a
});
fn lookup(id: &str) -> Result<&'static Value, String> {
    ROWS.iter()
        .find(|r| {
            if let Some(key) = id.strip_prefix("market:") {
                r["sha256"] == key
            } else {
                r["local"] == id
            }
        })
        .ok_or("Unknown effect".into())
}
// Preserve the original download digest even for legacy patterns whose generator
// inserted this adapter without a consumer. Only strip it AFTER verification.
const PIXEL_AUDIO_HOOK: &str = "audio(){const f=engine.audio.freq;frequencyData=Array.from({length:32},(_,i)=>(f[i*6]||0)/255);\n        energyAverage=engine.audio.density||0;maxFrequencyMagnitude=Math.max(...frequencyData);\n        maxFrequency=frequencyData.indexOf(maxFrequencyMagnitude)*625;}";

fn checked(row: &Value, data: Vec<u8>) -> Result<String, String> {
    if data.len() > SCRIPT_LIMIT || row["sha256"] != format!("{:x}", Sha256::digest(&data)) {
        return Err("Révision modifiée".into());
    }
    let mut html = String::from_utf8(data).map_err(|e| e.to_string())?;
    if row["unusedAudioHook"] == true && row["audio"] == false && row["repo"] == "Pixelblaze" {
        html = html.replacen(PIXEL_AUDIO_HOOK, "", 1);
    }
    if row["helpers"] == true {
        html = with_pixel_helpers(&html);
    }
    Ok(html)
}

// Use exactly the same wrapper for verification and rendering.
pub(super) fn with_pixel_helpers(html: &str) -> String {
    html.replacen(
        "const _program=",
        &format!(
            "{}\nconst _program=",
            include_str!("../../runtime/pixel_helpers.js")
        ),
        1,
    )
    .replace(
        "return _noise.get(x,y,z)*2-1",
        "return _noise.get(...[x,y,z].map((v,i)=>_wrap[i]?mod(v,_wrap[i]):v))*2-1",
    )
    .replace(
        "function resetTransform(){",
        "function resetTransform(){_tz=0;",
    )
    .replace("b*u+d*v+f,0)", "b*u+d*v+f,_tz)")
    .replace(
        "const _program=(function(){",
        "const _program=(function(){var livecount=0,secondcolor=0,timer=0;",
    )
}
fn read_limited(path: &std::path::Path, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = vec![];
    fs::File::open(path)
        .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "Import impossible")?;
    if bytes.len() > limit {
        return Err("Fichier trop volumineux".into());
    }
    Ok(bytes)
}

pub(super) fn marker(key: &str) -> Option<Value> {
    let path = market::cache().join(format!("{key}.json"));
    serde_json::from_slice(&read_limited(&path, 64 * 1024).ok()?).ok()
}

/// A saved layer can outlive an installation, even for bundled scripts.
pub fn load_installed(id: &str) -> Result<String, String> {
    if id.starts_with("user:") {
        return load(id);
    }
    let row = lookup(id)?;
    let key = row["sha256"].as_str().ok_or("Unknown effect")?;
    let installed = if id.starts_with("market:") {
        marker(key).is_some_and(|v| v["ok"] == true)
    } else {
        !market::cache()
            .join(format!("{key}.disabled"))
            .try_exists()
            .unwrap_or(true)
    };
    if !installed {
        return Err("Effect not installed".into());
    }
    load_catalogued(id, row)
}
pub fn load(id: &str) -> Result<String, String> {
    if id.starts_with("user:") {
        return Ok(imports::read(id)?.html);
    }
    load_catalogued(id, lookup(id)?)
}
fn load_catalogued(id: &str, row: &Value) -> Result<String, String> {
    let path = if let Some(k) = id.strip_prefix("market:") {
        market::cache().join(format!("{k}.html"))
    } else {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        exe.ancestors()
            .flat_map(|d| {
                [
                    d.join("assets").join(id),
                    d.join("Resources/assets").join(id),
                ]
            })
            .find(|p| p.is_file())
            .ok_or("Local script missing")?
    };
    checked(row, read_limited(&path, SCRIPT_LIMIT)?)
}
fn get(url: &str) -> Result<Vec<u8>, String> {
    let mut data = vec![];
    ureq::get(url)
        .timeout(Duration::from_secs(20))
        .call()
        .map_err(|e| e.to_string())?
        .into_reader()
        .take(SCRIPT_LIMIT as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() > SCRIPT_LIMIT {
        return Err("File too large".into());
    }
    Ok(data)
}
fn pixel(row: &Value, item: &Value) -> Result<Vec<u8>, String> {
    let sources = item["file"]["sources"]
        .as_object()
        .ok_or("Missing source")?;
    let raw = sources
        .values()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    let src = Regex::new(r"\bexport\s+(var|function|let|const)")
        .unwrap()
        .replace_all(&raw, "$1");
    let mut head=r#"<meta property="hubTempo" label="Tempo (%)" type="number" min="1" max="300" default="100">"#.to_string();
    let mut seen = std::collections::HashSet::new();
    let mut calls = vec![];
    let upper = Regex::new("([A-Z])").unwrap();
    for cap in Regex::new(r"function\s+(slider\w+)\s*\(")
        .unwrap()
        .captures_iter(&src)
    {
        let name = &cap[1];
        if !seen.insert(name.to_string()) {
            continue;
        }
        let label = upper.replace_all(&name[6..], " $1");
        let i = calls.len();
        head += &format!(
            r#"<meta property="pb{i}" label="{}" type="number" min="0" max="100" default="50">"#,
            label.trim()
        );
        calls.push(format!("{name}(window.pb{i}/100);"));
    }
    let hook = if row["audio"] == true || row["unusedAudioHook"] == true {
        PIXEL_AUDIO_HOOK
    } else {
        ""
    };
    let js = include_str!("../../runtime/pixelblaze.js")
        .replace("\r\n", "\n")
        .replace("/*CONTROLS*/", hook)
        .replace("/*SOURCE*/", &format!("{src}\n{}", calls.join("\n")));
    Ok(
        format!("{head}<canvas width=\"320\" height=\"200\"></canvas><script>\n{js}\n</script>")
            .into_bytes(),
    )
}
fn adapt(row: &Value) -> Vec<u8> {
    let header = r#"<meta property="tempo" type="number" label="Tempo (%)" min="1" max="300" default="100">
<meta property="hueFx" type="hue" label="Hue" min="0" max="360" default="0">
<meta property="gain" type="number" label="Gain (%)" min="0" max="200" default="100">
<meta property="scaleFx" type="number" label="Scale (%)" min="10" max="300" default="100">
<meta property="reverseFx" type="boolean" label="Reverse" default="false">
<canvas width="320" height="200"></canvas><script>"#;
    let audio = if row["audio"] == true {
        "const freq=engine.audio.freq,band=n=>(freq[clamp(n/199)*199|0]||0)/255\nconst avg=(start,end)=>freq.slice(start,end).reduce((a,b)=>a+b,0)/((end-start)*255)\nconst bass=avg(0,12),mid=avg(12,75),high=avg(75,200),level=(bass+mid+high)/3"
    } else {
        "const level=0,band=()=>0"
    };
    let js = include_str!("../../runtime/adapt.js")
        .replace("\r\n", "\n")
        .replace("/*AUDIO*/", audio)
        .replace("/*RECIPE*/", row["recipe"].as_str().unwrap());
    format!(
        "{header}// {}:{}\n{js}</script>",
        row["repo"].as_str().unwrap(),
        row["path"].as_str().unwrap()
    )
    .into_bytes()
}
pub fn install(key: &str) -> Result<(), String> {
    let row = lookup(&format!("market:{key}"))?;
    let data = if row["recipe"].is_string() {
        adapt(row)
    } else if row["repo"] == "Pixelblaze" {
        let raw = get(&format!(
            "https://patterns.electromage.com/api/v1/patterns/{}",
            row["path"].as_str().unwrap()
        ))?;
        pixel(
            row,
            &serde_json::from_slice(&raw).map_err(|e| e.to_string())?,
        )?
    } else {
        let urls =
            std::iter::once(&row["url"]).chain(row["mirrors"].as_array().into_iter().flatten());
        let mut found = None;
        for url in urls
            .filter_map(Value::as_str)
            .filter(|s| s.starts_with("https://github.com/"))
        {
            if let Ok(data) = get(&url
                .replace("github.com/", "raw.githubusercontent.com/")
                .replacen("/blob/", "/", 1))
            {
                if checked(row, data.clone()).is_ok() {
                    found = Some(data);
                    break;
                }
            }
        }
        found.ok_or("Download or digest failed")?
    };
    let html = checked(row, data.clone())?;
    let preview = native::probe(&html)?;
    let dir = market::cache();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (ext, b) in [
        ("html", data.as_slice()),
        ("rgb", preview.as_flattened()),
        ("json", br#"{"ok":true,"native":true}"#.as_slice()),
    ] {
        let dest = dir.join(format!("{key}.{ext}"));
        let tmp = dir.join(format!("{key}.{ext}.tmp"));
        fs::write(&tmp, b)
            .and_then(|_| fs::rename(tmp, dest))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[test]
fn recipe_digests() {
    for row in ROWS.iter().filter(|r| r["recipe"].is_string()) {
        checked(row, adapt(row)).unwrap();
    }
}

#[test]
fn unused_pixel_audio_adapter_is_removed_only_after_digest_verification() {
    let item =
        json!({"file":{"sources":{"main":"export function render(index){hsv(time(.1),1,1)}"}}});
    let mut row = json!({"repo":"Pixelblaze","audio":false,"unusedAudioHook":true});
    let data = pixel(&row, &item).unwrap();
    row["sha256"] = json!(format!("{:x}", Sha256::digest(&data)));
    let mut changed = data.clone();
    changed.push(b' ');
    assert!(checked(&row, changed).is_err());
    let visual = checked(&row, data.clone()).unwrap();
    assert!(!visual.contains(PIXEL_AUDIO_HOOK));
    assert!(native::autonomy(&visual).is_ok());
    row["audio"] = json!(true);
    assert_eq!(data, pixel(&row, &item).unwrap());
    assert_eq!(
        native::autonomy(&checked(&row, data).unwrap()),
        Err("Audio")
    );
}
