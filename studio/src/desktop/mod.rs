use rgb_hub::*;
use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
const FRAME_INTERVAL: Duration = Duration::from_nanos(33_333_334);
mod audio;
mod automation;
pub(crate) use automation::{shortcut_key, SHORTCUT_COUNT};
mod bindings;
mod builtin;
mod canvas;
mod capture;
mod composition_modes;
mod inputs;
mod interaction;
#[cfg(any(windows, test))]
mod iracing;
mod lights;
mod media_effects;
mod native;
mod screen_effects;
mod store;
#[cfg(test)]
mod profile_tests {
    use super::*;
    #[test]
    fn static_output_skips_only_identical_frames_until_heartbeat() {
        let now = Instant::now();
        let mut gate = StaticOutput::default();
        let mut packet = scene::Batch {
            legacy: [[1; 3]; 87],
            devices: vec![],
        };
        assert!(gate.should_send(&packet, true, now));
        assert!(!gate.should_send(&packet, true, now + Duration::from_millis(80)));
        assert!(gate.should_send(&packet, true, now + Duration::from_secs(1)));
        packet.legacy[0] = [2; 3];
        assert!(gate.should_send(&packet, true, now + Duration::from_secs(1)));
        packet.devices.push(scene::DeviceFrame {
            device: 1,
            revision: 1,
            colors: vec![[0; 3]],
            probe: None,
        });
        assert!(gate.should_send(&packet, true, now + Duration::from_secs(1)));
        assert!(gate.should_send(&packet, false, now + Duration::from_secs(1)));
        assert!(gate.should_send(&packet, true, now + Duration::from_secs(1)));
    }

    #[test]
    fn engine_profile_snapshot_is_reused_and_tracks_edits() {
        let mut profile = Profile::default();
        profile.params = json!({"script": {"gain": 42}});
        let mut snapshot = None;
        assert!(refresh_engine_profile(&mut snapshot, &profile));
        let offsets = snapshot.as_ref().unwrap().offsets.as_ptr();
        assert!(!refresh_engine_profile(&mut snapshot, &profile));
        assert_eq!(snapshot.as_ref().unwrap().offsets.as_ptr(), offsets);
        profile.level = 73;
        profile.params["script"]["gain"] = json!(17);
        assert!(refresh_engine_profile(&mut snapshot, &profile));
        assert!(snapshot.as_ref().unwrap() == &profile);
    }
    #[test]
    fn led_test_does_not_resume_after_takeover_expiry_or_hotplug() {
        let shared = initial(Profile::default());
        let mut s = shared.lock().unwrap();
        let surface = workspace::fixture("aura", 3, 5);
        s.apply_status(json!({"active":"rust","effectsVersion":2,"surfaces":[surface]}));
        s.visible = true;
        s.preview_scene = true;
        Arc::make_mut(&mut s.p.scene).enabled = true;
        s.connected = true;
        s.native_channel = true;
        let now = Instant::now();
        assert!(!s.start_led_test(0, 3, now));
        assert!(s.start_led_test(0, 1, now));
        assert!(s.testing_led(now, true).is_none());
        assert!(s.testing_led(now, false).is_none());
        for reason in 0..6 {
            assert!(s.start_led_test(0, 1, now));
            match reason {
                0 => s.visible = false,
                1 => s.native_channel = false,
                2 => s.active = "sdk".into(),
                3 => s.suspended = true,
                4 => s.preview_scene = false,
                _ => s.rig.probe = Some((1, 0, now)),
            }
            assert!(s.testing_led(now, false).is_none());
            s.visible = true;
            s.preview_scene = true;
            s.native_channel = true;
            s.active = "rust".into();
            s.suspended = false;
            s.rig.probe = None;
            assert!(s.testing_led(now, false).is_none());
        }
        assert!(s.start_led_test(0, 1, now));
        assert!(s.testing_led(now + Duration::from_secs(5), false).is_none());
        assert!(s.start_led_test(0, 1, now));
        Arc::make_mut(&mut s.surfaces)[0].revision += 1;
        assert!(s.testing_led(now, false).is_none());
        assert!(s.start_led_test(0, 1, now));
        Arc::make_mut(&mut s.surfaces)[0].device += 1;
        assert!(s.testing_led(now, false).is_none());
    }

    #[test]
    fn identify_expires_and_cannot_resume_after_an_external_takeover() {
        let shared = initial(Profile::default());
        let mut s = shared.lock().unwrap();
        let surface = workspace::fixture("wled", 3, 5);
        s.apply_status(json!({"active":"rust","effectsVersion":2,"surfaces":[surface]}));
        s.connected = true;
        s.native_channel = true;
        let now = Instant::now();
        s.identify = Some((surface.device, now));
        assert_eq!(
            s.identifying(now, false),
            Some((surface.device, Duration::ZERO))
        );
        assert_eq!(s.identifying(now + Duration::from_secs(2), false), None);
        assert!(s.identify.is_none());
        s.identify = Some((surface.device, now));
        assert_eq!(s.identifying(now, true), None);
        assert_eq!(s.identifying(now, false), None);
        s.identify = Some((surface.device, now));
        s.active = "sdk".into();
        assert_eq!(s.identifying(now, false), None);
        s.active = "rust".into();
        assert_eq!(s.identifying(now, false), None);
        s.identify = Some((surface.device, now));
        s.visible = false;
        assert_eq!(s.identifying(now, false), None);
    }

    #[test]
    fn model_positions_round_trip() {
        let mut p = Profile::default();
        p.offsets[0] = (10, 0);
        p.switch_model("full".into());
        p.offsets[87] = (3, 1);
        let mut q = Profile::parse(&p.encode());
        assert_eq!(q.offsets[87], (3, 1));
        q.switch_model("tkl".into());
        assert_eq!(q.offsets[0], (10, 0));
        q.switch_model("full".into());
        assert_eq!(q.offsets[87], (3, 1));
    }
    #[test]
    fn wled_is_independent_of_effect_and_locale() {
        let p = Profile::parse(r#"{"mode":3,"effect":"aurora"}"#);
        assert!(p.wled);
        assert_eq!(p.mode, 0);
        assert_eq!(EFFECTS[p.effect].id, "aurora");
        let mut p = p;
        p.mode = 1;
        p.fixed = 0x70ff36;
        p.language = "en".into();
        p.keyboard = "00000409".into();
        let saved = Profile::parse(&p.encode());
        assert!(saved.wled);
        assert_eq!(
            (
                saved.mode,
                saved.fixed,
                saved.language.as_str(),
                saved.keyboard.as_str()
            ),
            (1, 0x70ff36, "en", "00000409")
        );
    }
}
mod market;
mod models;
pub(crate) mod ui;
mod workspace;
use rgb_hub::plugins;
pub use ui::run;
use workspace::composition::{brightness, Plan, Playback};
#[derive(Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Motion {
    left: bool,
    hue: u8,
    restore_level: u8,
}

impl Motion {
    fn advance(self, delta: f32) -> f32 {
        if self.left { -delta } else { delta }
    }

    // SMK advances the wheel in eighths, from red towards blue. Preserve
    // intensity and saturation instead of tinting black or white pixels.
    fn recolor(self, pixels: &mut [[u8; 3]]) {
        let shift = (self.hue % 8) as f32 * 0.75;
        if shift == 0. {
            return;
        }
        for pixel in pixels {
            let [r, g, b] = pixel.map(f32::from);
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let range = max - min;
            if range == 0. {
                continue;
            }
            let h = if max == r {
                (g - b) / range
            } else if max == g {
                2. + (b - r) / range
            } else {
                4. + (r - g) / range
            };
            *pixel = [0., 4., 2.].map(|offset| {
                let c = ((h - shift + offset).rem_euclid(6.) - 3.).abs() - 1.;
                (min + range * c.clamp(0., 1.)).round() as u8
            });
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Profile {
    composition: composition_modes::Modes,
    solo: bool,
    mix: Arc<compositor::Mix>,
    scene: Arc<scene::Scene>,
    pub effect: usize,
    pub level: i32,
    speed: i32,
    motion: Motion,
    pub offsets: Vec<(i32, i32)>,
    auto_model: bool,
    snap: bool,
    mode: usize,
    script: String,
    params: Value,
    favorites: Vec<usize>,
    fixed: u32,
    model: String,
    positions: Arc<Value>,
    keyboard: String,
    language: String,
    wled: bool,
    outputs: Value,
    extra_favs: Vec<String>,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            composition: Default::default(),
            solo: false,
            mix: Default::default(),
            scene: Default::default(),
            effect: 20,
            level: 55,
            speed: 100,
            motion: Motion::default(),
            offsets: vec![(0, 0); 104],
            auto_model: true,
            snap: true,
            mode: 0,
            script: String::new(),
            params: json!({}),
            favorites: vec![],
            fixed: 0xffffff,
            model: "tkl".into(),
            positions: Arc::new(json!({})),
            keyboard: "0000040c".into(),
            language: "fr".into(),
            wled: false,
            outputs: json!({}),
            extra_favs: vec![],
        }
    }
}
impl Profile {
    fn auto_typing_enabled(&self) -> bool {
        !self.is_manual()
            && !self.solo
            && self.scene.enabled
            && self.mix.layers.iter().any(|layer| {
                layer.visible
                    && layer.opacity > 0
                    && matches!(layer.source, compositor::Source::Reactive(_))
            })
    }

    /// The library chooses the Base source; an independent layer is not a
    /// Base. Walk top-down so an opaque global replacement cuts off lower
    /// layers, but a mask or additive overlay leaves the base available.
    fn base_visible(&self) -> bool {
        use compositor::{Blend, Source};
        for layer in self
            .mix
            .layers
            .iter()
            .rev()
            .filter(|l| l.visible && l.opacity > 0)
        {
            if matches!(layer.source, Source::Base) {
                if layer.zone.as_ref().is_none_or(|name| {
                    self.scene.zones.named.get(name).is_some_and(|members| {
                        members.iter().any(|&(i, k)| {
                            self.scene.items.get(i).is_some_and(|item| k < item.count)
                        })
                    })
                }) {
                    return true;
                }
            } else if layer.zone.is_none() && layer.opacity == 100 && layer.blend == Blend::Normal {
                return false;
            }
        }
        false
    }

    fn playback_mix(&self) -> &Arc<compositor::Mix> {
        static BASE: std::sync::OnceLock<Arc<compositor::Mix>> = std::sync::OnceLock::new();
        if self.solo {
            BASE.get_or_init(Default::default)
        } else {
            &self.mix
        }
    }

    fn play_effect(&mut self) {
        self.solo |= !self.base_visible();
    }

    pub fn encode(&self) -> String {
        json!({"version":2,"composition":self.composition,"solo":self.solo,"mix":self.mix.as_ref(),"scene":self.scene.as_ref(),"auto_model":self.auto_model,"outputs":self.outputs,"params":self.params,"fixed":self.fixed,"positions":self.positions.as_ref(),"model":self.model,"keyboard":self.keyboard,"language":self.language,"wled":self.wled,"extra_favs":self.extra_favs,"script":self.script,"effect":EFFECTS[self.effect].id,"level":self.level,"speed":self.speed,"motion":self.motion,"keys":self.offsets.as_slice(),"snap":self.snap,"mode":self.mode,"favorites":self.favorites.iter().map(|&i|EFFECTS[i].id).collect::<Vec<_>>()}).to_string()
    }
    pub fn parse(s: &str) -> Self {
        let mut p = Self::default();
        let Ok(v) = serde_json::from_str::<Value>(s) else {
            return p;
        };
        if v["version"] == 2 {
            if let Some(mix) = v
                .get("mix")
                .and_then(|v| serde_json::from_value::<compositor::Mix>(v.clone()).ok())
                .filter(|m| m.valid())
            {
                p.mix = Arc::new(mix);
                p.solo = v["solo"] == true;
            }
            if let Ok(scene) = serde_json::from_value::<scene::Scene>(v["scene"].clone()) {
                if workspace::valid_scene(&scene) {
                    p.scene = Arc::new(scene);
                }
            }
        }
        if v["outputs"].is_object() {
            p.outputs = v["outputs"].clone();
        }
        p.effect = EFFECTS
            .iter()
            .position(|e| v["effect"] == e.id)
            .unwrap_or(p.effect);
        p.level = v["level"].as_i64().unwrap_or(55).clamp(0, 100) as i32;
        p.speed = v["speed"].as_i64().unwrap_or(100).clamp(10, 300) as i32;
        p.motion = serde_json::from_value(v["motion"].clone()).unwrap_or_default();
        p.snap = v["snap"].as_bool().unwrap_or(true);
        p.mode = v["mode"].as_u64().unwrap_or(0).min(3) as usize;
        p.fixed = v["fixed"].as_u64().unwrap_or(0xffffff).min(0xffffff) as u32;
        p.wled = v["wled"] == true || p.mode == 3;
        if p.mode == 3 {
            p.mode = 0;
        }
        if let Some(id) = v["keyboard"].as_str() {
            p.keyboard = id.into();
        }
        if let Some(id) = v["language"].as_str() {
            p.language = id.into();
        }
        p.extra_favs = serde_json::from_value(v["extra_favs"].clone()).unwrap_or_default();
        if v["params"].is_object() {
            p.params = v["params"].clone();
        }
        p.script = v["script"].as_str().unwrap_or_default().to_string();
        if let Some(a) = v["favorites"].as_array() {
            p.favorites = EFFECTS
                .iter()
                .enumerate()
                .filter(|(_, e)| a.iter().any(|id| id == e.id))
                .map(|(i, _)| i)
                .collect();
        }
        p.auto_model = v["auto_model"].as_bool().unwrap_or(v["model"].is_null());
        if let Some(id) = v["model"].as_str() {
            if models::items().iter().any(|r| r.0 == id) {
                p.model = id.into();
            }
        }
        if v["positions"].is_object() {
            p.positions = Arc::new(v["positions"].clone());
        }
        p.restore_positions(&v["keys"]);
        if v["version"] == 2 {
            p.restore_composition(
                serde_json::from_value::<composition_modes::Modes>(v["composition"].clone())
                    .ok()
                    .filter(|modes| modes.valid(&p.mix)),
            );
        }
        p
    }
    fn switch_model(&mut self, id: String) {
        if self.model == id {
            return;
        }
        Arc::make_mut(&mut self.positions)[&self.model] = json!(self.offsets.as_slice());
        self.model = id;
        let positions = self.positions.clone();
        self.restore_positions(&positions[&self.model]);
    }
    fn restore_positions(&mut self, values: &Value) {
        let keys = models::shape(&self.model, layout());
        self.offsets = vec![(0, 0); keys.len().max(104)];
        for (i, k) in keys.iter().enumerate() {
            let o = &values[i];
            self.offsets[i] = (
                (o[0].as_i64().unwrap_or(0).clamp(-900, 900) as i32).clamp(-k.x, 840 - k.x - k.w),
                (o[1].as_i64().unwrap_or(0).clamp(-300, 300) as i32).clamp(-k.y, 252 - k.y - k.h),
            );
        }
    }
    fn path() -> PathBuf {
        keyboards::settings_path().with_file_name("studio.json")
    }
    fn save(&self) -> std::io::Result<()> {
        let path = Self::path();
        fs::create_dir_all(path.parent().unwrap())?;
        store::preserve_legacy(&path)?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.encode())?;
        fs::rename(tmp, path)
    }
}
pub struct Key {
    pub x: i32,
    y: i32,
    pub w: i32,
    pub h: i32,
    name: String,
}
pub fn layout() -> Vec<Key> {
    let mut keys = vec![];
    for (row, line) in [
        "Éch F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 Imp Déf Pause",
        "² & é \" ' ( - è _ ç à ) = Retour Ins Début Pg↑",
        "Tab A Z E R T Y U I O P ^ $ * Sup Fin Pg↓",
        "Verr Q S D F G H J K L M ù Entrée",
        "Maj W X C V B N , ; : ! Maj ↑",
        "Ctrl Win Alt Espace AltGr Win Menu Ctrl ← ↓ →",
    ]
    .iter()
    .enumerate()
    {
        let mut x = 0;
        for (j, name) in line.split_whitespace().enumerate() {
            if row == 0 {
                x = match j {
                    1 => 77,
                    5 => 288,
                    9 => 499,
                    _ => x,
                };
            }
            if matches!((row, j), (0, 13) | (1, 14) | (2, 14) | (5, 8)) {
                x = 700
            }
            if row == 4 && j == 12 {
                x = 747
            }
            let width = match (row, j) {
                (1, 13) => 90,
                (2, 0) => 68,
                (2, 13) => 67,
                (3, 0) => 82,
                (3, 12) => 98,
                (4, 0) => 102,
                (4, 11) => 123,
                (5, 3) => 315,
                (5, _) if j < 8 => 51,
                _ => 45,
            };
            keys.push(Key {
                x,
                y: row as i32 * 40 + if row > 0 { 12 } else { 0 },
                w: width - 4,
                h: 36,
                name: name.into(),
            });
            x += width;
        }
    }
    keys
}
#[derive(Clone, Copy)]
struct LedTest {
    item: usize,
    led: usize,
    device: u64,
    revision: u64,
    started: Instant,
}

struct State {
    access: interaction::Access,
    pulses: interaction::Pulses,
    layer_frames: inputs::LayerFrames,
    base_cache: Option<(String, inputs::loops::Status)>,
    layer_caches: Vec<(u64, String, inputs::loops::Status)>,
    library_revision: u64,
    removed_scripts: std::collections::BTreeSet<String>,
    plan: Option<Arc<Plan>>,
    fading: bool,
    surfaces: Arc<Vec<scene::Surface>>,
    tiles: Arc<Vec<workspace::Tile>>,
    preview_points: Arc<models::Points>,
    pub(super) backdrop: Vec<[u8; 3]>,
    pub(super) identify: Option<(u64, Instant)>,
    led_test: Option<LedTest>,
    preview_scene: bool,
    rig: bindings::Rig,
    p: Profile,
    frame: models::Preview,
    active: String,
    game: String,
    usb: bool,
    detected: Vec<String>,
    output_status: Value,
    autonomous_hid: Option<Vec<String>>,
    x51_inputs: usize,
    firmware_released: Option<(u16,u16)>,
    firmware_supported: bool,
    output_notes: Value,
    output_errors: Value,
    bridge_online: bool,
    suspended: bool,
    idle_percent: u8,
    devices: Value,
    render: diagnostics::Meter,
    script_render: Option<Arc<Mutex<diagnostics::Meter>>>,
    sent: diagnostics::Meter,
    connected: bool,
    native_channel: bool,
    receiving: bool,
    render_error: Option<String>,
    paused: bool,
    tap: Option<[u16; 2]>,
    visible: bool,
    game_frame: Option<Frame>,
    failures: u64,
    delivered: u64,
    wled_active: bool,
    wled_bound: bool,
    #[cfg(target_os = "macos")]
    restart_audio: bool,
}
impl State {
    // The automatic keyboard overlay follows the selected effect. Don't
    // grant unrelated manual layers (or screen capture) session access.
    fn lighting_access(&self) -> interaction::Access {
        let mut access = self.access;
        if !self.p.is_manual() {
            access.keyboard = if self.p.auto_typing_enabled() {
                interaction::Grant::Allowed
            } else {
                interaction::Grant::Off
            };
        }
        access
    }

    fn enable_typing_output(&mut self) {
        self.paused = false;
        self.p.solo = false;
        if !self.p.scene.enabled {
            Arc::make_mut(&mut self.p.scene).enabled = true;
        }
    }

    fn owns_output(&self) -> bool {
        self.visible
            && self.connected
            && self.native_channel
            && self.rig.v2
            && !self.suspended
            && self.idle_percent != 0
            && self.rig.probe.is_none()
            && (self.active == "rust" || (cfg!(target_os = "macos") && self.active == "desktop"))
    }

    fn test_surface(&self, index: usize) -> Option<&scene::Surface> {
        if !self.owns_output()
            || !self.p.scene.enabled
            || !self.preview_scene
            || self.wled_active
            || self.game_frame.is_some()
        {
            return None;
        }
        let item = self.p.scene.items.get(index)?;
        workspace::connected(item, &self.surfaces).filter(|s| {
            !item.hidden
                && item.count == s.count
                && item.brightness > 0
                && s.gain > 0
                && self.p.level > 0
        })
    }

    fn start_led_test(&mut self, item: usize, led: usize, started: Instant) -> bool {
        self.led_test = self
            .test_surface(item)
            .filter(|s| led < s.count)
            .map(|s| LedTest {
                item,
                led,
                device: s.device,
                revision: s.revision,
                started,
            });
        if self.led_test.is_some() {
            self.identify = None;
        }
        self.led_test.is_some()
    }

    fn testing_led(&mut self, now: Instant, wled: bool) -> Option<(usize, usize, Duration)> {
        let test = self.led_test?;
        let elapsed = now.saturating_duration_since(test.started);
        if wled
            || self.identify.is_some()
            || elapsed >= Duration::from_secs(3)
            || !self.test_surface(test.item).is_some_and(|s| {
                s.device == test.device && s.revision == test.revision && test.led < s.count
            })
        {
            self.led_test = None;
            return None;
        }
        Some((test.item, test.led, elapsed))
    }

    fn identifying(&mut self, now: Instant, wled: bool) -> Option<(u64, Duration)> {
        let (device, started) = self.identify?;
        let elapsed = now.saturating_duration_since(started);
        if elapsed >= Duration::from_secs(2)
            || !self.owns_output()
            || wled
            || !self.surfaces.iter().any(|s| s.device == device)
        {
            self.identify = None;
            return None;
        }
        Some((device, elapsed))
    }

    fn bridge_label(&self) -> &'static str {
        if !self.bridge_online {
            "Hors ligne"
        } else if self.suspended {
            "En veille"
        } else if !self.devices.is_array() {
            "Ancienne version"
        } else {
            "En ligne"
        }
    }

    fn apply_status(&mut self, mut v: Value) -> bool {
        let mut live: Vec<scene::Surface> = v
            .get_mut("surfaces")
            .and_then(|v| serde_json::from_value(v.take()).ok())
            .unwrap_or_default();
        live.retain(|d| d.valid() && keyboards::FAMILIES.iter().any(|f| f.id == d.family));
        live.sort_by_key(|s| (s.keyboard.is_none(), s.family.clone(), s.binding.clone()));
        live.truncate(scene::MAX_DEVICES);
        if *self.surfaces != live {
            workspace::reconcile(&mut self.p.scene, &live);
            self.surfaces = Arc::new(live);
        }
        self.rig.status(&mut v);
        self.bridge_online = v.is_object();
        self.suspended = v["suspended"] == true;
        self.idle_percent = if self.suspended {
            0
        } else {
            v["idlePercent"].as_u64().unwrap_or(100).min(100) as u8
        };
        self.devices = v
            .get_mut("diagnostics")
            .map(Value::take)
            .unwrap_or_default();
        self.usb = v["outputActive"] == true || v["usb"] == true;
        self.detected = serde_json::from_value(v["detected"].clone()).unwrap_or_default();
        self.output_status = v["outputs"].clone();
        self.autonomous_hid = serde_json::from_value(v["autonomousHid"].take()).ok();
        self.firmware_supported = v.get("firmwareReleased").is_some();
        self.firmware_released = serde_json::from_value(v["firmwareReleased"].take()).ok();
        self.output_notes = v["outputNotes"].clone();
        self.output_errors = v["outputErrors"].clone();
        self.delivered = v["delivered"].as_u64().unwrap_or(0);
        self.failures = v["failures"].as_u64().unwrap_or(0);
        self.active = v["active"].as_str().unwrap_or("").into();
        self.game = v["gameName"].as_str().unwrap_or("").into();
        let game = !matches!(self.active.as_str(), "rust" | "desktop" | "");
        self.game_frame = if game && v["gameRGB"].as_array().is_some_and(|a| a.len() == 396) {
            Some(std::array::from_fn(|i| {
                std::array::from_fn(|c| v["gameRGB"][CELLS[i] * 3 + c].as_u64().unwrap_or(0) as u8)
            }))
        } else {
            None
        };
        // A short-lived takeover between render ticks must cancel the test too.
        self.testing_led(Instant::now(), self.wled_active);
        game
    }
}
type Shared = Arc<Mutex<State>>;
#[cfg(target_os = "macos")]
fn status() -> Option<Value> {
    Some(rgb_hub::mac_output::status())
}
#[cfg(not(target_os = "macos"))]
pub(crate) fn status() -> Option<Value> {
    use std::net::TcpStream;
    let timeout = Duration::from_millis(350);
    let mut stream = TcpStream::connect_timeout(&"127.0.0.1:54235".parse().ok()?, timeout).ok()?;
    stream.set_read_timeout(Some(timeout)).ok()?;
    stream
        .write_all(b"GET /rgbhub/status HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .ok()?;
    let mut s = String::new();
    stream.take(512 * 1024).read_to_string(&mut s).ok()?;
    serde_json::from_str(s.split_once("\r\n\r\n")?.1).ok()
}
fn initial(p: Profile) -> Shared {
    Arc::new(Mutex::new(State {
        access: Default::default(),
        pulses: Default::default(),
        layer_frames: Default::default(),
        base_cache: None,
        layer_caches: vec![],
        library_revision: 0,
        removed_scripts: Default::default(),
        plan: None,
        fading: false,
        surfaces: Default::default(),
        tiles: Default::default(),
        preview_points: Default::default(),
        backdrop: Vec::new(),
        identify: None,
        led_test: None,
        preview_scene: false,
        p,
        frame: vec![[0; 3]; 87],
        rig: Default::default(),
        active: String::new(),
        game: String::new(),
        usb: false,
        detected: vec![],
        output_status: Value::Null,
        autonomous_hid: None,
        x51_inputs: 0,
        firmware_released: None,
        firmware_supported: false,
        output_notes: Value::Null,
        output_errors: Value::Null,
        bridge_online: false,
        suspended: false,
        idle_percent: 100,
        devices: Value::Null,
        render: Default::default(),
        script_render: None,
        sent: Default::default(),
        connected: false,
        native_channel: false,
        receiving: false,
        render_error: None,
        paused: false,
        tap: None,
        visible: true,
        game_frame: None,
        failures: 0,
        delivered: 0,
        wled_active: false,
        wled_bound: false,
        #[cfg(target_os = "macos")]
        restart_audio: false,
    }))
}

fn start() -> Shared {
    let mut p = Profile::parse(&fs::read_to_string(Profile::path()).unwrap_or_default());
    if std::env::args_os().any(|a| a == "--play-effect") {
        p.launch_effect();
    }
    #[cfg(target_os = "macos")]
    {
        rgb_hub::mac_output::configure(&p.outputs);
        rgb_hub::mac_output::start();
    }
    let shared = initial(p);
    shared.lock().unwrap().rig = bindings::Rig::load();
    let s = shared.clone();
    thread::spawn(move || loop {
        let wait = {
            let v = status().unwrap_or_default();
            let mut g = s.lock().unwrap();
            let game = g.apply_status(v);
            if !g.visible {
                2000
            } else if game {
                100
            } else {
                600
            }
        };
        thread::sleep(Duration::from_millis(wait));
    });
    start_engine(shared.clone(), open_output);
    shared
}

fn open_output() -> Option<(bool, plugins::SceneOutput)> {
    #[cfg(target_os = "macos")]
    {
        Some((
            true,
            Box::new(|frame| {
                if rgb_hub::mac_output::send_batch(frame) {
                    Ok(())
                } else {
                    Err(std::io::ErrorKind::Interrupted.into())
                }
            }),
        ))
    }
    #[cfg(not(target_os = "macos"))]
    plugins::scene_output().ok()
}

fn refresh_engine_profile(snapshot: &mut Option<Profile>, current: &Profile) -> bool {
    if snapshot.as_ref() == Some(current) {
        false
    } else {
        *snapshot = Some(current.clone());
        true
    }
}

// Keep the pipe live and detect a restarted bridge without retransmitting
// the same static frame on every input/automation tick.
#[derive(Default)]
struct StaticOutput(Option<(scene::Batch, Instant)>);

impl StaticOutput {
    fn should_send(&mut self, packet: &scene::Batch, stable: bool, now: Instant) -> bool {
        if !stable {
            self.0 = None;
            return true;
        }
        if let Some((previous, sent)) = &self.0 {
            if packet == previous && now.duration_since(*sent) < Duration::from_secs(1) {
                return false;
            }
        }
        self.0 = Some((packet.clone(), now));
        true
    }
}

fn start_engine(
    s: Shared,
    open: impl Fn() -> Option<(bool, plugins::SceneOutput)> + Send + 'static,
) {
    thread::spawn(move || {
        let mut out = None;
        let mut static_output = StaticOutput::default();
        let mut feed = None;
        let mut udp = None;
        let mut retry = Instant::now();
        let mut upgrade = retry;
        let mut mode = 0;
        let mut script = String::new();
        let mut frozen = None;
        let mut model = String::new();
        let mut boards = Arc::new(Vec::new());
        let mut offsets = Vec::new();
        let mut points = Arc::new(Vec::new());
        let mut script_layout: Option<Arc<inputs::ScriptLayout>> = None;
        let mut layer_feeds = inputs::LayerFeeds::default();
        let mut screen_source = screen_effects::Source::default();
        let mut interactive = interaction::Live::default();
        let mut routes = Vec::new();
        let mut surfaces = Arc::new(Vec::new());
        let mut scene = Arc::new(scene::Scene::default());
        let mut preview = false;
        let mut mix = None::<Arc<compositor::Mix>>;
        let mut plan = None::<Arc<Plan>>;
        let mut playback = Playback::default();
        let epoch = Instant::now();
        let mut tiles = Arc::new(Vec::new());
        let mut clock = 0.;
        let mut layer_clock = 0.;
        let mut last = Instant::now();
        let mut next = last;
        let mut profile = None;
        loop {
            let (
                paused,
                tap,
                next_boards,
                probe,
                v2,
                live_surfaces,
                show_scene,
                identify,
                blocked,
                revision,
                removed,
                access,
                mut pulses,
            ) = {
                let mut g = s.lock().unwrap();
                #[cfg(target_os = "macos")]
                if std::mem::take(&mut g.restart_audio) {
                    feed = None;
                    g.library_revision = g.library_revision.wrapping_add(1);
                }
                let probe = g
                    .rig
                    .probe
                    .filter(|p| g.visible && p.2.elapsed() < Duration::from_secs(5))
                    .map(|p| (p.0, p.1));
                refresh_engine_profile(&mut profile, &g.p);
                (
                    g.paused,
                    g.tap.take(),
                    g.rig.boards.clone(),
                    probe,
                    g.rig.v2,
                    g.surfaces.clone(),
                    g.preview_scene && g.visible,
                    g.identify.is_some() || g.led_test.is_some(),
                    g.suspended
                        || g.idle_percent == 0
                        || g.game_frame.is_some()
                        || !matches!(g.active.as_str(), "rust" | "desktop" | ""),
                    g.library_revision,
                    std::mem::take(&mut g.removed_scripts),
                    g.lighting_access(),
                    std::mem::take(&mut g.pulses),
                )
            };
            let p = profile.as_ref().expect("profile snapshot initialized");
            let now = Instant::now();
            if !paused {
                let delta = (now - last).as_secs_f32() * p.speed as f32 / 100.;
                clock += p.motion.advance(delta);
                layer_clock += (now - last).as_secs_f32();
            }
            last = now;
            if p.mode != mode || p.script != script {
                script.clone_from(&p.script);
                feed = None;
                frozen = None;
                mode = p.mode;
            }
            if out.is_none() {
                out = open();
                static_output = StaticOutput::default();
            } else if v2 && matches!(out, Some((false, _))) && now >= upgrade {
                upgrade = now + Duration::from_secs(1);
                if let Some(new @ (true, _)) = open() {
                    out = Some(new);
                    static_output = StaticOutput::default();
                }
            }
            if !p.wled {
                udp = None;
            } else if udp.is_none() && now >= retry {
                udp = inputs::Feed::open(3, "").ok();
                retry = now + Duration::from_secs(1);
            }
            let live = udp.as_ref().and_then(|u| u.read());
            let render_started = Instant::now();
            if model != p.model
                || offsets != p.offsets
                || !Arc::ptr_eq(&boards, &next_boards)
                || !Arc::ptr_eq(&surfaces, &live_surfaces)
                || !Arc::ptr_eq(&scene, &p.scene)
                || preview != show_scene
                || mix
                    .as_ref()
                    .is_none_or(|m| !Arc::ptr_eq(m, p.playback_mix()))
                || (mode == 2 && script_layout.is_none())
            {
                model.clone_from(&p.model);
                scene = p.scene.clone();
                surfaces = live_surfaces;
                preview = show_scene;
                mix = Some(p.playback_mix().clone());
                offsets.clone_from(&p.offsets);
                boards = next_boards;
                let keys = models::shape(&model, layout());
                let mut next_points = models::centers(&keys, &p);
                let origins = if p
                    .playback_mix()
                    .layers
                    .iter()
                    .any(|l| matches!(l.source, compositor::Source::Reactive(_)))
                {
                    interaction::Origins::new(&scene, &keys, &next_points)
                } else {
                    Default::default()
                };
                interactive.set_origins(origins);
                routes = bindings::routes(&boards, &mut next_points);
                let legacy = next_points.len();
                let mut next_tiles = if scene.enabled || preview {
                    workspace::compile(&scene, &surfaces, &boards, &mut next_points)
                } else {
                    Default::default()
                };
                if preview && scene.background {
                    workspace::append_backdrop(&mut next_points);
                }
                if mode == 2
                    || p.playback_mix()
                        .layers
                        .iter()
                        .any(|l| matches!(l.source, compositor::Source::Script { .. }))
                {
                    let output =
                        workspace::output_sites(&next_points, legacy, &next_tiles, scene.enabled);
                    if *points != next_points
                        || script_layout.as_ref().is_none_or(|l| l.output != output)
                    {
                        points = Arc::new(next_points);
                        script_layout =
                            Some(Arc::new(inputs::ScriptLayout::new(points.clone(), output)));
                    }
                } else {
                    script_layout = None;
                    if *points != next_points {
                        points = Arc::new(next_points);
                    }
                }
                let mut compiled = Plan::new(
                    p.playback_mix(),
                    &scene,
                    &mut next_tiles,
                    legacy,
                    points.len(),
                );
                compiled.retain_active(p.playback_mix(), &scene, &next_tiles, preview);
                plan = Some(Arc::new(compiled));
                tiles = Arc::new(next_tiles);
            }
            let program = plan.as_ref().expect("first render compiles the scene");
            if !removed.is_empty() {
                layer_feeds.invalidate(&removed);
            }
            layer_feeds.fps = inputs::playback_fps(p);
            let screen_base =
                mode == 2 && program.screen_base_active && screen_effects::is_screen(&script);
            let screen_layers = program.scripts.as_ref().is_some_and(|mix| {
                mix.layers.iter().any(|layer| {
                    layer.visible && layer.opacity > 0
                        && matches!(&layer.source, compositor::Source::Script { id, .. } if screen_effects::is_screen(id))
                })
            });
            let screen_input = screen_source.update(
                screen_base || screen_layers,
                access.screen,
                blocked
                    || live.is_some()
                    || p.level == 0
                    || (!preview
                        && (out.is_none()
                            || if scene.enabled {
                                surfaces.is_empty()
                            } else {
                                boards.is_empty()
                            })),
                paused,
            );
            layer_feeds.screen = if screen_layers {
                screen_input.clone()
            } else {
                Default::default()
            };
            let mut layer_frames =
                if let (Some(workers), Some(layout)) = (&program.scripts, &script_layout) {
                    layer_feeds.update(
                        workers,
                        paused || blocked || live.is_some(),
                        layout,
                        tap,
                        revision,
                    )
                } else {
                    layer_feeds = Default::default();
                    inputs::LayerFrames::default()
                };
            interactive.update(
                program,
                &points,
                access,
                blocked
                    || live.is_some()
                    || p.level == 0
                    || (!preview && (!scene.enabled || surfaces.is_empty() || out.is_none())),
                paused,
                Duration::from_secs_f32(layer_clock),
                now,
                &mut pulses,
                &mut layer_frames,
                crate::platform::lighting_positions,
            );
            if !program.needs_base {
                feed = None;
                frozen = None;
            } else if mode >= 2 && feed.is_none() {
                feed = inputs::Feed::configured(
                    mode,
                    &script,
                    p.params[&script].clone(),
                    script_layout.clone(),
                    paused || blocked || live.is_some(),
                )
                .ok();
            }
            if let (Some(input), Some(point)) = (feed.as_ref(), tap) {
                input.tap(point);
            }
            let render_error = feed.as_ref().and_then(|f| {
                f.update(
                    &p,
                    paused || blocked || live.is_some(),
                    script_layout.clone(),
                    revision,
                    if screen_base {
                        &screen_input
                    } else {
                        &screen_effects::Input::Off
                    },
                )
            });
            let external = feed.as_ref().and_then(|input| {
                if mode == 2 {
                    input.read_at(&points)
                } else {
                    input.read()
                }
            });
            // Hold the last visible frame for both a new script and a remap.
            // The first coherent result, not a black placeholder, starts the fade.
            if mode == 2
                && feed.is_some()
                && external.is_none()
                && render_error.is_none()
                && live.is_none()
                && !blocked
                && p.level > 0
            {
                // A remap invalidates the script's point order. Never render
                // an all-black fallback just to start or cancel a LED test.
                thread::sleep(Duration::from_millis(4));
                continue;
            }
            if !paused || frozen.is_none() || p.mode == 2 {
                frozen = external;
            }
            let wled = live.is_some();
            let mut f = if let Some(frame) = live.or_else(|| frozen.clone()) {
                frame
            } else if p.mode == 2 {
                vec![[0; 3]; points.len()]
            } else if p.mode == 1 {
                vec![[(p.fixed >> 16) as u8, (p.fixed >> 8) as u8, p.fixed as u8]; points.len()]
            } else {
                points
                    .iter()
                    .enumerate()
                    .map(|(i, &[x, y])| {
                        EFFECTS[p.effect].at(clock, i, x as f32 / 320., y as f32 / 200.)
                    })
                    .collect()
            };
            let coherent = !wled && f.len() == points.len();
            if coherent {
                if p.mode != 1 {
                    p.motion.recolor(&mut f);
                }
                program.render_with(&points, &mut f, layer_clock, &layer_frames);
            }
            playback.apply(
                &p,
                now.duration_since(epoch),
                blocked || !coherent,
                &mut f,
                program.ends,
            );
            let rendered = Instant::now();
            let mut transmitted = false;
            if let Some((native, send)) = &mut out {
                let spatial = scene.enabled && coherent && !surfaces.is_empty();
                let mut packet =
                    bindings::batch(&f, if wled || spatial { &[] } else { &routes }, probe);
                if spatial {
                    packet.devices = tiles.iter().filter_map(|t| t.frame(&f, probe)).collect();
                }
                if *native && identify {
                    let (active, test) = {
                        let mut g = s.lock().unwrap();
                        let now = Instant::now();
                        let active = g.identifying(now, wled);
                        let test = g.testing_led(now, wled).filter(|_| {
                            Arc::ptr_eq(&g.surfaces, &surfaces)
                                && Arc::ptr_eq(&g.p.scene, &scene)
                                && g.p.level == p.level
                                && coherent
                        });
                        (active, test)
                    };
                    if let Some((device, elapsed)) = active {
                        if let Some(surface) = surfaces.iter().find(|t| t.device == device) {
                            workspace::identify(&mut packet, surface, elapsed, p.level);
                        }
                    } else if let Some((index, led, elapsed)) = test {
                        if let Some(tile) = tiles.get(index) {
                            tile.blink(&mut packet, &f, led, elapsed, p.level);
                        }
                    }
                }
                let stable = !p.wled
                    && !identify
                    && probe.is_none()
                    && !playback.active()
                    && (paused || p.mode == 1 && !program.animated);
                if static_output.should_send(&packet, stable, rendered) {
                    if send(packet).is_err() {
                        out = None;
                    } else {
                        transmitted = true;
                    }
                }
            }
            let sent = Instant::now();
            if coherent && !blocked {
                program.render_keyboard_preview(&points, &mut f, &layer_frames, p.level);
            }
            {
                let mut g = s.lock().unwrap();
                g.render.record(rendered, Some(rendered - render_started));
                g.script_render = feed
                    .as_ref()
                    .filter(|_| p.mode == 2 && !wled)
                    .map(|f| f.render.clone());
                g.connected = out.is_some();
                g.native_channel = matches!(out, Some((true, _)));
                if !g.native_channel {
                    g.identify = None;
                    g.led_test = None;
                }
                if transmitted {
                    g.sent.record(sent, Some(sent - rendered));
                }
                g.receiving = frozen.is_some();
                g.render_error = render_error;
                g.wled_active = wled;
                g.wled_bound = udp.is_some();
                g.backdrop.clear();
                if preview
                    && scene.background
                    && !wled
                    && g.game_frame.is_none()
                    && (mode != 2
                        || frozen.is_some()
                        || program.scripts.is_some()
                        || !program.needs_base)
                    && coherent
                {
                    g.backdrop.extend_from_slice(
                        &f[points.len() - workspace::BACKDROP_LEN..points.len()],
                    );
                }
                g.plan = plan.clone();
                g.layer_frames = layer_frames;
                g.base_cache = feed
                    .as_ref()
                    .filter(|_| mode == 2)
                    .map(|f| (script.clone(), f.status()));
                g.layer_caches = layer_feeds.statuses();
                g.fading = playback.active();
                g.frame = f;
                g.tiles = tiles.clone();
                g.preview_points = points.clone();
            }
            next += FRAME_INTERVAL;
            if out.is_none() && !preview
                || (!p.wled && !playback.active() && (paused || p.mode == 1 && !program.animated))
            {
                next =
                    now + Duration::from_millis(if out.is_none() && !preview { 500 } else { 80 });
            }
            next = next.max(Instant::now());
            thread::sleep(next.saturating_duration_since(Instant::now()));
        }
    });
}
