//! Offline source credits. The pack recipes were written in RGB Nexus; their
//! upstream project names identify inspirations, not the author of the port.
use serde_json::Value;
const CATALOG_REPO: &str = "https://github.com/fensoft/rgb-nexus";
// Revision that introduced the adaptation recipes and Pixelblaze source pins.
const CATALOG_COMMIT: &str = "4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e";

fn catalog(kind: &str) -> String {
    format!("// Git repository ({kind}): {CATALOG_REPO}\n// Git commit ({kind}): {CATALOG_COMMIT}")
}

pub fn pack(repo: &str) -> Result<String, String> {
    let upstream = match repo {
        "WLED" => "https://github.com/wled/WLED",
        "LedFx" => "https://github.com/LedFx/LedFx",
        "FastLED" => "https://github.com/FastLED/FastLED",
        "OpenRGB" => "https://gitlab.com/OpenRGBDevelopers/OpenRGBEffectsPlugin",
        _ => return Err("unknown pack repository".into()),
    };
    Ok(format!(
        "// Source project: {repo}\n// Upstream repository: {upstream}\n{}",
        catalog("RGB Nexus recipe")
    ))
}

pub fn folder(row: &Value) -> Result<&str, String> {
    match row["gitAuthor"].as_str() {
        // Git records both spellings for the same author. Use one spelling
        // on case-sensitive checkouts as well as macOS and Windows.
        Some("zranger1") if row["gitRepo"] == "zranger1/PixelblazePatterns" => Ok("ZRanger1"),
        Some(author) => Ok(author),
        None if row["repo"] == "Pixelblaze" => Ok("Pixelblaze"),
        None => Err("missing verified Git author".into()),
    }
}

fn github(row: &Value, repo: &str, path: &str) -> Result<String, String> {
    let author = row["gitAuthor"].as_str().ok_or("missing source author")?;
    let commit = row["gitCommit"].as_str().ok_or("missing source commit")?;
    if commit.len() != 40
        || !commit.bytes().all(|b| b.is_ascii_hexdigit())
        || [author, repo, path]
            .iter()
            .any(|s| s.is_empty() || s.chars().any(char::is_control))
    {
        return Err("invalid source attribution".into());
    }
    let base = format!("https://github.com/{repo}");
    Ok(format!("// Git author: {author}\n// Git repository: {base}\n// Git commit: {commit}\n// Source: {base}/blob/{commit}/{path}"))
}

pub fn lightscript(row: &Value) -> Result<String, String> {
    let repo = row["repo"].as_str().ok_or("missing repository")?;
    let url = row["url"].as_str().ok_or("missing URL")?;
    let (_, path) = url
        .strip_prefix(&format!("https://github.com/{repo}/blob/"))
        .and_then(|s| s.split_once('/'))
        .ok_or("inconsistent source URL")?;
    github(row, repo, path)
}

pub fn pixel(row: &Value) -> Result<String, String> {
    if let Some(repo) = row["gitRepo"].as_str() {
        return github(
            row,
            repo,
            row["gitPath"].as_str().ok_or("missing pattern path")?,
        );
    }
    let mut credit = catalog("catalog only");
    if let Some(author) = row["patternAuthor"].as_str() {
        if author.chars().any(char::is_control) {
            return Err("invalid pattern author".into());
        }
        credit += &format!("\n// Pattern author: {author}");
    }
    Ok(credit)
}

#[test]
fn separates_original_git_revisions_from_catalog_credits() {
    let mut row = serde_json::json!({"repo":"Pixelblaze","patternAuthor":"Author"});
    assert_eq!(folder(&row).unwrap(), "Pixelblaze");
    assert!(pixel(&row).unwrap().contains("catalog only"));
    row["gitRepo"] = "zranger1/PixelblazePatterns".into();
    row["gitAuthor"] = "zranger1".into();
    row["gitPath"] = "test.js".into();
    assert!(pixel(&row).is_err());
    row["gitCommit"] = "b".repeat(40).into();
    assert_eq!(folder(&row).unwrap(), "ZRanger1");
    assert!(!pixel(&row).unwrap().contains("catalog only"));
}
#[test]
fn not_a_repository_owner_or_a_branch_name() {
    let mut row = serde_json::json!({"gitAuthor":"A. Contributor","repo":"team/project","gitCommit":"a".repeat(40),"url":"https://github.com/team/project/blob/main/x.html"});
    let header = lightscript(&row).unwrap();
    assert!(header.contains("Git author: A. Contributor"));
    assert!(header.contains(&format!("/blob/{}/x.html", "a".repeat(40))));
    row["gitCommit"] = Value::from("main");
    assert!(lightscript(&row).is_err());
}

#[test]
fn catalog_maintainer_is_not_the_plugin_author() {
    for name in ["OpenRGB", "WLED", "FastLED", "LedFx"] {
        let header = pack(name).unwrap();
        assert!(header.contains(&format!("// Source project: {name}\n")));
        assert!(!header.contains("Git author"));
        assert!(header.contains("Git commit (RGB Nexus recipe)"));
    }
    assert!(!pixel(&serde_json::json!({"repo":"Pixelblaze"}))
        .unwrap()
        .contains("Git author"));
}
