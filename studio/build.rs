mod game_catalog;

fn main() {
    games();
    lights();
    println!("cargo:rustc-env=SLINT_STYLE=fluent-dark");
    windows_resource();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let mut mac = cc::Build::new();
        mac.file("mac.m")
            .file("src/desktop/audio.m")
            .file("src/desktop/capture/mac.m")
            .flag("-fblocks")
            .flag("-fobjc-arc")
            .compile("studio_mac");
        // Objective-C @available checks need compiler-rt, omitted by rustc's -nodefaultlibs.
        let runtime = mac
            .get_compiler()
            .to_command()
            .arg("--print-libgcc-file-name")
            .output()
            .expect("query Clang for the macOS runtime");
        assert!(
            runtime.status.success(),
            "cannot locate the macOS runtime: {}",
            String::from_utf8_lossy(&runtime.stderr)
        );
        let path = String::from_utf8(runtime.stdout).expect("invalid Clang runtime path");
        println!("cargo:rustc-link-arg={}", path.trim());
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=Carbon");
        for framework in ["CoreGraphics", "ColorSync", "CoreMedia", "CoreVideo"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,ScreenCaptureKit");
        println!("cargo:rerun-if-changed=src/desktop/capture/mac.m");
        println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
        println!("cargo:rerun-if-changed=src/desktop/audio.m");
        println!("cargo:rustc-link-lib=framework=CoreAudio");
        println!("cargo:rerun-if-changed=mac.m");
    }
}

fn games() {
    use std::{env, fs, path::PathBuf};
    const SOURCE: &str = "../assets/catalogs/games.csv";
    println!("cargo:rerun-if-changed={SOURCE}");
    println!("cargo:rerun-if-changed=game_catalog.rs");
    let rows = game_catalog::read(fs::File::open(SOURCE).expect(SOURCE))
        .unwrap_or_else(|e| panic!("{SOURCE}: {e}"));
    let labels = game_catalog::APIS.map(|(_, label)| label);
    // Rust's string debug formatting escapes quotes, backslashes and controls.
    let code = format!(
        "const APIS: [&str; {}] = {labels:?};\n\
         static ROWS: &[(&str, [&str; APIS.len()])] = &{rows:?};\n",
        labels.len()
    );
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("games.rs"), code).unwrap();
}

fn windows_resource() {
    let assets = "../assets/windows";
    use std::{env, path::PathBuf, process::Command};

    println!("cargo:rerun-if-changed={assets}/studio.ico");
    println!("cargo:rerun-if-changed={assets}/studio.rc");
    println!("cargo:rerun-if-env-changed=WINDRES");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let (tool, args, file) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        ("rc".into(), vec!["/fo"], out.join("studio.res"))
    } else {
        (
            env::var_os("WINDRES").unwrap_or_else(|| "windres".into()),
            vec!["-O", "coff", "-o"],
            out.join("studio.o"),
        )
    };
    let status = Command::new(tool)
        .args(args)
        .arg(&file)
        .current_dir(assets)
        .arg("studio.rc")
        .status()
        .expect("Install windres (MinGW) or rc.exe (Windows SDK)");
    assert!(status.success(), "Cannot compile studio.ico");
    println!("cargo:rustc-link-arg-bin=nexus-studio={}", file.display());
}

#[path = "../tools/transpiler/src/pixel/manifest.rs"]
mod manifest;

fn lights() {
    use std::{env, fs, path::PathBuf};
    println!("cargo:rerun-if-env-changed=RGB_LIGHT_CANDIDATES");
    println!("cargo:rerun-if-changed=../tools/transpiler/src/pixel/manifest.rs");
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");

    println!("cargo:rerun-if-changed=../effects/kernels");
    let mut code = String::new();
    let testing = env::var("RGB_LIGHT_CANDIDATES").as_deref() == Ok("1");
    let mut registry = |dir: PathBuf, prefix: &str, cfg: &str| {
        let watched = if dir.exists() {
            dir.clone()
        } else {
            base.join("effects")
        };
        println!("cargo:rerun-if-changed={}", watched.display());
        let mut entries = String::new();
        let modules = if prefix == "candidate" {
            manifest::verified_with_kernels(&dir, "lightscripts", &base.join("effects/kernels"))
        } else {
            manifest::verified(&dir, "lightscripts")
        };
        for (i, name) in modules.keys().enumerate() {
            code += &format!("{cfg} #[path={:?}] mod {prefix}_{i};\n", dir.join(name));
            entries += &format!("&{prefix}_{i}::INFO,");
        }
        code += &format!("{cfg} static REGISTRY:&[&Info]=&[{entries}];\n");
    };
    registry(
        base.join("effects"),
        "light",
        if testing { "#[cfg(not(test))]" } else { "" },
    );
    if testing {
        registry(
            base.join("target/light-candidates/lightscripts"),
            "candidate",
            "#[cfg(test)]",
        );
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("lights.rs"),
        code,
    )
    .unwrap();
}
