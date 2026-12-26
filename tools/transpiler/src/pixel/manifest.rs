//! Shared by both build scripts and the offline generator. A manifest is a
//! consistency check against accidental edits, not a signature.
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path};

pub fn digest(code: &[u8]) -> String {
    format!("{:x}", Sha256::digest(code))
}

// Unlike the Canvas fragments this table is compiled once, in rgb-hub.
// Only the two patterns which actually share it depend on this pin.
pub fn ascii_pin(code: &str) -> String {
    if !code.contains("crate::compiled::ascii::GLYPHS") {
        return String::new();
    }
    let bytes = include_bytes!("../../../../src/effects/compiled/ascii.rs");
    format!("// ASCII SHA-256: {}\n", digest(bytes))
}

// Exactly one author folder and one portable Rust basename. Author names
// are Git display names, not Rust identifiers; retain accents and spaces.
pub fn valid_path(name: &str) -> bool {
    let Some((author, file)) = name.split_once('/') else {
        return false;
    };
    !author.is_empty()
        && author == author.trim()
        && !author.starts_with('.')
        && !author.ends_with('.')
        && author
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.'))
        && file.strip_suffix(".rs").is_some_and(|s| {
            !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        })
}

// Only plain, direct includes of reviewed files are supported. The same
// resolver is used before differential testing and by the Studio build.
pub fn kernel_sources(code: &str, kernels: &Path) -> Option<(String, String)> {
    let mut pins = String::new();
    let mut parts = String::new();
    for line in code
        .lines()
        .map(str::trim)
        .filter(|s| s.starts_with("light_kernel!"))
    {
        let name = line
            .strip_prefix("light_kernel!(\"")?
            .strip_suffix("\");")?;
        if !valid_path(name) || kernels.is_symlink() {
            return None;
        }
        let path = kernels.join(name);
        if path.is_symlink() || path.parent()?.is_symlink() {
            return None;
        }
        let source = fs::read_to_string(path).ok()?;
        if source.contains("light_kernel!") {
            return None;
        }
        pins += &format!("// Kernel SHA-256: {}  {name}\n", digest(source.as_bytes()));
        parts += &source;
        parts.push('\n');
    }
    Some((pins, parts))
}

pub fn verified(dir: &Path, family: &str) -> BTreeMap<String, String> {
    verified_with_kernels(dir, family, &dir.join("kernels"))
}
pub fn verified_with_kernels(dir: &Path, family: &str, kernels: &Path) -> BTreeMap<String, String> {
    let mut verified = BTreeMap::new();
    let index = dir.join(format!("{family}.sha256"));
    if index.is_symlink() {
        return verified;
    }
    let Ok(data) = fs::read_to_string(index) else {
        return verified;
    };
    for line in data.lines() {
        let Some((hash, name)) = line.split_once("  ") else {
            continue;
        };
        if !valid_path(name) {
            continue;
        }
        let path = dir.join(name);
        if path.parent().unwrap().is_symlink() || path.is_symlink() || !path.is_file() {
            continue;
        }
        let Ok(code) = fs::read_to_string(&path) else {
            continue;
        };
        if digest(code.as_bytes()) != hash {
            continue;
        }
        if family == "pixelblaze"
            && !ascii_pin(&code)
                .lines()
                .eq(code.lines().filter(|l| l.starts_with("// ASCII SHA-256:")))
        {
            continue;
        }
        if family == "lightscripts" {
            let Some((pins, _)) = kernel_sources(&code, kernels) else {
                continue;
            };
            if !pins
                .lines()
                .eq(code.lines().filter(|l| l.starts_with("// Kernel SHA-256:")))
            {
                continue;
            }
        }
        verified.insert(name.to_owned(), hash.to_owned());
    }
    verified
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_listed_unchanged_sources_are_registered() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::create_dir(dir.join("João Victor Alves")).unwrap();
        let name = "João Victor Alves/one.rs";
        fs::write(dir.join(name), "a").unwrap();
        fs::write(dir.join("João Victor Alves/two.rs"), "b").unwrap();
        assert!(verified(dir, "lightscripts").is_empty());
        fs::write(
            dir.join("lightscripts.sha256"),
            format!("{}  {name}\n", digest(b"a")),
        )
        .unwrap();
        assert_eq!(verified(dir, "lightscripts").len(), 1);
        assert!(verified(dir, "pixelblaze").is_empty());
        fs::write(dir.join(name), "edited").unwrap();
        assert!(verified(dir, "lightscripts").is_empty());
    }
    #[test]
    fn accepts_author_names_but_never_path_components() {
        for name in [
            "Gabriele Russo/clock.rs",
            "João Victor Alves/windows_sync.rs",
            "译呈/tide.rs",
            "W141-ID/orb.rs",
        ] {
            assert!(valid_path(name), "{name}");
        }
        for name in [
            "old.rs",
            "../clock.rs",
            "foo/../x.rs",
            "/tmp/x.rs",
            "./x.rs",
            "a\\b/x.rs",
            "C:/x.rs",
            "a/.rs",
            "author/name.txt",
        ] {
            assert!(!valid_path(name), "{name}");
        }
    }
    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_author_directories() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        fs::write(dir.join("a.rs"), "a").unwrap();
        std::os::unix::fs::symlink(dir, dir.join("Author")).unwrap();
        fs::write(
            dir.join("lightscripts.sha256"),
            format!("{}  Author/a.rs\n", digest(b"a")),
        )
        .unwrap();
        assert!(verified(dir, "lightscripts").is_empty());
    }
}

#[test]
fn kernel_edits_invalidate_only_dependent_modules() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let kernels = dir.join("kernels");
    fs::create_dir_all(kernels.join("audio")).unwrap();
    fs::create_dir(dir.join("Artist")).unwrap();
    let shared = kernels.join("audio/shared.rs");
    fs::write(&shared, "fn play() {}").unwrap();
    let mut list = String::new();
    for file in ["first", "second", "other"] {
        let body = if file == "other" {
            "fn independent() {}".to_owned()
        } else {
            format!(
                "// Kernel SHA-256: {}  audio/shared.rs\nlight_kernel!(\"audio/shared.rs\");",
                digest(b"fn play() {}")
            )
        };
        let name = format!("Artist/{file}.rs");
        fs::write(dir.join(&name), &body).unwrap();
        list += &format!("{}  {name}\n", digest(body.as_bytes()));
    }
    fs::write(dir.join("lightscripts.sha256"), list).unwrap();
    assert_eq!(verified(dir, "lightscripts").len(), 3);
    fs::write(shared, "fn edited() {}").unwrap();
    assert_eq!(
        verified(dir, "lightscripts")
            .into_keys()
            .collect::<Vec<_>>(),
        ["Artist/other.rs"]
    );
}

#[test]
fn shared_glyph_users_require_the_current_table_digest() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    fs::create_dir(dir.join("Artist")).unwrap();
    let name = "Artist/text.rs";
    let stale = "// ASCII SHA-256: stale\nuse crate::compiled::ascii::GLYPHS;";
    fs::write(dir.join(name), stale).unwrap();
    fs::write(
        dir.join("pixelblaze.sha256"),
        format!("{}  {name}\n", digest(stale.as_bytes())),
    )
    .unwrap();
    assert!(verified(dir, "pixelblaze").is_empty());
}
