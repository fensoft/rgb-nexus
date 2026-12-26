//! Stage and validate local modules before making them available to Studio.
use crate::{checked_source, emit::slug};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
#[path = "pixel/manifest.rs"]
pub(crate) mod manifest;
pub(super) fn kernels() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../effects/kernels"
    ))
}

fn cache() -> PathBuf {
    if let Some(dir) = env::var_os("RGB_EFFECT_FIXTURES") {
        return PathBuf::from(dir);
    }
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(env::var_os("HOME").unwrap()).join("Library/Application Support");
    #[cfg(not(target_os = "macos"))]
    let base = PathBuf::from(env::var_os("LOCALAPPDATA").unwrap());
    base.join("RgbHub/market")
}

pub(super) fn run(
    root: &Path,
    family: &str,
    env_tag: &str,
    test_suffix: &str,
    min_frames: usize,
    header: &str,
    translate: fn(&Value, Vec<u8>) -> Result<String, String>,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let action = env::args().nth(2).unwrap_or_else(|| "generate".into());
    if !matches!(
        action.as_str(),
        "audit" | "prepare" | "generate" | "validate" | "benchmark"
    ) {
        return Err("local: audit | prepare | generate | validate | benchmark".into());
    }
    let catalog: Value = serde_json::from_slice(&fs::read(
        root.join(format!("assets/catalogs/{family}.json")),
    )?)?;
    let rows = catalog
        .as_array()
        .or_else(|| catalog["effects"].as_array())
        .ok_or("invalid catalog")?;
    let staging = root.join(format!(
        "target/{}-candidates/{family}",
        env_tag.to_ascii_lowercase()
    ));
    let output = root.join("effects");
    let mut files = BTreeMap::new();
    let mut report = BTreeMap::new();
    let mut missing = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut prefixes = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for row in rows {
        let key = row["sha256"].as_str().unwrap();
        if key.len() != 64 || !key.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err("invalid catalog hash".into());
        }
        if !seen.insert(key) {
            continue;
        }
        if !prefixes.insert(&key[..8]) {
            return Err(format!("ambiguous revision prefix: {key}").into());
        }
        let title = row["title"].as_str().unwrap();
        let mut name = slug(title);
        if name.is_empty() {
            name = format!("effect_{}", &key[..8]);
        }
        if !names.insert(name.clone()) {
            name += &format!("_{}", &key[..8]);
        }
        let path = cache().join(format!("{key}.html"));
        if !path.try_exists()? {
            missing.insert(key);
            continue;
        }
        if fs::metadata(&path)?.len() > checked_source::SCRIPT_LIMIT as u64 {
            return Err("oversized source".into());
        }
        let state = match translate(row, fs::read(path)?) {
            Ok(code) => {
                let author = crate::origin::folder(row)?;
                let path = format!("{author}/{name}.rs");
                if !manifest::valid_path(&path) {
                    return Err(format!("invalid author path: {path}").into());
                }
                files.insert(key, (path, code));
                "candidate".to_owned()
            }
            Err(e) => format!("QuickJS: {e}"),
        };
        report.insert(key, (title, state));
    }
    println!(
        "{} installed, {} candidates, {} unsupported, {} not installed",
        report.len(),
        files.len(),
        report.len() - files.len(),
        missing.len()
    );
    let save = |report: &BTreeMap<&str, (&str, String)>| -> std::io::Result<()> {
        let mut text = "SHA-256\tEffect\tDecision\n".to_string();
        for (key, (title, state)) in report {
            text += &format!(
                "{key}\t{title}\t{}\n",
                state.replace(['\n', '\r', '\t'], " ")
            );
        }
        fs::create_dir_all(root.join("target"))?;
        fs::write(root.join(format!("target/{family}-audit.tsv")), text)
    };
    if action == "generate" || action == "prepare" {
        save(&report)?;
    }
    if files.is_empty() {
        return Err("no supported local sources installed".into());
    }
    format_sources(&mut files)?;
    let candidates = matches!(action.as_str(), "prepare" | "generate");
    if candidates {
        sync(header, &staging, family, files.values())?;
        if action == "prepare" {
            return Ok(());
        }
    }
    // A partial Marketplace installation must not remove other developers'
    // previously validated modules from the shared effects tree.
    let registered = manifest::verified(&output, family);
    let mut retained = Vec::new();
    if !missing.is_empty() {
        for name in registered.keys() {
            let code = fs::read_to_string(output.join(name))?;
            if code.starts_with(header)
                && code
                    .lines()
                    .take(10)
                    .filter_map(|s| s.strip_prefix("// Source SHA-256: "))
                    .any(|key| missing.contains(key))
            {
                retained.push((name.clone(), code));
            }
        }
    }
    if !candidates {
        let mut valid = 0;
        for (key, (name, code)) in &files {
            let status = &mut report.get_mut(key).unwrap().1;
            *status = match registered.get(name) {
                Some(hash) if *hash == manifest::digest(code.as_bytes()) => {
                    valid += 1;
                    "Rust".into()
                }
                Some(_) => {
                    return Err(format!(
                        "stale generated module {name}; run generate for this family"
                    )
                    .into())
                }
                None => "QuickJS: not validated".into(),
            };
        }
        let count = fs::read_to_string(output.join(format!("{family}.sha256")))
            .unwrap_or_default()
            .lines()
            .count();
        if count != valid + retained.len() {
            return Err(
                "missing, modified or obsolete modules; run generate for this family".into(),
            );
        }
        println!("{valid} verified local modules");
        if action == "audit" {
            save(&report)?;
            return Ok(());
        }
        if valid == 0 {
            return Err("no modules installed; run generate for this family".into());
        }
    }
    let mut cmd = Command::new(env!("CARGO"));
    let verb = if action == "benchmark" {
        "benchmark"
    } else {
        "validate"
    };
    let test = &format!("{verb}_transpiled_{test_suffix}");
    cmd.current_dir(root).args([
        "test",
        "--locked",
        "--release",
        "-p",
        "nexus-studio",
        test,
        "--",
        "--ignored",
        "--nocapture",
    ]);
    if !candidates {
        return if cmd.status()?.success() {
            Ok(())
        } else {
            Err("local validation failed".into())
        };
    }
    let frames = env::var(format!("RGB_{env_tag}_FRAMES"))
        .map_or(Ok(min_frames), |s| s.parse::<usize>())?
        .max(min_frames);
    let result = cmd
        .env(format!("RGB_{env_tag}_CANDIDATES"), "1")
        .env(format!("RGB_{env_tag}_FRAMES"), frames.to_string())
        .output()?;
    let stderr = String::from_utf8_lossy(&result.stderr);
    fs::write(
        root.join(format!("target/{family}-validation.log")),
        result.stderr.as_slice(),
    )?;
    let mut passed = BTreeSet::new();
    let mut checked = BTreeSet::new();
    for line in stderr.lines() {
        let mut p = line.split_whitespace();
        let kind = p.next().unwrap_or("");
        if !matches!(kind, "FAIL" | "PASS") {
            continue;
        }
        let key = p.next().unwrap_or("");
        if !files.contains_key(key) {
            continue;
        }
        if !checked.insert(key) {
            return Err("duplicate validation result".into());
        }
        report.get_mut(key).unwrap().1 = if kind == "PASS" {
            passed.insert(key);
            "Rust".into()
        } else {
            format!("QuickJS: {line}")
        };
    }
    let summary = format!(
        "{} passed, {} failed; passing revisions:",
        passed.len(),
        files.len() - passed.len()
    );
    let complete = stderr.lines().any(|line| line.starts_with(&summary));
    let normal = if files.len() == passed.len() {
        result.status.success()
    } else {
        result.status.code() == Some(101) && stderr.contains(&format!("{test_suffix} audit failed"))
    };
    if !normal || !complete || checked.len() != files.len() || passed.is_empty() {
        return Err(
            "incomplete or failed validation; see the family validation log in target/".into(),
        );
    }
    let written = manifest::verified_with_kernels(&staging, family, kernels());
    if files
        .values()
        .any(|(name, code)| written.get(name) != Some(&manifest::digest(code.as_bytes())))
    {
        return Err("candidate changed during validation".into());
    }
    sync(
        header,
        &output,
        family,
        passed.iter().map(|k| &files[k]).chain(retained.iter()),
    )?;
    save(&report)?;
    println!(
        "{} validated Rust effects, {} QuickJS fallbacks",
        passed.len(),
        report.len() - passed.len()
    );
    Ok(())
}

fn sync<'a>(
    header: &str,
    dir: &Path,
    family: &str,
    modules: impl Iterator<Item = &'a (String, String)>,
) -> std::io::Result<()> {
    use std::io::Error;
    fs::create_dir_all(dir)?;
    let index = dir.join(format!("{family}.sha256"));
    if index.is_symlink() {
        return Err(Error::other("refusing symlink manifest"));
    }
    let old = manifest::verified_with_kernels(dir, family, kernels());
    let mut next = BTreeMap::new();
    for (name, code) in modules {
        if !manifest::valid_path(name) || !code.starts_with(header) {
            return Err(Error::other("invalid generated module"));
        }
        let dest = dir.join(name);
        if dest.parent().unwrap().is_symlink() || dest.is_symlink() {
            return Err(Error::other("refusing symlink destination"));
        }
        if dest.exists() && !fs::read_to_string(&dest)?.starts_with(header) {
            return Err(Error::other(format!("not generated by {family}: {dest:?}")));
        }
        if next.insert(name.clone(), code).is_some() {
            return Err(Error::other("duplicate module name"));
        }
    }
    let mut hashes = String::new();
    for (name, code) in &next {
        let dest = dir.join(name);
        fs::create_dir_all(dest.parent().unwrap())?;
        hashes += &format!("{}  {name}\n", manifest::digest(code.as_bytes()));
        if fs::read_to_string(&dest).as_deref().ok() != Some(code.as_str()) {
            fs::write(dest, code)?;
        }
    }
    if fs::read_to_string(&index).as_deref().ok() != Some(hashes.as_str()) {
        fs::write(index, hashes)?;
    }
    // A folder may contain several families and manual code. Never clean
    // unlisted modules, edited files or another family's outputs.
    for name in old.keys().filter(|n| !next.contains_key(*n)) {
        let path = dir.join(name);
        if fs::read_to_string(&path)?.starts_with(header) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn format_sources(
    files: &mut BTreeMap<&str, (String, String)>,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path();
    for (name, code) in files.values() {
        fs::create_dir_all(dir.join(name).parent().unwrap())?;
        fs::write(dir.join(name), code)?;
    }
    for batch in files.values().collect::<Vec<_>>().chunks(40) {
        let status = Command::new("rustfmt")
            .args(["--edition", "2021", "--config", "newline_style=Unix"])
            .args(batch.iter().map(|(name, _)| name))
            .current_dir(dir)
            .status()?;
        if !status.success() {
            return Err("rustfmt failed on a local candidate".into());
        }
    }
    for (name, code) in files.values_mut() {
        *code = fs::read_to_string(dir.join(name))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn promotion_preserves_manual_files_and_excludes_failed_candidates() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let header = "// generated";
        let a = ("Ada Lovelace/a.rs".into(), format!("{header}\nstruct A;"));
        let b = ("Ada Lovelace/b.rs".into(), format!("{header}\nstruct B;"));
        fs::create_dir(dir.join("Ada Lovelace")).unwrap();
        let manual = dir.join("Ada Lovelace/manual.rs");
        fs::write(&manual, "struct Manual;").unwrap();
        sync(header, dir, "lightscripts", [&a, &b].into_iter()).unwrap();
        assert_eq!(manifest::verified(dir, "lightscripts").len(), 2);
        sync(header, dir, "lightscripts", [&b].into_iter()).unwrap();
        assert_eq!(
            manifest::verified(dir, "lightscripts")
                .into_keys()
                .collect::<Vec<_>>(),
            ["Ada Lovelace/b.rs"]
        );
        assert!(!dir.join("Ada Lovelace/a.rs").exists());
        let collision = (
            "Ada Lovelace/manual.rs".into(),
            format!("{header}\nstruct Other;"),
        );
        assert!(sync(header, dir, "lightscripts", [&collision].into_iter()).is_err());
        assert_eq!(fs::read_to_string(manual).unwrap(), "struct Manual;");
    }
}
