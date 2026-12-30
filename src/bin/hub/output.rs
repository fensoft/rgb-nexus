//! Studio owns the output workers for the lifetime of the process.
use super::*;

pub(super) static CONFIG: LazyLock<Mutex<Value>> = LazyLock::new(|| Mutex::new(json!({})));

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
pub fn send(frame: &rgb_hub::Frame) -> bool {
    let mut s = state();
    if !s.suspended {
        s.set("desktop", Some(rgb_hub::grid(frame)));
    }
    !s.suspended
}

pub fn status() -> Value {
    state().status()
}

// Coalesce simultaneous open failures. Only Studio can check TCC on the UI thread.
#[cfg(target_os = "macos")]
pub(super) static HID_OPEN_FAILED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[cfg(target_os = "macos")]
pub fn take_hid_open_failure() -> bool {
    HID_OPEN_FAILED.swap(false, std::sync::atomic::Ordering::Relaxed)
}
pub fn send_batch(batch: Batch) -> bool {
    let mut hub = state();
    hub.submit(batch);
    !hub.suspended
}

/// Exercise the real latest-frame path without opening hardware or OS listeners.
#[cfg(feature = "simulated-output")]
pub fn simulate_device() {
    let key = ("sim", 1);
    state().diagnostics.open(key);
    thread::spawn(move || {
        let mut last = None;
        loop {
            {
                let mut hub = state();
                if hub.stopping {
                    return;
                }
                if let Some((frame, stamp)) = hub.read_frame(key) {
                    if last != Some(frame) {
                        last = Some(frame);
                        hub.written(key, stamp, Instant::now());
                    }
                }
            }
            wait(16);
        }
    });
}

pub fn stop() {
    {
        let mut s = state();
        s.stopping = true;
        s.suspended = true;
        s.set("desktop", None);
        s.set("native", None);
    }
    POWER.notify_all();
    OUTPUT_CHANGED.notify_all();
    // Include workers still opening devices, but bound the wait for stuck drivers.
    drop(
        POWER
            .wait_timeout_while(state(), Duration::from_secs(1), |s| s.usb_workers != 0)
            .unwrap(),
    );
}

pub fn start(outputs: &Value) -> Result<(), String> {
    // Reserve the legacy endpoint before touching hardware. An older Bridge
    // still running must not compete with Studio for the same HID interfaces.
    #[cfg(windows)]
    let server = tiny_http::Server::http("127.0.0.1:54235").map_err(|e| e.to_string())?;
    configure(outputs);
    let _ = rgb_hub::keyboards::create_settings();
    #[cfg(windows)]
    start_windows(server);
    thread::spawn(outputs::run);
    Ok(())
}

#[cfg(target_os = "macos")]
pub extern "C" fn suspend(on: bool) {
    let mut s = state();
    if s.stopping {
        return;
    }
    s.suspended = on;
    POWER.notify_all();
    OUTPUT_CHANGED.notify_all();
    if !on {
        s.resumes += 1
    }
}

#[cfg(target_os = "macos")]
#[test]
fn studio_output_lifecycle() {
    use super::output as mac_output;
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
    let lease = outputs::UsbLease::acquire().unwrap();
    state().outputs.insert("lamp", 1);
    let worker = thread::spawn(move || {
        wait_frame(1000, 1);
        wait(125);
        state().outputs.remove("lamp");
        drop(lease);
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
