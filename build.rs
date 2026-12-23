include!("windows_build.rs");

fn main() {
    println!("cargo:rustc-check-cfg=cfg(nexus_slint)");
    windows_resource("assets/windows", "studio");
}
