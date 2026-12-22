use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/windows/studio.ico");
    println!("cargo:rerun-if-changed=assets/windows/studio.rc");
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
        .current_dir("assets/windows")
        .arg("studio.rc")
        .status()
        .expect("Install windres (MinGW) or rc.exe (Windows SDK)");
    assert!(status.success(), "Cannot compile studio.ico");
    println!("cargo:rustc-link-arg-bin=studio={}", file.display());
}
