//! Module identifiers stay stable across author-folder changes: aliases use
//! the original family prefix, never the display name of the contributor.
use std::{collections::BTreeMap, env, fs, path::PathBuf};
#[path = "tools/transpiler/src/pixel/manifest.rs"]
mod manifest;

fn main() {
    println!("cargo:rerun-if-changed=tools/transpiler/src/pixel/manifest.rs");
    println!("cargo:rerun-if-changed=effects");
    println!("cargo:rerun-if-changed=src/effects/compiled/ascii.rs");
    println!("cargo:rerun-if-env-changed=RGB_PIXEL_CANDIDATES");
    let base = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = base.join("effects");
    let mut files = BTreeMap::new();
    for folder in ["native", "openrgb", "fastled", "ledfx", "wled"] {
        let dir = root.join(folder);
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let file = entry.path();
            if !entry.file_type().unwrap().is_file() || file.extension().is_none_or(|x| x != "rs") {
                continue;
            }
            let stem = file.file_stem().unwrap().to_str().unwrap();
            if stem.starts_with('.') {
                continue;
            }
            let module = format!("{folder}_{stem}");
            assert!(
                module
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_'),
                "invalid module: {module}"
            );
            assert!(files.insert(module, file).is_none());
        }
    }
    let pixels = if env::var("RGB_PIXEL_CANDIDATES").as_deref() == Ok("1") {
        let staging = base.join("target/pixel-candidates/pixelblaze");
        println!("cargo:rerun-if-changed={}", staging.display());
        staging
    } else {
        root
    };
    for name in manifest::verified(&pixels, "pixelblaze").keys() {
        let file = pixels.join(name);
        let module = format!("pixelblaze_{}", file.file_stem().unwrap().to_str().unwrap());
        assert!(
            files.insert(module, file).is_none(),
            "duplicate Pixelblaze effect"
        );
    }
    let mut output = String::new();
    for (name, file) in &files {
        output += &format!("#[path = {file:?}] pub(super) mod {name};\n");
    }
    output += "pub static REGISTRY: &[&EffectInfo] = &[\n";
    for name in files.keys() {
        output += &format!("    &{name}::INFO,\n");
    }
    output += "];\n";
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("effects.rs"),
        output,
    )
    .unwrap();
}
