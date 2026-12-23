//! Studio and the AppKit C ABI share one set of in-process output workers.
use super::*;
use rgb_hub::{keyboards::FAMILIES, EFFECTS};
use std::ffi::{c_char, CString};
pub(super) static CONFIG: LazyLock<Mutex<Value>> = LazyLock::new(|| Mutex::new(json!({})));

#[cfg(target_os = "macos")]
pub fn configure(outputs: &Value) {
    let mut config = CONFIG.lock().unwrap();
    if *config != *outputs {
        *config = if outputs.is_object() {
            outputs.clone()
        } else {
            json!({})
        };
    }
}

#[cfg(target_os = "macos")]
pub fn send(frame: &rgb_hub::Frame) {
    let mut s = state();
    if !s.suspended {
        s.set("desktop", Some(rgb_hub::grid(frame)));
    }
}

#[cfg(target_os = "macos")]
pub fn status() -> Value {
    state().status()
}

#[cfg(target_os = "macos")]
static POWER: std::sync::Condvar = std::sync::Condvar::new();
#[cfg(target_os = "macos")]
pub(super) fn wait_frame(ms: u64, generation: u64) {
    drop(
        POWER
            .wait_timeout_while(state(), Duration::from_millis(ms), |s| {
                !s.suspended && s.resumes == generation
            })
            .unwrap(),
    );
}

#[cfg(target_os = "macos")]
pub fn stop() {
    {
        let mut s = state();
        s.suspended = true;
        s.set("desktop", None);
    }
    POWER.notify_all();
    // Workers remove their entry after releasing the HID handle. Never block
    // application exit indefinitely on an unresponsive driver.
    let deadline = Instant::now() + Duration::from_secs(1);
    while Instant::now() < deadline
        && state()
            .outputs
            .keys()
            .any(|id| !outputs::lighting::remote(id))
    {
        wait(10);
    }
}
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
    #[cfg(target_os = "macos")]
    POWER.notify_all();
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
#[cfg(test)]
static TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(all(test, target_os = "macos"))]
#[test]
fn studio_output_lifecycle() {
    use rgb_hub::mac_output;
    let _guard = TEST_LOCK.lock().unwrap();
    mac_output::configure(&json!({"lamp":false, "wled":true}));
    assert_eq!(CONFIG.lock().unwrap()["lamp"], false);
    let mut frame = [[0; 3]; 87];
    frame[0] = [9, 8, 7];
    mac_output::send(&frame);
    assert_eq!(state().winner().unwrap().1[1], [9, 8, 7]);
    let status = mac_output::status();
    assert_eq!(status["active"], "desktop");
    assert!(status["gameRGB"].is_null());
    assert_eq!(status["outputErrors"], json!({}));
    assert_eq!(status["outputNotes"], json!({}));
    assert_eq!(status["delivered"], 0);
    mac_output::suspend(true);
    assert!(state().suspended);
    mac_output::suspend(false);
    assert_eq!(state().resumes, 1);
    state().outputs.insert("lamp", 1);
    let worker = thread::spawn(|| {
        wait_frame(1000, 1);
        wait(125);
        state().outputs.remove("lamp");
    });
    mac_output::stop();
    let drained = state().outputs.is_empty();
    worker.join().unwrap();
    assert!(drained, "shutdown returned before device release");
    mac_output::send(&frame);
    assert!(
        state().winner().is_none(),
        "late frames must not reacquire devices"
    );
    *state() = State::default();
    mac_output::configure(&json!({}));
}

#[test]
fn appkit_contract() {
    let _guard = TEST_LOCK.lock().unwrap();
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
