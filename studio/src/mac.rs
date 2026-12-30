//! AppKit must be called on the Slint event thread. Only power changes bypass
//! the event queue so the output workers see sleep before the process freezes.
use crate::desktop::ui::lang::tr;
#[path = "platform_shortcuts.rs"]
mod shortcuts;
pub use shortcuts::set_shortcut;
use std::cell::Cell;
use std::ffi::{c_char, CStr, CString, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
    fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    fn studio_install(tray: bool, power: extern "C" fn(bool), wake: extern "C" fn()) -> bool;
    fn studio_foreground_app() -> *mut c_char;
    fn studio_local_minute() -> u16;
    fn studio_shortcut(id: i32, modifiers: u8, key: u8) -> bool;
    fn studio_login_state() -> i32;
    fn studio_set_login(enabled: bool, hidden: bool) -> bool;
    fn studio_set_title(action: i32, title: *const c_char);
    fn studio_poll() -> i32;
    fn studio_hide();
    fn studio_focus();
    fn studio_cleanup();
    fn studio_open_url(url: *const c_char);
    fn studio_input_settings() -> bool;
    fn studio_choose_backup(save: bool, kind: u8, path: *mut *mut c_char) -> i32;
    fn studio_free_path(path: *mut c_char);
}

pub fn foreground_app() -> Option<String> {
    unsafe {
        let id = studio_foreground_app();
        if id.is_null() {
            return None;
        }
        let app = CStr::from_ptr(id).to_str().ok().map(str::to_owned);
        studio_free_path(id);
        app
    }
}

pub fn local_minute() -> u16 {
    unsafe { studio_local_minute() }
}

fn native_shortcut(id: i32, modifiers: u8, key: u8) -> bool {
    unsafe { studio_shortcut(id, modifiers, key) }
}

pub fn login_state() -> Result<(bool, bool), String> {
    match unsafe { studio_login_state() } {
        0 => Ok((false, false)),
        1 => Ok((true, false)),
        2 => Ok((true, true)),
        _ => Err(tr("Impossible de lire le démarrage à la connexion").into()),
    }
}

pub fn set_login(enabled: bool, hidden: bool) -> Result<(), String> {
    if login_state()?.1 {
        return Err(tr("Démarrage géré par une autre installation").into());
    }
    if unsafe { studio_set_login(enabled, hidden) } {
        Ok(())
    } else {
        Err(tr("Impossible de modifier le démarrage à la connexion").into())
    }
}

pub fn has_keyboard_access() -> bool {
    unsafe { CGPreflightListenEventAccess() }
}

pub fn request_keyboard_access() -> bool {
    has_keyboard_access() || unsafe { CGRequestListenEventAccess() }
}

pub fn open_input_settings() -> bool {
    request_keyboard_access() || unsafe { studio_input_settings() }
}

/// Sample HID switch positions only. No global event tap, text translation,
/// or recording. Recheck access after System Settings changes.
pub fn lighting_positions() -> Option<u128> {
    if !has_keyboard_access() {
        return None;
    }
    const SLOTS: [u16; 105] = [
        53, 122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 50, 18, 19, 20,
        21, 23, 22, 26, 28, 25, 29, 27, 24, 51, 114, 115, 116, 48, 12, 13, 14, 15, 17, 16, 32, 34,
        31, 35, 33, 30, 42, 117, 119, 121, 57, 0, 1, 2, 3, 5, 4, 38, 40, 37, 41, 39, 36, 56, 6, 7,
        8, 9, 11, 45, 46, 43, 47, 44, 60, 126, 59, 58, 55, 49, 54, 61, 110, 62, 123, 125, 124, 71,
        75, 67, 78, 89, 91, 92, 69, 86, 87, 88, 83, 84, 85, 76, 82, 65, 10,
    ];
    Some(SLOTS.iter().enumerate().fold(0u128, |state, (i, &code)| {
        if unsafe { CGEventSourceKeyState(1, code) } {
            state | (1u128 << i)
        } else {
            state
        }
    }))
}

pub fn install() -> bool {
    extern "C" fn wake() {
        crate::desktop::ui::wake_platform_events();
    }
    let tray = std::env::args_os().any(|arg| arg == "--tray");
    let installed = unsafe { studio_install(tray, rgb_hub::output::suspend, wake) };
    if installed {
        update_menu(false);
    }
    installed
}

thread_local! {
    static TITLES: Cell<[&'static str; 6]> = const { Cell::new([""; 6]) };
}

fn update_menu(paused: bool) {
    let titles = [
        tr("Ouvrir RGB Nexus"),
        tr(if paused { "Reprendre" } else { "Pause" }),
        tr("Effet suivant"),
        tr("Quitter"),
        tr("Profil suivant"),
        tr("Retour en automatique"),
    ];
    let previous = TITLES.replace(titles);
    for (index, label) in titles.into_iter().enumerate() {
        if label != previous[index] {
            let title = CString::new(label).unwrap();
            unsafe { studio_set_title(index as i32 + 1, title.as_ptr()) };
        }
    }
}

pub fn poll(paused: bool) -> i32 {
    update_menu(paused);
    let event = unsafe { studio_poll() };
    if event >= 100 {
        shortcuts::action(event - 100)
    } else {
        event
    }
}

pub fn hide() {
    unsafe { studio_hide() }
}

pub fn focus() {
    unsafe { studio_focus() }
}

pub fn cleanup() {
    shortcuts::cleanup();
    TITLES.set([""; 6]);
    unsafe { studio_cleanup() }
}

pub fn open_url(url: &str) {
    if let Ok(url) = CString::new(url) {
        unsafe { studio_open_url(url.as_ptr()) }
    }
}

pub fn choose_backup(save: bool) -> Result<Option<PathBuf>, String> {
    choose_file(save, 0)
}
pub fn choose_media() -> Result<Option<PathBuf>, String> {
    choose_file(false, 6)
}
pub fn choose_image() -> Result<Option<PathBuf>, String> {
    choose_file(false, 1)
}
pub fn choose_layout(save: bool) -> Result<Option<PathBuf>, String> {
    choose_file(save, 2)
}
pub fn choose_model(save: bool) -> Result<Option<PathBuf>, String> {
    choose_file(save, 3)
}
pub fn choose_silhouette() -> Result<Option<PathBuf>, String> {
    choose_file(false, 4)
}
pub fn choose_script() -> Result<Option<PathBuf>, String> {
    choose_file(false, 5)
}
pub fn choose_firmware() -> Result<Option<PathBuf>, String> {
    choose_file(false, 7)
}
fn choose_file(save: bool, kind: u8) -> Result<Option<PathBuf>, String> {
    let mut path = std::ptr::null_mut();
    unsafe {
        match studio_choose_backup(save, kind, &mut path) {
            0 => Ok(None),
            1 => {
                let selected = PathBuf::from(OsStr::from_bytes(CStr::from_ptr(path).to_bytes()));
                studio_free_path(path);
                Ok(Some(selected))
            }
            _ => Err("Unable to read the selected file path".into()),
        }
    }
}
