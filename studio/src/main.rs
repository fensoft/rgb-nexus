#![cfg_attr(windows, windows_subsystem = "windows")]

#[path = "../../src/bin/desktop/mod.rs"]
mod desktop;

fn main() -> Result<(), slint::PlatformError> {
    desktop::run()
}

#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod platform;
#[cfg(windows)]
#[path = "windows.rs"]
mod platform;
