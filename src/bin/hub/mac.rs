//! In-process macOS lighting output workers.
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
pub fn send_batch(batch: Batch) -> bool {
    let mut hub = state();
    hub.submit(batch);
    !hub.suspended
}

static POWER: std::sync::Condvar = std::sync::Condvar::new();
pub(super) fn wait_frame(ms: u64, generation: u64) {
    drop(
        POWER
            .wait_timeout_while(state(), Duration::from_millis(ms), |s| {
                !s.suspended && s.resumes == generation
            })
            .unwrap(),
    );
}

pub fn stop() {
    {
        let mut s = state();
        s.suspended = true;
        s.set("desktop", None);
        s.set("native", None);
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

pub fn start() {
    static START: std::sync::Once = std::sync::Once::new();
    START.call_once(|| {
        let _ = rgb_hub::keyboards::create_settings();
        thread::spawn(outputs::run);
    });
}

pub extern "C" fn suspend(on: bool) {
    let mut s = state();
    s.suspended = on;
    POWER.notify_all();
    if !on {
        s.resumes += 1
    }
}

#[test]
fn studio_output_lifecycle() {
    use super::mac as mac_output;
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
