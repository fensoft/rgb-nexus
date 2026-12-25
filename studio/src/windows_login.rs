//! Per-user opt-in only. Never edit installer shortcuts or scheduled tasks.
use super::{tr, wide};
use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf, ptr::null_mut};
use windows::Win32::System::{
    Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    },
    TaskScheduler::{ITaskService, TaskScheduler},
    Variant::VARIANT,
};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::*,
    UI::Shell::{SHGetFolderPathW, CSIDL_COMMON_STARTUP, CSIDL_STARTUP},
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "RGB Nexus Studio";
const READ_ERROR: &str = "Impossible de lire le démarrage à la connexion";
const WRITE_ERROR: &str = "Impossible de modifier le démarrage à la connexion";

fn login_command(path: &str, hidden: bool) -> Result<String, String> {
    let args = if hidden { " --tray" } else { "" };
    let command = format!("\"{path}\"{args}");
    // Run has a 260-character command limit. Do not silently truncate paths.
    if path.is_empty() || path.contains(['"', '\0']) || command.encode_utf16().count() > 260 {
        return Err(tr(WRITE_ERROR).into());
    }
    Ok(command)
}

fn classify(task: Option<bool>, external: bool, run: Option<&str>, exe: &str) -> (bool, bool) {
    let owned = run.is_some_and(|command| {
        [false, true].into_iter().any(|hidden| {
            login_command(exe, hidden).is_ok_and(|own| command.eq_ignore_ascii_case(&own))
        })
    });
    (
        task == Some(true) || external || run.is_some(),
        task.is_some() || external || (run.is_some() && !owned),
    )
}

fn games_task() -> windows::core::Result<Option<bool>> {
    use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        // Winit may already own a COM apartment on this thread.
        if init != RPC_E_CHANGED_MODE {
            init.ok()?;
        }
        let result = (|| {
            let scheduler: ITaskService =
                CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let empty = VARIANT::default();
            scheduler.Connect(&empty, &empty, &empty, &empty)?;
            let root = scheduler.GetFolder(&r"\".into())?;
            match root.GetTask(&"RgbHubStudio".into()) {
                Ok(task) => Ok(Some(task.Enabled()?.0 != 0)),
                Err(e) if e.code() == windows::core::HRESULT::from_win32(ERROR_FILE_NOT_FOUND) => {
                    Ok(None)
                }
                Err(e) => Err(e),
            }
        })();
        if init.is_ok() {
            CoUninitialize();
        }
        result
    }
}

fn run_value(root: HKEY, name: &str) -> Result<Option<String>, String> {
    let mut buffer = vec![0u16; 32768];
    let mut bytes = (buffer.len() * 2) as u32;
    let result = unsafe {
        RegGetValueW(
            root,
            wide(RUN).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    match result {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(None),
        ERROR_SUCCESS => {
            let count = (bytes as usize / 2).saturating_sub(1);
            Ok(Some(String::from_utf16_lossy(&buffer[..count])))
        }
        _ => Err(tr(READ_ERROR).into()),
    }
}

fn externally_registered() -> Result<bool, String> {
    let names = [NAME, "RGB Nexus", "RGB Nexus Studio Games", "RgbHubStudio"];
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for name in names {
            if root == HKEY_CURRENT_USER && name == NAME {
                continue;
            }
            if run_value(root, name)?.is_some() {
                return Ok(true);
            }
        }
    }
    // These are Startup folders, not the Start Menu shortcuts in Studio.iss.
    for folder in [CSIDL_STARTUP, CSIDL_COMMON_STARTUP] {
        let mut path = [0u16; 260];
        if unsafe { SHGetFolderPathW(null_mut(), folder as i32, null_mut(), 0, path.as_mut_ptr()) }
            == 0
        {
            let len = path.iter().position(|&x| x == 0).unwrap_or(path.len());
            let startup = PathBuf::from(OsString::from_wide(&path[..len]));
            if names
                .iter()
                .any(|name| startup.join(format!("{name}.lnk")).is_file())
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn executable() -> Result<String, String> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.into_os_string().into_string().ok())
        .ok_or_else(|| tr(READ_ERROR).into())
}

pub fn login_state() -> Result<(bool, bool), String> {
    let task = games_task().map_err(|_| tr(READ_ERROR).to_owned())?;
    let run = run_value(HKEY_CURRENT_USER, NAME)?;
    Ok(classify(
        task,
        externally_registered()?,
        run.as_deref(),
        &executable()?,
    ))
}

pub fn set_login(enabled: bool, hidden: bool) -> Result<(), String> {
    // Re-check at the point of mutation, even when Settings has cached the state.
    let (active, managed) = login_state()?;
    if managed {
        return Err(tr("Démarrage géré par une autre installation").into());
    }
    if !enabled && !active {
        return Ok(());
    }
    let run = wide(RUN);
    let name = wide(NAME);
    let result = unsafe {
        if enabled {
            let value = wide(&login_command(&executable()?, hidden)?);
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                run.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, run.as_ptr(), name.as_ptr())
        }
    };
    if result == ERROR_SUCCESS || (!enabled && result == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(tr(WRITE_ERROR).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXE: &str = r"C:\RGB & Co\RGB Nexus Studio.exe";

    #[test]
    fn run_command_quotes_only_the_executable_and_respects_visibility() {
        assert_eq!(
            login_command(EXE, true).unwrap(),
            r#""C:\RGB & Co\RGB Nexus Studio.exe" --tray"#
        );
        assert_eq!(
            login_command(EXE, false).unwrap(),
            r#""C:\RGB & Co\RGB Nexus Studio.exe""#
        );
        assert!(login_command("C:\\bad\"flag.exe", false).is_err());
        assert!(login_command(&"x".repeat(261), false).is_err());
    }

    #[test]
    fn games_tasks_and_unowned_entries_are_never_overwritten() {
        assert_eq!(classify(Some(true), false, None, EXE), (true, true));
        assert_eq!(classify(Some(false), false, None, EXE), (false, true));
        assert_eq!(classify(None, true, None, EXE), (true, true));
        assert_eq!(classify(None, false, Some("other.exe"), EXE), (true, true));
        assert_eq!(classify(None, false, None, EXE), (false, false));
        let cmd = r#""C:\RGB & Co\RGB Nexus Studio.exe" --tray"#;
        assert_eq!(classify(None, false, Some(cmd), EXE), (true, false));
        assert_eq!(classify(Some(true), false, Some(cmd), EXE), (true, true));
    }
}
