//! In-process output engine shared by Studio on Windows and macOS.
use rgb_hub::scene::{Batch, DeviceFrame, Topology};
use rgb_hub::{diagnostics, CELLS};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{self, Read, Write},
    sync::{LazyLock, Mutex},
    thread,
    time::{Duration, Instant},
};
mod idle;
pub mod output;
mod outputs;
#[cfg(target_os = "macos")]
#[path = "keys.rs"]
mod pipes;
#[cfg(windows)]
mod pipes;
#[cfg(windows)]
mod rest;
type Grid = [[u8; 3]; 132];
type NativeColors = (Option<Vec<[u8; 3]>>, Option<(usize, [u8; 3])>);
const BLACK: Grid = [[0; 3]; 132];
#[derive(Default)]
struct State {
    surfaces: HashMap<diagnostics::Key, rgb_hub::scene::Surface>,
    autonomous_hid: std::collections::HashSet<String>,
    firmware_released: Option<(u16,u16)>,
    keyboards: Vec<Topology>,
    native: Vec<DeviceFrame>,
    probe: Option<(u64, usize, Instant, Instant)>,
    sources: Vec<(String, Grid)>,
    diagnostics: diagnostics::Outputs,
    revision: u64,
    // Unlike the diagnostics revision, also changes on release and remapping.
    output_epoch: u64,
    studio_frames: u64,
    received: Option<Instant>,
    cells: Vec<usize>,
    detected: std::collections::HashSet<&'static str>,
    outputs: HashMap<&'static str, usize>,
    output_notes: HashMap<&'static str, &'static str>,
    errors: HashMap<&'static str, String>,
    broker: bool,
    delivered: u64,
    failures: u64,
    names: HashMap<String, String>,
    gauges: Value,
    resumes: u64,
    suspended: bool,
    stopping: bool,
    usb_workers: usize,
    idle: idle::Idle,
}
impl State {
    fn lamp_autonomous(&self, key: diagnostics::Key) -> bool {
        key.0 == "hid" && !self.autonomous_hid.is_empty()
            && self.surfaces.get(&key).is_some_and(|s| self.autonomous_hid.contains(&s.binding))
    }

    fn configure_lamps(&mut self, config: &Value) {
        let next = serde_json::from_value(config["autonomousHid"].clone()).unwrap_or_default();
        if self.autonomous_hid != next {
            self.autonomous_hid = next;
            self.output_changed();
        }
    }
    fn output_changed(&mut self) {
        self.output_epoch = self.output_epoch.wrapping_add(1);
        OUTPUT_CHANGED.notify_all();
    }

    fn submit(&mut self, mut batch: Batch) {
        if self.suspended || !batch.valid() {
            return;
        }
        // A hotplug can race the status poll. Ignore stale devices individually;
        // never apply their data to a new device in the same slot.
        batch.devices.retain(|d| {
            self.keyboards.iter().any(|t| t.accepts(d))
                || self.surfaces.values().any(|t| t.accepts(d))
        });
        let now = Instant::now();
        self.probe = batch.devices.iter().find_map(|d| {
            d.probe.map(|i| {
                let start = self
                    .probe
                    .filter(|p| {
                        p.0 == d.device
                            && p.1 == i
                            && now.duration_since(p.3) < Duration::from_secs(1)
                    })
                    .map_or(now, |p| p.2);
                (d.device, i, start, now)
            })
        });
        let changed = self.native != batch.devices;
        self.native = batch.devices;
        let rev = self.revision;
        self.set("native", Some(rgb_hub::grid(&batch.legacy)));
        if changed && rev == self.revision && self.winner().is_some_and(|v| v.0 == "native") {
            self.received = Some(now);
            self.revision += 1;
            self.output_changed();
        }
    }

    fn canvas_colors(&self, key: diagnostics::Key) -> NativeColors {
        self.surfaces.get(&key).map_or((None, None), |t| {
            self.native_colors(t.device, Instant::now())
        })
    }
    fn native_colors(&self, device: u64, now: Instant) -> NativeColors {
        if self.suspended || !self.winner().is_some_and(|w| w.0 == "native") {
            return (None, None);
        }
        let colors = self.native.iter().find(|f| f.device == device).map(|f| {
            let mut pixels = f.colors.clone();
            self.attenuate(&mut pixels);
            pixels
        });
        let probe = self
            .probe
            .filter(|p| {
                p.0 == device
                    && now.saturating_duration_since(p.3) < Duration::from_secs(1)
                    && now.saturating_duration_since(p.2) < Duration::from_secs(6)
            })
            .map(|p| {
                let on = (now.saturating_duration_since(p.2).as_millis() / 350) % 2 == 0;
                let mut pixel = if on { [255; 3] } else { [0; 3] };
                self.attenuate(std::slice::from_mut(&mut pixel));
                (p.1, pixel)
            });
        (colors, probe)
    }
    fn set(&mut self, id: &str, g: Option<Grid>) {
        let was_active = self.winner().is_some_and(|v| v.0 == id);
        if let Some(g) = g {
            if matches!(id, "rust" | "native") || (cfg!(target_os = "macos") && id == "desktop") {
                self.studio_frames += 1;
            }
            if let Some(v) = self.sources.iter_mut().find(|x| x.0 == id) {
                if v.1 == g {
                    return;
                }
                v.1 = g
            } else {
                self.sources.push((id.into(), g))
            }
        } else {
            if id == "native" {
                self.native.clear();
                self.probe = None;
            }
            self.sources.retain(|v| v.0 != id)
        }
        if was_active || self.winner().is_some_and(|v| v.0 == id) {
            self.received = self.winner().map(|_| Instant::now());
            if self.received.is_some() {
                self.revision += 1;
            }
            self.output_changed();
        }
    }
    fn read_frame(&mut self, key: diagnostics::Key) -> Option<(Grid, Option<Instant>)> {
        if self.suspended {
            return None;
        }
        let Some(mut grid) = self.winner().map(|w| w.1) else {
            // Hold black rather than releasing to firmware if the game exits while off.
            return (self.idle_percent() == 0).then_some((BLACK, None));
        };
        self.attenuate(&mut grid);
        let stamp = self.diagnostics.observe(key, self.revision, self.received?);
        Some((grid, stamp))
    }
    fn written(&mut self, key: diagnostics::Key, stamp: Option<Instant>, now: Instant) {
        self.delivered += 1;
        self.diagnostics.written(key, stamp, now);
    }
    fn winner(&self) -> Option<&(String, Grid)> {
        self.sources.iter().min_by_key(|v| match v.0.as_str() {
            "sdk" => 0,
            "cli" => 2,
            "native" => 3,
            "rust" => 4,
            "desktop" => 5,
            _ => 1,
        })
    }
    fn status(&self) -> Value {
        let w = self.winner();
        let local = self.surfaces.keys().filter(|key| self.lamp_autonomous(**key)).count();
        let active = |id: &&str| *id != "hid" || self.outputs["hid"] > local;
        let a = w.map(|v| match v.0.as_str() {
            "native" if cfg!(target_os = "macos") => "desktop",
            "native" => "rust",
            id => id,
        });
        json!({
            "effectsVersion":2, "keyboards":self.keyboards,
            "autonomousHid": self.autonomous_hid,
            "firmwareReleased": self.firmware_released,
            "surfaces":self.surfaces.values().collect::<Vec<_>>(),
            "diagnostics": self.diagnostics.snapshot(Instant::now()),
            "studioFrames": self.studio_frames,
            "idlePercent": self.idle_percent(), "idleSeconds": self.idle.seconds,
            "active": a,
            "gameRGB": w.filter(|_| a != Some("desktop")).map(|v| v.1.as_flattened()),
            "gameName": a.and_then(|k| self.names.get(k)).map(String::as_str).unwrap_or(""),
            "gauges": if a == Some("ambient") { self.gauges.clone() } else { json!({}) },
            "sources": self.sources.iter().map(|v| &v.0).collect::<Vec<_>>(),
            "usb": self.outputs.keys().any(|id| active(id) && !outputs::lighting::remote(id)),
            "outputActive": self.outputs.keys().any(active),
            "detected": self.detected, "outputs": self.outputs,
            "outputNotes": self.output_notes, "outputErrors": self.errors, "cells": self.cells,
            "broker": self.broker, "delivered": self.delivered, "failures": self.failures,
            "suspended": self.suspended, "resumes": self.resumes
        })
    }
}
static HUB: LazyLock<Mutex<State>> = LazyLock::new(Default::default);
static POWER: std::sync::Condvar = std::sync::Condvar::new();
// Keep frame notifications separate: a new frame must not interrupt a
// device's minimum post-write delay or wake network keepalive timers.
static OUTPUT_CHANGED: std::sync::Condvar = std::sync::Condvar::new();
fn wait_frame(ms: u64, generation: u64) {
    drop(
        POWER
            .wait_timeout_while(state(), Duration::from_millis(ms), |s| {
                !s.suspended && s.resumes == generation
            })
            .unwrap(),
    );
}
fn state() -> std::sync::MutexGuard<'static, State> {
    HUB.lock().unwrap()
}
fn wait(ms: u64) {
    thread::sleep(Duration::from_millis(ms))
}
fn word(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}
#[cfg(windows)]
fn rgb(v: u32) -> [u8; 3] {
    [v as u8, (v >> 8) as u8, (v >> 16) as u8]
}
#[cfg(windows)]
unsafe extern "system" fn power(
    _: *const std::ffi::c_void,
    event: u32,
    _: *const std::ffi::c_void,
) -> u32 {
    let mut s = state();
    if s.stopping {
        return 0;
    }
    match event {
        4 => s.suspended = true,
        7 | 18 => {
            if s.suspended || event == 18 {
                s.resumes += 1;
            }
            s.suspended = false
        }
        _ => {}
    }
    POWER.notify_all();
    OUTPUT_CHANGED.notify_all();
    0
}
#[cfg(windows)]
fn start_windows(server: tiny_http::Server) {
    use win::Win32::System::Power::*;
    let mut callback = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
        Callback: Some(power),
        Context: std::ptr::null_mut(),
    };
    let mut handle = std::ptr::null_mut();
    unsafe {
        PowerRegisterSuspendResumeNotification(
            2,
            (&mut callback as *mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS).cast(),
            &mut handle,
        );
    }

    pipes::start();
    thread::spawn(rest::ambient);
    thread::spawn(move || rest::serve(server));
}
#[test]
fn x51_mode_is_per_hid_binding_and_wakes_workers() {
    let mut hub = State::default();
    for (family, id, binding) in [("hid",1,"a"),("hid",2,"b"),("lamp",3,"a")] {
        hub.surfaces.insert((family,id), rgb_hub::scene::Surface {
            device: rgb_hub::scene::CANVAS_ID + id, revision:1, keyboard: Some(id),
            family:family.into(), binding:binding.into(), count:87, columns:87,
            serpentine:false, shape:rgb_hub::scene::Shape::Keys, region: Default::default(), gain:100,
        });
    }
    hub.configure_lamps(&json!({"autonomousHid":["a"]}));
    assert!(hub.lamp_autonomous(("hid",1)));
    assert!(!hub.lamp_autonomous(("hid",2)));
    assert!(!hub.lamp_autonomous(("lamp",3)));
    hub.outputs.insert("hid", 2);
    assert_eq!(hub.status()["outputActive"], true);
    hub.configure_lamps(&json!({"autonomousHid":["a","b"]}));
    assert_eq!(hub.status()["outputActive"], false);
    assert_eq!(hub.status()["usb"], false);
    let epoch = hub.output_epoch;
    hub.configure_lamps(&json!({}));
    assert_ne!(hub.output_epoch, epoch);
    assert!(!hub.lamp_autonomous(("hid",1)));
}

#[test]
fn usb_wait_tracks_changes_not_duplicate_heartbeats() {
    let mut hub = State::default();
    hub.set("rust", Some(BLACK));
    let first = hub.output_epoch;
    hub.set("rust", Some(BLACK));
    assert_eq!(hub.output_epoch, first);
    hub.set("sdk", Some([[1; 3]; 132]));
    let game = hub.output_epoch;
    assert_ne!(game, first);
    hub.set("rust", Some([[2; 3]; 132]));
    assert_eq!(hub.output_epoch, game);
    hub.set("sdk", None);
    let resumed = hub.output_epoch;
    assert_ne!(resumed, game);
    hub.set("rust", None);
    assert_ne!(hub.output_epoch, resumed);
}

#[test]
fn idle_defaults_and_sleep_override_the_game_level() {
    let mut hub = State::default();
    hub.set("sdk", Some([[200; 3]; 132]));
    assert_eq!(hub.status()["idlePercent"], 100);
    assert_eq!(hub.status()["idleSeconds"], 0);
    hub.suspended = true;
    assert_eq!(hub.status()["idlePercent"], 0);
    assert!(hub.read_frame(("wled", 0)).is_none());
}

#[test]
fn v2_gates_each_instance_and_expires_calibration() {
    let mut hub = State::default();
    for device in [41, 42] {
        hub.keyboards.push(Topology {
            device,
            revision: 7,
            stable: None,
            name: "same".into(),
            model: None,
            leds: vec![(0, 1), (1, 3)],
            zones: 0,
        });
    }
    let a = DeviceFrame {
        device: 41,
        revision: 7,
        colors: vec![[1; 3], [2; 3]],
        probe: Some(1),
    };
    let b = DeviceFrame {
        device: 42,
        revision: 7,
        colors: vec![[3; 3], [4; 3]],
        probe: None,
    };
    let mut batch = Batch {
        legacy: [[0; 3]; 87],
        devices: vec![a, b],
    };
    hub.submit(batch.clone());
    let now = Instant::now();
    assert_eq!(hub.native_colors(41, now).1, Some((1, [255; 3])));
    assert_eq!(hub.native_colors(42, now).1, None);
    assert_eq!(hub.native_colors(41, now + Duration::from_secs(2)).1, None);
    hub.set("sdk", Some(BLACK));
    assert_eq!(hub.native_colors(41, now), (None, None));
    hub.set("sdk", None);
    let rev = hub.revision;
    batch.devices[0].colors[0] = [255; 3];
    hub.submit(batch.clone());
    assert!(hub.revision > rev);
    batch.devices[0].revision = 8;
    batch.devices[1].colors.pop();
    hub.submit(batch);
    assert!(hub.native.is_empty());
    hub.set("native", None);
    assert!(hub.winner().is_none());
}

#[test]
fn cli_can_override_studio_but_not_games() {
    let mut hub = State::default();
    hub.set("native", Some(BLACK));
    hub.set("cli", Some([[2; 3]; 132]));
    hub.set("aura", Some([[3; 3]; 132]));
    assert_eq!(hub.winner().unwrap().0, "aura");
    hub.set("aura", None);
    assert_eq!(hub.winner().unwrap().0, "cli");
    hub.set("cli", None);
    assert_eq!(hub.winner().unwrap().0, "native");
    assert_eq!(hub.studio_frames, 1);
}

#[test]
fn priority() {
    let mut s = State::default();
    for k in ["desktop", "rust", "msi", "icue", "sdk"] {
        s.set(k, Some(BLACK))
    }
    for k in ["sdk", "msi", "icue", "rust", "desktop"] {
        assert_eq!(s.winner().unwrap().0, k);
        s.set(k, None)
    }
    assert!(s.winner().is_none())
}

#[test]
fn diagnostics_follow_only_visible_changes() {
    let mut s = State::default();
    let key = ("lamp", 42);
    s.diagnostics.open(key);
    s.set("rust", Some(BLACK));
    let (_, first) = s.read_frame(key).unwrap();
    assert!(first.is_some());
    s.set("rust", Some(BLACK));
    assert!(s.read_frame(key).unwrap().1.is_none());
    s.set("sdk", Some([[1; 3]; 132]));
    s.set("rust", Some([[2; 3]; 132]));
    s.set("rust", Some([[3; 3]; 132]));
    s.set("sdk", None);
    let (frame, time) = s.read_frame(key).unwrap();
    assert_eq!(frame[0], [3; 3]);
    s.written(key, time, Instant::now());
    let status = s.status();
    assert_eq!(status["studioFrames"], 4);
    assert_eq!(status["diagnostics"][0]["writes"], 1);
    assert_eq!(status["diagnostics"][0]["replaced"], 1);
    assert_eq!(status["delivered"], 1);
    assert_eq!(status["active"], "rust");
    s.suspended = true;
    assert!(s.read_frame(key).is_none());
}
