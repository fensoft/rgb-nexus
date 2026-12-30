use super::*;
use std::io::Write;

const HTML: &str = r#"<title>Pixel Fill</title><canvas width="320"></canvas><script>const ctx=document.querySelector("canvas").getContext("2d");requestAnimationFrame(()=>{ctx.fillStyle="red";ctx.fillRect(0,0,320,200)});</script>"#;

fn repo() -> Repo {
    Repo {
        name: "example/effects".into(),
        branch: "main".into(),
        size: 100,
        license: "MIT".into(),
    }
}

#[test]
fn conversions_exclude_hash_path_and_mirrors_not_homonyms() {
    assert!(converted(
        "other/repo",
        "renamed.html",
        "f8d219dff60c967ddc88c3a33cbc64da0cea400a71f7fd45774bd0f294fc6efa"
    ));
    assert!(converted(
        "derek4aty1/SignalRGB-Extras",
        "Effects/Pixel Fill/PixelFill.html",
        "new"
    ));
    assert!(converted(
        "SKIZZOO/OmniSpectrum-Pro",
        "public/effects/Nature Studio.html",
        "new"
    ));
    assert!(!converted("other/repo", "Pixel Fill.html", "new"));
    assert!(candidate(&repo(), &"a".repeat(40), "Pixel Fill.html", HTML.as_bytes()).is_some());
}

#[test]
fn live_archive_only_indexes_lightscripts_and_pins_the_download() {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let commit = "b".repeat(40);
    zip.set_comment(commit.clone()).unwrap();
    for (name, data) in [
        ("My effect #1.html", HTML),
        ("index.html", HTML),
        ("node_modules/demo.html", HTML),
        ("../outside.html", HTML),
        ("other.htm", "<script>alert(1)</script>"),
        ("file.css", HTML),
    ] {
        zip.start_file(
            format!("demo-main/{name}"),
            zip::write::SimpleFileOptions::default(),
        )
        .unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let rows = archive(&repo(), bytes).unwrap();
    assert_eq!(rows.len(), 1);
    let entry = &rows[0];
    assert_eq!(
        entry.url(true),
        format!(
            "https://raw.githubusercontent.com/example/effects/{commit}/My%20effect%20%231.html"
        )
    );
    assert!(entry.install_bytes(b"changed".to_vec()).is_err());
    let mut market = Market::new();
    market.merge_live(rows.clone());
    market.merge_live(rows);
    market.query = "example/effects".into();
    market.source = 1;
    let hits = market.matches();
    assert_eq!(hits.len(), 1);
    assert!(hits[0].downloadable());
}
#[test]
fn repository_search_uses_github_queries_and_safe_repo_names() {
    let url = search_url(QUERIES[0], 1);
    assert!(url.starts_with("https://api.github.com/search/repositories?"));
    assert!(url.contains("q=signalrgb+effects"));
    assert_eq!(QUERIES.len(), 11);
    assert!(
        parse_repo(&serde_json::json!({"full_name":"a/../b","default_branch":"main"})).is_none()
    );
    assert!(
        parse_repo(&serde_json::json!({"full_name":"a/b","default_branch":"dev/main"})).is_some()
    );
}

#[test]
#[ignore = "read-only smoke test of public GitHub search and archive discovery"]
fn github_lightscript_smoke() {
    let response = get_json(&search_url(QUERIES[0], 1)).unwrap();
    let repos: Vec<_> = response["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(parse_repo)
        .collect();
    assert!(!repos.is_empty());
    let repo = repos.iter().find(|r| r.size > 0 && r.size < 3000).unwrap();
    let entries = scan(repo).unwrap();
    assert!(entries.iter().all(Entry::valid));
    println!(
        "{} repositories, {}: {} unconverted Lightscripts",
        repos.len(),
        repo.name,
        entries.len()
    );
}

#[test]
fn live_install_survives_restart_and_can_be_removed() {
    let Some(base) = std::env::var_os("NEXUS_TEST_LIVE_SEARCH") else {
        let base = std::env::temp_dir().join(format!("nexus-live-{}", std::process::id()));
        fs::create_dir(&base).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .env("NEXUS_TEST_LIVE_SEARCH", &base)
            .env("HOME", &base)
            .env("LOCALAPPDATA", &base)
            .arg("live_install_survives_restart_and_can_be_removed")
            .status()
            .unwrap();
        fs::remove_dir_all(base).unwrap();
        assert!(result.success());
        return;
    };
    assert!(cache().starts_with(base));
    let entry = candidate(&repo(), &"e".repeat(40), "live.html", HTML.as_bytes()).unwrap();
    let id = format!("user:{}", entry.hash);
    publish(&Index::from([(
        entry.repo.clone(),
        Snapshot {
            pushed: "test".into(),
            entries: vec![entry.clone()],
        },
    )]))
    .unwrap();
    assert!(Market::new()
        .matches()
        .iter()
        .any(|r| r.key == id && r.downloadable()));
    entry.install_bytes(HTML.as_bytes().to_vec()).unwrap();
    assert_eq!(store::load_installed(&id).unwrap(), HTML);
    let mut m = Market::new();
    m.query = "example/effects".into();
    assert_eq!(m.matches().len(), 1);
    assert!(m.matches()[0].installed_as(&id));
    assert_eq!(m.uninstall(id.clone()), Some(id.clone()));
    assert!(store::load_installed(&id).is_err());
    assert!(m.matches()[0].downloadable());
}
