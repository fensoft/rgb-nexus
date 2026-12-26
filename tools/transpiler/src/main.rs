//! Developer-only AOT generator. The ordinary build consumes checked-in Rust.
#[path = "../../../studio/src/desktop/store/adapt.rs"]
mod adapt;
#[path = "../../../studio/src/desktop/store/checked_source.rs"]
mod checked_source;
mod emit;
mod lights;
mod local;
mod lower;
mod origin;
mod pixel;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn pack_path(family: &str, name: &str) -> PathBuf {
    Path::new(family).join(format!("{name}.rs"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let action = env::args().nth(1).unwrap_or_else(|| "audit".into());
    if action == "lightscripts" {
        return lights::run(root);
    }
    if action == "pixelblaze" {
        return pixel::run(root);
    }
    if !matches!(
        action.as_str(),
        "generate" | "audit" | "validate" | "benchmark"
    ) {
        return Err("Usage: cargo run -p transpiler -- generate|audit|validate|benchmark".into());
    }
    let catalog: Vec<Value> =
        serde_json::from_slice(&fs::read(root.join("assets/catalogs/packs.json"))?)?;
    let mut files = BTreeMap::new();
    let mut formulas = HashMap::new();
    let mut digests = HashSet::new();
    let mut skipped = 0;
    for row in &catalog {
        if row["unsupported"] == true || !row["recipe"].is_string() {
            continue;
        }
        let hash = row["sha256"].as_str().ok_or("missing SHA-256")?;
        if format!("{:x}", Sha256::digest(adapt::adapt(row))) != hash {
            return Err(format!("catalog digest mismatch for {}", row["title"]).into());
        }
        if !digests.insert(hash) {
            continue;
        }
        let repo = row["repo"].as_str().ok_or("missing repo")?;
        if !matches!(repo, "WLED" | "LedFx" | "OpenRGB" | "FastLED")
            || row["license"] != "RGB Hub · adaptation"
        {
            return Err(format!("unreviewed origin for {hash}").into());
        }
        let family = repo.to_ascii_lowercase();
        let name = emit::slug(row["title"].as_str().ok_or("missing title")?);
        let path = pack_path(&family, &name);
        let key = (row["recipe"].as_str().unwrap(), row["audio"] == true);
        let primary = formulas.get(&key).map(String::as_str);
        match emit::module(row, &format!("{family}:{name}"), primary) {
            Ok(code) => {
                if files.insert(path.clone(), code).is_some() {
                    return Err(format!("filename collision: {path:?}").into());
                }
                formulas
                    .entry(key)
                    .or_insert_with(|| format!("{family}_{name}"));
            }
            Err(e) => {
                eprintln!("QuickJS fallback: {repo}/{name}: {e}");
                skipped += 1;
            }
        }
    }
    println!(
        "{} revisions, {} distinct kernels, {} aliases, {skipped} not supported",
        files.len(),
        formulas.len(),
        files.len() - formulas.len()
    );
    sync(root, &files, action == "generate")?;
    let test = match action.as_str() {
        "validate" => "validate_transpiled_packs",
        "benchmark" => "benchmark_transpiled_packs",
        _ => return Ok(()),
    };
    let status = Command::new(env!("CARGO"))
        .current_dir(root)
        .args([
            "test",
            "--locked",
            "--release",
            "-p",
            "nexus-studio",
            test,
            "--",
            "--ignored",
            "--nocapture",
        ])
        .status()?;
    if !status.success() {
        return Err(format!("{test} failed").into());
    }
    Ok(())
}

fn sync(
    root: &Path,
    files: &BTreeMap<PathBuf, String>,
    write: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let out = root.join("effects");
    let scratch = tempfile::tempdir()?;
    let temp = scratch.path();
    for (name, code) in files {
        let path = temp.join(name);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, code)?;
    }
    for paths in files.keys().collect::<Vec<_>>().chunks(48) {
        let status = Command::new("rustfmt")
            .current_dir(temp)
            .args(["--edition", "2021", "--config", "newline_style=Unix"])
            .args(paths)
            .status()?;
        if !status.success() {
            return Err("rustfmt failed".into());
        }
    }
    // Remove only modules owned by this generator, never hand-written ones.
    // Review all destinations before replacing anything.
    let mut orphans = vec![];
    for family in ["wled", "ledfx", "fastled", "openrgb"] {
        let dir = out.join(family);
        if !dir.try_exists()? {
            continue;
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let relative = Path::new(family).join(entry.file_name());
            if entry.file_type()?.is_file()
                && relative.extension().is_some_and(|x| x == "rs")
                && !files.contains_key(&relative)
                && fs::read_to_string(entry.path())?.starts_with(emit::HEADER)
            {
                orphans.push(relative);
            }
        }
    }
    let mut stale = vec![];
    for path in files.keys() {
        let dest = out.join(path);
        let new = fs::read_to_string(temp.join(path))?;
        let old = match fs::read_to_string(&dest) {
            Ok(s) => s.replace("\r\n", "\n"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        if new == old {
            continue;
        }
        if !old.is_empty() && !old.starts_with(emit::HEADER) {
            return Err(format!("not a generated file: {dest:?}").into());
        }
        stale.push(path);
    }
    if write {
        for path in &stale {
            let dest = out.join(path);
            fs::create_dir_all(dest.parent().unwrap())?;
            fs::copy(temp.join(path), dest)?;
        }
        for path in &orphans {
            fs::remove_file(out.join(path))?;
        }
    } else if !orphans.is_empty() {
        return Err(format!("orphaned modules: {orphans:?}; run generate").into());
    }
    if !write && !stale.is_empty() {
        return Err(format!(
            "{} outdated modules, first: {:?}; run generate",
            stale.len(),
            stale[0]
        )
        .into());
    }
    println!(
        "{} changed, {} obsolete modules",
        stale.len(),
        orphans.len()
    );
    Ok(())
}

#[test]
fn sync_rejects_orphaned_recipes_and_preserves_manual_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let packs = root.join("effects/wled");
    fs::create_dir_all(&packs).unwrap();
    let old = packs.join("old.rs");
    let manual = packs.join("manual.rs");
    fs::write(&old, format!("{}\n", emit::HEADER)).unwrap();
    fs::write(&manual, "// Hand-written").unwrap();
    let files = BTreeMap::new();
    let rejected = sync(root, &files, false).is_err();
    let untouched = old.exists();
    sync(root, &files, true).unwrap();
    let clean = !old.exists() && manual.exists();

    assert!(rejected && untouched && clean);
}

#[test]
fn pack_layout_uses_project_names_without_duplicate_prefixes() {
    assert_eq!(
        pack_path("openrgb", "audiobubbles"),
        Path::new("openrgb/audiobubbles.rs")
    );
    assert_eq!(pack_path("fastled", "demo"), Path::new("fastled/demo.rs"));
    assert_eq!(pack_path("ledfx", "demo"), Path::new("ledfx/demo.rs"));
    assert_eq!(
        pack_path("wled", "gravimeter"),
        Path::new("wled/gravimeter.rs")
    );
}
