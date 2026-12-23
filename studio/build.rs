include!("../windows_build.rs");
fn main() {
    println!("cargo:rustc-check-cfg=cfg(nexus_slint)");
    println!("cargo:rustc-cfg=nexus_slint");
    println!("cargo:rustc-env=SLINT_STYLE=fluent-dark");
    windows_resource("../assets/windows", "nexus-studio");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new()
            .file("mac.m")
            .flag("-fobjc-arc")
            .compile("studio_mac");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
        println!("cargo:rerun-if-changed=mac.m");
    }
}
