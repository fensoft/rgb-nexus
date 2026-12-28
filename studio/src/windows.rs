//! Native Windows integration. Winit owns the message loop; this hidden
//! top-level window receives tray, Explorer restart, and single-instance events.
use crate::desktop::ui::lang::tr;
#[path = "windows_login.rs"]
mod login;
#[path = "platform_shortcuts.rs"]
mod shortcuts;
pub use login::{login_state, set_login};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
pub use shortcuts::set_shortcut;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ffi::OsString,
    mem::{size_of, zeroed},
    os::windows::{ffi::OsStringExt, process::CommandExt},
    path::PathBuf,
    process::{Child, Command},
    ptr::{null, null_mut},
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Dwm::DwmSetWindowAttribute,
    System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
    UI::{Controls::Dialogs::*, HiDpi::*, Shell::*, WindowsAndMessaging::*},
};

const TRAY_MESSAGE: u32 = WM_APP + 2;
const SHOW_MESSAGE: u32 = WM_APP + 3;
const CONTROL_TITLE: &str = "RGB Nexus Studio (tray)";

fn native_modifiers(modifiers: u8) -> u32 {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    [MOD_CONTROL, MOD_ALT, MOD_SHIFT, MOD_WIN]
        .into_iter()
        .enumerate()
        .fold(MOD_NOREPEAT, |flags, (bit, flag)| {
            if modifiers & (1 << bit) != 0 {
                flags | flag
            } else {
                flags
            }
        })
}

fn native_shortcut(id: i32, modifiers: u8, key: u8) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
    let hwnd = TRAY.get();
    if hwnd.is_null() {
        return false;
    }
    unsafe {
        if key == 0 {
            UnregisterHotKey(hwnd, id) != 0
        } else {
            RegisterHotKey(hwnd, id, native_modifiers(modifiers), key.into()) != 0
        }
    }
}

fn app_name(path: &str) -> Option<String> {
    std::path::Path::new(path)
        .file_name()?
        .to_str()
        .map(str::to_owned)
}

pub fn foreground_app() -> Option<String> {
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let mut pid = 0;
        if GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) == 0
            || pid == std::process::id()
        {
            return None;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut path = vec![0u16; 32768];
        let mut count = path.len() as u32;
        let ok =
            QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, path.as_mut_ptr(), &mut count);
        CloseHandle(process);
        if ok == 0 {
            return None;
        }
        app_name(&String::from_utf16_lossy(&path[..count as usize]))
    }
}

pub fn local_minute() -> u16 {
    unsafe {
        let mut clock: SYSTEMTIME = zeroed();
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut clock);
        clock.wHour * 60 + clock.wMinute
    }
}

pub fn request_keyboard_access() -> bool {
    true
}

/// Opt-in lighting only. Sample the *current* switch state, never characters,
/// a history of key events, or the unreliable "pressed since" flag. Template
/// order is the one used by models::shape, including the ISO and pad slots.
pub fn lighting_positions() -> Option<u128> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, MapVirtualKeyW, MAPVK_VSC_TO_VK_EX,
    };
    // Set 1 positions. 0x100..0x1ff represent explicit virtual switches
    // where the scan is ambiguous (Num Lock, Pause and keypad navigation).
    const SLOTS: [u32; 105] = [
        1, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 87, 88, 0x12c, 70, 0x113, 41, 2, 3, 4, 5, 6, 7,
        8, 9, 10, 11, 12, 13, 14, 0xe052, 0xe047, 0xe049, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 43, 0xe053, 0xe04f, 0xe051, 58, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 28,
        42, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 0xe048, 29, 0xe05b, 56, 57, 0xe038, 0xe05c,
        0xe05d, 0xe01d, 0xe04b, 0xe050, 0xe04d, 0x190, 0x16f, 0x16a, 0x16d, 0x167, 0x168, 0x169,
        0x16b, 0x164, 0x165, 0x166, 0x161, 0x162, 0x163, 0x100, 0x160, 0x16e, 86,
    ];
    thread_local! {
        static SWITCHES:[i32;105]=SLOTS.map(|scan| if (0x100..0x200).contains(&scan){
            (scan-0x100) as i32
        }else{unsafe {MapVirtualKeyW(scan,MAPVK_VSC_TO_VK_EX) as i32}});
    }
    Some(SWITCHES.with(|keys| {
        keys.iter().enumerate().fold(0u128, |state, (i, &vk)| {
            if vk != 0 && unsafe { GetAsyncKeyState(vk) } < 0 {
                state | (1u128 << i)
            } else {
                state
            }
        })
    }))
}
thread_local! {
    static TRAY: Cell<HWND> = const { Cell::new(null_mut()) };
    static OWNER: Cell<HWND> = const { Cell::new(null_mut()) };
    static INSTANCE: Cell<HANDLE> = const { Cell::new(null_mut()) };
    static BRIDGE: RefCell<Option<Child>> = const { RefCell::new(None) };
    static PAUSED: Cell<bool> = const { Cell::new(false) };
    static EVENTS: RefCell<VecDeque<i32>> = const { RefCell::new(VecDeque::new()) };
    static TASKBAR_CREATED: u32 = unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) };
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

unsafe fn icon() -> HICON {
    let image = LoadIconW(GetModuleHandleW(null()), 1 as *const u16);
    if image.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        image
    }
}

unsafe fn tray(hwnd: HWND, action: u32) -> bool {
    let mut data: NOTIFYICONDATAW = zeroed();
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    data.uCallbackMessage = TRAY_MESSAGE;
    data.hIcon = icon();
    let tip = wide("RGB Nexus");
    data.szTip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(action, &data) != 0
}

unsafe fn register_tray(hwnd: HWND) {
    // The login task may start before Explorer. Retry without revealing a
    // --tray window, including after a shell restart.
    if tray(hwnd, NIM_ADD) || tray(hwnd, NIM_MODIFY) {
        KillTimer(hwnd, 1);
    } else {
        SetTimer(hwnd, 1, 2000, None);
    }
}

unsafe fn menu(hwnd: HWND) -> i32 {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return 0;
    }
    for (id, label) in [
        (1, "Ouvrir RGB Nexus"),
        (2, if PAUSED.get() { "Reprendre" } else { "Pause" }),
        (3, "Effet suivant"),
        (5, "Profil suivant"),
        (6, "Retour en automatique"),
        (4, "Quitter"),
    ] {
        AppendMenuW(menu, MF_STRING, id, wide(tr(label)).as_ptr());
    }
    let mut point = zeroed();
    GetCursorPos(&mut point);
    SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        point.x,
        point.y,
        0,
        hwnd,
        null(),
    );
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);
    id
}

unsafe extern "system" fn receive(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let action = match msg {
        TRAY_MESSAGE if l as u32 == WM_LBUTTONUP => 1,
        TRAY_MESSAGE if l as u32 == WM_RBUTTONUP => menu(hwnd),
        SHOW_MESSAGE => 1,
        WM_HOTKEY if (1..=2 * crate::desktop::SHORTCUT_COUNT).contains(&w) => 100 + w as i32,
        WM_CLOSE => 4,
        m if (m == WM_TIMER && w == 1) || (m != 0 && TASKBAR_CREATED.with(|id| *id == m)) => {
            register_tray(hwnd);
            0
        }
        _ => return DefWindowProcW(hwnd, msg, w, l),
    };
    if action != 0 {
        EVENTS.with_borrow_mut(|events| events.push_back(action));
        crate::desktop::ui::wake_platform_events();
    }
    0
}

unsafe fn controller(class: &[u16]) -> HWND {
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(receive);
    wc.hInstance = GetModuleHandleW(null());
    wc.lpszClassName = class.as_ptr();
    RegisterClassW(&wc);
    CreateWindowExW(
        WS_EX_TOOLWINDOW,
        class.as_ptr(),
        wide(CONTROL_TITLE).as_ptr(),
        WS_POPUP,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        wc.hInstance,
        null(),
    )
}

#[derive(Debug, PartialEq, Eq)]
enum Launch {
    Start,
    RevealExisting,
    Exit,
}

fn launch(owns_mutex: bool, tray_exists: bool, hidden: bool) -> Launch {
    if owns_mutex && !tray_exists {
        Launch::Start
    } else if hidden {
        Launch::Exit
    } else {
        Launch::RevealExisting
    }
}

pub fn install() -> bool {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let class = wide("RgbNexusStudioTray");
        let mutex = CreateMutexW(null(), 0, wide("Local\\RgbNexusStudio").as_ptr());
        let owns_mutex = !mutex.is_null() && GetLastError() != ERROR_ALREADY_EXISTS;
        let mut existing = FindWindowW(null(), wide(CONTROL_TITLE).as_ptr());
        let action = launch(
            owns_mutex,
            !existing.is_null(),
            std::env::args_os().any(|arg| arg == "--tray"),
        );
        if action != Launch::Start {
            if action == Launch::RevealExisting {
                // A concurrent first launch may not have registered its class yet.
                for _ in 0..20 {
                    if !existing.is_null() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(25));
                    existing = FindWindowW(null(), wide(CONTROL_TITLE).as_ptr());
                }
                if !existing.is_null() {
                    let mut pid = 0;
                    GetWindowThreadProcessId(existing, &mut pid);
                    AllowSetForegroundWindow(pid);
                    PostMessageW(existing, SHOW_MESSAGE, 0, 0);
                }
            }
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
            return false;
        }
        INSTANCE.set(mutex);
        let hwnd = controller(&class);
        if hwnd.is_null() {
            cleanup();
            return false;
        }
        TRAY.set(hwnd);
        register_tray(hwnd);
    }

    if std::env::args_os().any(|arg| arg == "--smoke-window") {
        return true;
    }
    let portable = std::env::current_exe()
        .ok()
        .filter(|path| path.with_file_name("portable.flag").is_file());
    if let Some(exe) = portable {
        if crate::desktop::status().is_none() {
            let child = Command::new(exe.with_file_name("RGB Bridge.exe"))
                .spawn()
                .ok();
            BRIDGE.replace(child);
        }
    } else {
        ensure_chroma();
    }
    true
}

pub fn poll(paused: bool) -> i32 {
    PAUSED.set(paused);
    let event = EVENTS.with_borrow_mut(|events| events.pop_front().unwrap_or_default());
    if event >= 100 {
        shortcuts::action(event - 100)
    } else {
        event
    }
}

unsafe fn set_window_icons(hwnd: HWND) {
    let dpi = GetDpiForWindow(hwnd);
    // Let Windows select the matching frame from studio.ico for each surface.
    for (kind, metric) in [(ICON_BIG, SM_CXICON), (ICON_SMALL, SM_CXSMICON)] {
        let size = GetSystemMetricsForDpi(metric, dpi);
        let image = LoadImageW(
            GetModuleHandleW(null()),
            1 as *const u16,
            IMAGE_ICON,
            size,
            size,
            LR_SHARED,
        );
        let image = if image.is_null() { icon() } else { image };
        SendMessageW(hwnd, WM_SETICON, kind as usize, image as isize);
    }
}

pub fn focus(window: &slint::Window) {
    let handle = window.window_handle();
    let Ok(handle) = handle.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(raw) = handle.as_raw() else {
        return;
    };
    let hwnd = raw.hwnd.get() as HWND;
    OWNER.set(hwnd);
    unsafe {
        set_window_icons(hwnd);
        let dark = 1i32;
        DwmSetWindowAttribute(hwnd, 20, &dark as *const _ as _, size_of::<i32>() as u32);
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
    }
}

pub fn focused() -> bool {
    let owner = OWNER.get();
    !owner.is_null() && unsafe { GetForegroundWindow() == owner }
}

pub fn window_released() {
    OWNER.set(null_mut());
    // Let Windows decommit unused heap pages once after teardown. Do not
    // evict live effect data from the working set.
    use windows_sys::Win32::System::{
        Memory::{HeapOptimizeResources, HeapSetInformation},
        SystemServices::{HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, HEAP_OPTIMIZE_RESOURCES_INFORMATION},
    };
    let info = HEAP_OPTIMIZE_RESOURCES_INFORMATION {
        Version: HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION,
        Flags: 0,
    };
    unsafe {
        HeapSetInformation(
            null_mut(),
            HeapOptimizeResources,
            std::ptr::from_ref(&info).cast(),
            size_of::<HEAP_OPTIMIZE_RESOURCES_INFORMATION>(),
        );
    }
}

pub fn cleanup() {
    shortcuts::cleanup();
    unsafe {
        let hwnd = TRAY.replace(null_mut());
        if !hwnd.is_null() {
            tray(hwnd, NIM_DELETE);
            DestroyWindow(hwnd);
        }
        if let Some(mut child) = BRIDGE.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let mutex = INSTANCE.replace(null_mut());
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
    }
}

fn ensure_chroma() {
    let Some(root) = std::env::var_os("SystemRoot") else {
        return;
    };
    let system = PathBuf::from(root).join("System32");
    let sdk = system.join("RzChromaSDK64.dll");
    if sdk.is_file() {
        return;
    }
    let warning = wide(tr(
        "SDK Razer non installé. Relancez RGB Nexus pour réessayer.",
    ));
    thread::spawn(move || {
        let result = Command::new(system.join("WindowsPowerShell/v1.0/powershell.exe"))
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("../../service/chroma.ps1"),
            ])
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .output();
        if !result.is_ok_and(|o| o.status.success()) || !sdk.is_file() {
            unsafe {
                MessageBoxW(
                    null_mut(),
                    warning.as_ptr(),
                    wide("RGB Nexus · Razer Chroma").as_ptr(),
                    MB_ICONWARNING,
                );
            }
        }
    });
}

fn web_link(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://")) && !url.contains('\0')
}

pub fn open_url(url: &str) {
    if web_link(url) {
        unsafe {
            ShellExecuteW(
                OWNER.get(),
                wide("open").as_ptr(),
                wide(url).as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            );
        }
    }
}

pub fn choose_backup(save: bool) -> Result<Option<PathBuf>, String> {
    choose_file(save, "settings")
}
pub fn choose_media() -> Result<Option<PathBuf>, String> {
    choose_file(false, "media")
}
pub fn choose_image() -> Result<Option<PathBuf>, String> {
    choose_file(false, "image")
}
pub fn choose_layout(save: bool) -> Result<Option<PathBuf>, String> {
    choose_file(save, "layout")
}
pub fn choose_model(save: bool) -> Result<Option<PathBuf>, String> {
    choose_file(save, "model")
}
pub fn choose_silhouette() -> Result<Option<PathBuf>, String> {
    choose_file(false, "silhouette")
}
pub fn choose_script() -> Result<Option<PathBuf>, String> {
    choose_file(false, "script")
}
pub fn choose_firmware() -> Result<Option<PathBuf>, String> {
    choose_file(false, "firmware")
}
fn choose_file(save: bool, kind: &str) -> Result<Option<PathBuf>, String> {
    let image = matches!(kind, "image" | "silhouette" | "media");
    let layout = kind == "layout";
    let mut buf = vec![0u16; 32768];
    if save {
        let name = wide(if kind == "model" {
            "RGB Nexus device.json"
        } else if layout {
            "RGB Nexus layout.json"
        } else {
            "RGB Nexus settings.json"
        });
        buf[..name.len()].copy_from_slice(&name);
    }
    let filter = wide(if kind == "firmware" {
        "Firmware (*.bin;*.hex)\0*.bin;*.hex\0"
    } else if kind == "media" {
        "Images (*.gif;*.png;*.jpg;*.jpeg)\0*.gif;*.png;*.jpg;*.jpeg\0"
    } else if kind == "script" {
        "Lightscript HTML (*.html;*.htm)\0*.html;*.htm\0"
    } else if kind == "silhouette" {
        "PNG, SVG (*.png;*.svg)\0*.png;*.svg\0"
    } else if kind == "model" {
        "RGB Nexus device (*.json)\0*.json\0"
    } else if image {
        "PNG, JPEG (*.png;*.jpg;*.jpeg)\0*.png;*.jpg;*.jpeg\0"
    } else if layout {
        "RGB Nexus layout (*.json)\0*.json\0"
    } else {
        "RGB Nexus settings (*.json)\0*.json\0"
    });
    let ext = wide(if kind == "firmware" {
        "bin"
    } else if kind == "script" {
        "html"
    } else if image || kind == "media" {
        "png"
    } else {
        "json"
    });
    unsafe {
        let mut picker: OPENFILENAMEW = zeroed();
        picker.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        picker.hwndOwner = OWNER.get();
        picker.lpstrFile = buf.as_mut_ptr();
        picker.nMaxFile = buf.len() as u32;
        picker.lpstrFilter = filter.as_ptr();
        picker.lpstrDefExt = ext.as_ptr();
        picker.Flags = OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | OFN_DONTADDTORECENT
            | if save {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            };
        let ok = if save {
            GetSaveFileNameW(&mut picker)
        } else {
            GetOpenFileNameW(&mut picker)
        };
        if ok == 0 {
            return match CommDlgExtendedError() {
                0 => Ok(None),
                err => Err(format!("File picker error: {err}")),
            };
        }
    }
    let len = buf.iter().position(|&x| x == 0).unwrap();
    Ok(Some(OsString::from_wide(&buf[..len]).into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_logins_cannot_spawn_two_controllers_or_reveal_a_hidden_window() {
        assert_eq!(launch(true, false, true), Launch::Start);
        // The second login can race the first controller's window creation.
        assert_eq!(launch(false, false, true), Launch::Exit);
        assert_eq!(launch(false, true, true), Launch::Exit);
        assert_eq!(launch(false, true, false), Launch::RevealExisting);
        assert_eq!(launch(true, true, false), Launch::RevealExisting);
        assert_eq!(launch(true, false, false), Launch::Start);
    }

    #[test]
    fn shortcut_modifiers_translate_control_and_alt_without_repeats() {
        assert_eq!(native_modifiers(1), 0x4002);
        assert_eq!(native_modifiers(2), 0x4001);
        assert_eq!(native_modifiers(12), 0x400c);
    }

    #[test]
    fn app_identity_does_not_expose_directories() {
        assert_eq!(
            app_name(r"C:\Users\Me\Apps\Game.EXE"),
            Some("Game.EXE".into())
        );
        assert_eq!(app_name(""), None);
    }

    #[test]
    fn title_and_taskbar_icons_match_window_dpi() {
        use windows_sys::Win32::Graphics::Gdi::{DeleteObject, GetObjectW, BITMAP};
        unsafe {
            let hwnd = controller(&wide("RgbNexusIconTest"));
            assert!(!hwnd.is_null());
            set_window_icons(hwnd);
            for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
                let handle = SendMessageW(hwnd, WM_GETICON, kind as usize, 0) as HICON;
                let mut info: ICONINFO = zeroed();
                assert_ne!(GetIconInfo(handle, &mut info), 0);
                let mut bitmap: BITMAP = zeroed();
                let bytes = GetObjectW(
                    info.hbmColor,
                    size_of::<BITMAP>() as i32,
                    std::ptr::from_mut(&mut bitmap).cast(),
                );
                DeleteObject(info.hbmColor);
                DeleteObject(info.hbmMask);
                assert_ne!(bytes, 0);
                let expected = GetSystemMetricsForDpi(metric, GetDpiForWindow(hwnd));
                assert_eq!((bitmap.bmWidth, bitmap.bmHeight), (expected, expected));
            }
            DestroyWindow(hwnd);
        }
    }

    #[test]
    fn tray_and_relaunch_requests_reach_slint_in_order() {
        // Use a private, hidden window; never start the bridge or touch the real tray.
        let class = wide("RgbNexusTestWindow");
        unsafe {
            let hwnd = controller(&class);
            assert!(!hwnd.is_null());
            SendMessageW(hwnd, TRAY_MESSAGE, 1, WM_LBUTTONUP as isize);
            SendMessageW(hwnd, WM_CLOSE, 0, 0);
            SendMessageW(hwnd, SHOW_MESSAGE, 0, 0);
            assert_eq!(poll(false), 1);
            assert_eq!(poll(false), 4);
            assert_eq!(poll(false), 1);
            assert_eq!(poll(false), 0);
            DestroyWindow(hwnd);
        }
    }

    #[test]
    fn only_web_links_can_reach_the_shell() {
        assert!(web_link("https://github.com/FenSoft"));
        assert!(!web_link("file:///C:/Windows/notepad.exe"));
        assert!(!web_link("https://example.org\0other"));
        assert!(!web_link("C:\\Windows\\notepad.exe"));
    }
}
