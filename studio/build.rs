fn main() {
    println!("cargo:rustc-env=SLINT_STYLE=fluent-dark");
    windows_resource();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("mac.m")
            .file("src/desktop/audio.m")
            .file("src/desktop/capture/mac.m")
            .flag("-fblocks")
            .flag("-fobjc-arc")
            .compile("studio_mac");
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
