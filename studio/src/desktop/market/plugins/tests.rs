use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

fn fixture() -> (PathBuf, Vec<u8>, String) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "nexus-plugins-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(root.join("demo")).unwrap();
    let bytes = wat::parse_str(r#"(module (func (export "pixel") (param i32 i32 i32 i32) (result i32) local.get 0 i32.const 16 i32.shl local.get 3 i32.or))"#).unwrap();
    let manifest = format!(
        "name='Test lamp'\nauthor='Local'\nversion='1'\napi=1\nsha256='{:x}'\n",
        Sha256::digest(&bytes)
    );
    fs::write(root.join("demo/plugin.toml"), &manifest).unwrap();
    fs::write(root.join("demo/effect.wasm"), &bytes).unwrap();
    (root, bytes, manifest)
}

#[test]
fn drop_in_scan_tracks_changes_and_renders_without_js() {
    let (root, _, manifest) = fixture();
    let entries = scan(&root);
    assert_eq!(entries.len(), 1);
    let p = &entries[0];
    assert!(rgb_hub::compositor::script_id(&p.id()));
    assert!(p.installed());
    let mut fx = Instance::new(p, &Value::Null).unwrap();
    assert_eq!(fx.frame(20., &[[27, 4]]).unwrap(), [[27, 0, 0]]);
    fs::write(root.join("demo/effect.wasm"), b"modified").unwrap();
    assert!(Instance::new(p, &Value::Null).is_err());
    assert!(!scan(&root)[0].installed());
    fs::write(
        root.join("demo/plugin.toml"),
        manifest.replace("api=1", "api=2"),
    )
    .unwrap();
    assert!(scan(&root)[0].unsupported().is_some());
    fs::remove_dir_all(&root).unwrap();
    assert!(scan(&root).is_empty());
}

#[test]
fn failed_or_malicious_plugins_cannot_escape_their_budget() {
    for body in ["(loop br 0) i32.const 1", "unreachable"] {
        let bytes = wat::parse_str(format!(
            r#"(module (func (export "pixel") (param i32 i32 i32 i32) (result i32) {body}))"#
        ))
        .unwrap();
        let mut fx = Instance::compile(&bytes, 0).unwrap();
        assert!(fx.frame(0., &[[0, 0]]).is_err());
    }
    for wat in [
        r#"(module (import "env" "sys" (func)))"#,
        "(module (memory 1000))",
        "(module)",
    ] {
        assert!(Instance::compile(&wat::parse_str(wat).unwrap(), 0).is_err());
    }
}

#[test]
fn live_marketplace_discovery_and_playback() {
    use crate::desktop::{inputs::Feed, market::Market};
    let Some(base) = std::env::var_os("NEXUS_TEST_DISCOVERY") else {
        let (base, _, _) = fixture();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .env("NEXUS_TEST_DISCOVERY", &base)
            .env("HOME", &base)
            .env("LOCALAPPDATA", &base)
            .arg("live_marketplace_discovery_and_playback")
            .status()
            .unwrap();
        fs::remove_dir_all(base).unwrap();
        assert!(result.success());
        return;
    };
    let base = PathBuf::from(base);
    assert!(root().starts_with(&base));
    let mut m = Market::new();
    m.source = SOURCE;
    assert!(m.matches().is_empty());
    fs::create_dir_all(root()).unwrap();
    let pkg = root().join("demo");
    fs::rename(base.join("demo"), &pkg).unwrap();
    let file = pkg.join("plugin.toml");
    let raw = fs::read_to_string(&file).unwrap();
    fs::write(
        file,
        format!("{raw}preview=[0x123456]\n[setting]\nlabel='Blue'\nmin=0\nmax=255\ndefault=10\n"),
    )
    .unwrap();
    fn wait(mut condition: impl FnMut() -> bool) {
        for _ in 0..250 {
            if condition() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("timed out waiting for discovery or rendering");
    }
    wait(|| m.poll_plugins());
    let row = m.matches()[0];
    let id = row.local.clone().unwrap();
    assert_eq!(row.preview.unwrap()[0], [0x12, 0x34, 0x56]);
    assert_eq!(row.plugin.as_ref().unwrap().fields()[0]["initial"], 10);
    let feed = Feed::configured(2, &id, json!({"value":25}), None, false).unwrap();
    wait(|| feed.read().is_some());
    assert_eq!(feed.read().unwrap()[0][2], 25);
    drop(feed);
    assert_eq!(m.uninstall(id.clone()), Some(id.clone()));
    assert!(pkg.join("effect.wasm").is_file());
    assert!(Instance::load(&id, &Value::Null).is_err());
    m.install(id.clone());
    wait(|| m.poll() == Some(id.clone()));
    assert!(Instance::load(&id, &Value::Null).is_ok());
    let bytes = fs::read(pkg.join("effect.wasm")).unwrap();
    fs::remove_dir_all(pkg).unwrap();
    wait(|| m.poll_plugins());
    assert!(m.matches().is_empty());

    // Simulate the cached GitHub response without a live network or test account.
    let config = root().join("sources.txt");
    fs::write(&config, "org/visuals\n").unwrap();
    let index = cache()
        .join("discovery")
        .join(format!("{}.json", digest(b"org/visuals")));
    fs::create_dir_all(index.parent().unwrap()).unwrap();
    fs::write(
        &index,
        json!([{"repo":"org/visuals","commit":"a".repeat(40),
        "folder":"demo/","raw":raw}])
        .to_string(),
    )
    .unwrap();
    let remote = Market::new();
    let row = remote.rows.iter().find(|r| r.plugin.is_some()).unwrap();
    assert!(row.downloadable());
    let p = row.plugin.as_ref().unwrap();
    assert!(p.install_with(|_| Ok(b"tampered".to_vec())).is_err());
    assert!(!p.dir.exists());
    p.install_with(|_| Ok(bytes)).unwrap();
    fs::remove_file(index).unwrap();
    fs::remove_file(config).unwrap();
    let mut offline = Market::new();
    offline.source = SOURCE;
    assert_eq!(offline.matches().len(), 1);
    assert!(offline.matches()[0].installed_as(&p.id()));
    assert!(Instance::load(&p.id(), &Value::Null).is_ok());
    assert_eq!(offline.uninstall(p.id()), Some(p.id()));
    assert!(discover().is_empty());
}
