use super::*;
use std::os::windows::ffi::OsStringExt;
use windows_sys::Win32::UI::Controls::Dialogs::*;

fn encode(p: &Profile) -> Vec<u8> {
    let profile: Value = serde_json::from_str(&p.encode()).unwrap();
    serde_json::to_vec_pretty(&json!({"format":"rgb-hub/windows","version":1,"profile":profile}))
        .unwrap()
}
fn decode(bytes: &[u8]) -> Result<Profile, &'static str> {
    let invalid = "Invalid or incompatible RGB Nexus settings.";
    let v: Value = serde_json::from_slice(bytes).map_err(|_| invalid)?;
    let p = &v["profile"];
    if v["format"] != "rgb-hub/windows"
        || v["version"] != 1
        || !EFFECTS.iter().any(|e| p["effect"] == e.id)
        || !p["level"].as_i64().is_some_and(|x| (0..=100).contains(&x))
        || !p["speed"].as_i64().is_some_and(|x| (10..=300).contains(&x))
        || !p["mode"].as_u64().is_some_and(|x| x <= 2)
        || !p["fixed"].as_u64().is_some_and(|x| x <= 0xffffff)
        || !p["outputs"]
            .as_object()
            .is_some_and(|o| o.values().all(Value::is_boolean))
        || !p["params"]
            .as_object()
            .is_some_and(|o| o.values().all(Value::is_object))
        || !p["positions"].is_object()
        || !p["keys"].as_array().is_some_and(|a| a.len() == 104)
        || !["snap", "wled"].iter().all(|k| p[*k].is_boolean())
        || !["favorites", "extra_favs"].iter().all(|k| {
            p[*k]
                .as_array()
                .is_some_and(|a| a.iter().all(Value::is_string))
        })
        || !["language", "keyboard", "model", "script"]
            .iter()
            .all(|k| p[*k].is_string())
    {
        return Err(invalid);
    }
    Ok(Profile::parse(&p.to_string()))
}
unsafe fn choose(h: HWND, save: bool) -> Result<Option<PathBuf>, String> {
    let mut buf = vec![0u16; 32768];
    if save {
        let name = wide("RGB Nexus settings.json");
        buf[..name.len()].copy_from_slice(&name);
    }
    let filter = wide("RGB Nexus settings (*.json)\0*.json\0");
    let ext = wide("json");
    let mut of: OPENFILENAMEW = zeroed();
    of.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    of.hwndOwner = h;
    of.lpstrFile = buf.as_mut_ptr();
    of.nMaxFile = buf.len() as u32;
    of.lpstrFilter = filter.as_ptr();
    of.lpstrDefExt = ext.as_ptr();
    of.Flags = OFN_EXPLORER
        | OFN_NOCHANGEDIR
        | OFN_PATHMUSTEXIST
        | OFN_DONTADDTORECENT
        | if save {
            OFN_OVERWRITEPROMPT
        } else {
            OFN_FILEMUSTEXIST
        };
    if (if save {
        GetSaveFileNameW(&mut of)
    } else {
        GetOpenFileNameW(&mut of)
    }) == 0
    {
        let err = CommDlgExtendedError();
        return if err == 0 {
            Ok(None)
        } else {
            Err(format!("File picker error: {err}"))
        };
    }
    let len = buf.iter().position(|&x| x == 0).unwrap();
    Ok(Some(std::ffi::OsString::from_wide(&buf[..len]).into()))
}
unsafe fn transfer(h: HWND, ptr: *mut App, save: bool) -> Result<(), String> {
    let Some(path) = choose(h, save)? else {
        return Ok(());
    };
    if save {
        if let Ok(target) = path.canonicalize() {
            if [Profile::path(), keyboards::settings_path()]
                .iter()
                .any(|file| file.canonicalize().is_ok_and(|f| f == target))
            {
                return Err("Choose a backup file outside the active settings files.".into());
            }
        }
        let bytes = encode(&(&(*ptr).shared).lock().unwrap().p);
        let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
        let result = file.write_all(&bytes).and_then(|_| file.sync_all());
        drop(file);
        if let Err(e) = result.and_then(|_| fs::rename(&tmp, &path)) {
            let _ = fs::remove_file(tmp);
            return Err(e.to_string());
        }
        return Ok(());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(8388609)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > 8388608 {
        return Err("Settings exceed 8 MiB.".into());
    }
    let mut p = decode(&bytes)?;
    let mut msg = String::from(
        "Replace current RGB Nexus settings? Device connection details will stay unchanged.",
    );
    if !p.script.is_empty()
        && !(&(*ptr).market.rows)
            .iter()
            .any(|r| r.local.as_deref() == Some(&p.script))
    {
        if p.mode == 2 {
            p.mode = 0;
            msg.push_str(
                "\nThe selected plugin is not installed. The native effect will be used instead.",
            );
        }
        p.script.clear();
    }
    if MessageBoxW(
        h,
        wide(&msg).as_ptr(),
        wide("Import settings").as_ptr(),
        MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
    ) != IDYES
    {
        return Ok(());
    }
    p.save().map_err(|e| e.to_string())?;
    let app = &mut *ptr;
    use_language(&p.language);
    app.language_name = language_name(&p.language);
    app.keys = models::shape(&p.model, legends(&p.keyboard));
    app.selected.clear();
    app.fields.clear();
    app.schema.clear();
    app.field_page = 0;
    app.error = false;
    app.shared.lock().unwrap().p = p;
    app.sync_page();
    InvalidateRect(h, null(), 0);
    Ok(())
}
pub(super) unsafe fn show(h: HWND, ptr: *mut App, save: bool) {
    if let Err(e) = transfer(h, ptr, save) {
        MessageBoxW(
            h,
            wide(&e).as_ptr(),
            wide("RGB Nexus").as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
#[test]
fn round_trip() {
    let mut p = Profile::default();
    p.level = 37;
    p.outputs = json!({"lamp":false});
    p.offsets[1] = (10, 2);
    p.favorites.push(3);
    let bytes = encode(&p);
    assert_eq!(decode(&bytes).unwrap().encode(), p.encode());
    assert!(decode(b"{}").is_err());
    assert!(decode(b"not JSON").is_err());
    let mut v: Value = serde_json::from_slice(&bytes).unwrap();
    v["version"] = json!(2);
    assert!(decode(&v.to_string().into_bytes()).is_err());
}
