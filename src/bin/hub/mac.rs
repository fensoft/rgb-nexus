//! Small C ABI for the AppKit front end. HID writes stay on the bridge workers.
use super::*;
use rgb_hub::{keyboards::FAMILIES, EFFECTS};
use std::ffi::{c_char, CString};
pub(super) static CONFIG: LazyLock<Mutex<Value>> = LazyLock::new(|| Mutex::new(json!({})));
fn catalogue() -> Value {
    json!({"effects":EFFECTS.iter().map(|e|e.id).collect::<Vec<_>>(),
 "families":FAMILIES.iter().filter(|f|!matches!(f.id,"acer"|"asus"|"msi")).map(|f|json!([f.id,f.title,f.models])).collect::<Vec<_>>()})
}
#[no_mangle]
pub extern "C" fn hub_start() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| {
        let _ = rgb_hub::keyboards::create_settings();
        thread::spawn(outputs::run);
    });
}
#[no_mangle]
pub extern "C" fn hub_info(list: bool) -> *mut c_char {
    let v = if list {
        catalogue()
    } else {
        let s = state();
        json!({"detected":s.detected,"outputs":s.outputs,"notes":s.output_notes,"errors":s.errors,"frames":s.delivered})
    };
    CString::new(v.to_string()).unwrap().into_raw()
}
#[no_mangle]
pub unsafe extern "C" fn hub_free(p: *mut c_char) {
    drop(CString::from_raw(p))
}
#[no_mangle]
pub extern "C" fn hub_enable(index: u32, on: bool) {
    if let Some(f) = FAMILIES
        .iter()
        .filter(|f| !matches!(f.id, "acer" | "asus" | "msi"))
        .nth(index as usize)
    {
        CONFIG.lock().unwrap()[f.id] = json!(on);
    }
}
#[no_mangle]
pub extern "C" fn hub_suspend(on: bool) {
    let mut s = state();
    s.suspended = on;
    if !on {
        s.resumes += 1
    }
}
#[no_mangle]
pub extern "C" fn hub_idle() {
    state().set("rust", None)
}
// Caller supplies 396 writable bytes (22 x 6 x RGB).
#[no_mangle]
pub unsafe extern "C" fn hub_render(index: u32, time: f32, brightness: f32, out: *mut u8) {
    let Some(e) = EFFECTS.get(index as usize) else {
        return;
    };
    let mut grid = rgb_hub::grid(&e.render(time));
    for v in grid.as_flattened_mut() {
        *v = (*v as f32 * brightness.clamp(0., 1.)) as u8;
    }
    std::ptr::copy_nonoverlapping(grid.as_flattened().as_ptr(), out, 396);
    state().set("rust", Some(grid));
}
#[test]
fn appkit_contract() {
    let mut buf = [0; 396];
    unsafe { hub_render(0, 0., 1., buf.as_mut_ptr()) };
    assert_eq!(
        buf.as_slice(),
        rgb_hub::grid(&EFFECTS[0].render(0.)).as_flattened()
    );
    unsafe { hub_render(1, 1., 0., buf.as_mut_ptr()) };
    assert_eq!(buf, [0; 396]);
    hub_idle();
    assert_eq!(catalogue()["families"].as_array().unwrap().len(), 38);
}

#[no_mangle]
pub unsafe extern "C" fn hub_settings(id: *const c_char, input: *const c_char) -> *mut c_char {
    use std::ffi::CStr;
    let id = CStr::from_ptr(id).to_string_lossy();
    let result = (|| -> Result<Value, String> {
        if !FAMILIES.iter().any(|f| f.id == id) {
            return Err("Unknown output".into());
        }
        if input.is_null() {
            let fields = rgb_hub::output_form::load(&id)?;
            Ok(
                json!({"fields":fields.iter().map(|f|json!({"key":f.key,"label":f.label,"value":f.value,"choices":f.choices})).collect::<Vec<_>>()}),
            )
        } else {
            let values: Vec<String> = serde_json::from_slice(CStr::from_ptr(input).to_bytes())
                .map_err(|e| e.to_string())?;
            rgb_hub::output_form::save(&id, &values)?;
            Ok(json!({}))
        }
    })();
    CString::new(result.unwrap_or_else(|e| json!({"error":e})).to_string())
        .unwrap()
        .into_raw()
}
