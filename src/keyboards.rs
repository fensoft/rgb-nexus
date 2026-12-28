//! Output plugin catalogue shared by the desktop and the HID bridge.

/// Called only after the HID interface has matched the driver allowlist and
/// the protocol handshake succeeded. Never infer a model from a vendor alone.
pub fn detected_model(vid: u16, pid: u16, driver: &str, count: usize) -> Option<&'static str> {
    Some(match (vid, pid, driver, count) {
        (0x258a, 0x013b, "smk", 61) => "mini:smk-apayado-k61",
        (0x258a, 0x0016, "hid", 87) => "tkl:smk-x51",
        // SMK Zero has no separate X51 Fn collection.
        (0x258a, 0x001a, "hid", 87) => "tkl",
        (0xcafe, 0x4010, "lamp", 87) => "tkl",
        (0x046d, 0xc336, "logi", 0) => "full:logitech-g213",
        (0x046d, 0xc330 | 0xc339, "logi", 87) => "tkl",
        (0x046d, 0xc331 | 0xc337, "logi", 104) => "full:logitech-g810",
        (0x046d, 0xc32b | 0xc335, "logi", 104) => "full:logitech-g910",
        (0x046d, 0xc342, "logi", 104) => "full:logitech-g512",
        (0x046d, 0xc33c, "logi", 104) => "full:logitech-g513",
        (0x31e3, p, "wooting", 126) if p & 15 <= 2 => match p & 0xfff0 {
            0x1100 => "tkl:wooting-one",
            0x1200 | 0x1210 => "full",
            0x1220 | 0x1230 => "full:wooting-two-he",
            0x1300 | 0x1310 | 0x1320 | 0x1340 => "mini:wooting-60he",
            0x1400 => "tkl:wooting-80he",
            _ => return None,
        },
        (0x1532, 0x0257 | 0x0282, "razer", _) => "mini:razer-huntsman-mini",
        (0x1532, 0x026b, "razer", _) => "tkl:razer-huntsman-v2-tkl",
        (0x1532, 0x0a24, "razer", _) => "tkl:razer-blackwidow-v3-tkl",
        (0x1532, 0x0209 | 0x0243, "razer", _) => "tkl",
        (0x1532, 0x024e, "razer", _) => "full:razer-blackwidow-v3",
        (0x1532, 0x026c, "razer", _) => "full:razer-huntsman-v2",
        (0x1532, 0x0203|0x0216|0x021e|0x0227|0x022a|0x0241|0x0293|0x0228|0x025d|0x025e|0x0266|0x02a6|0x025a, "razer", _) => "full",
        (0x1b1c, 0x1b17|0x1b37|0x1b39, "corsair", _) => "tkl",
        (0x1b1c, 0x1b4f|0x1b13|0x1b33|0x1b38|0x1b49|0x1b6b|0x1b55|0x1b11|0x1b2d|0x1b82,"corsair",_) => "full",
        (0x04d9, 0x0356, "ducky", _) => "tkl",
        (0x04d9, 0x0348, "ducky", _)
        | (0x0951, 0x16dc, "hyperx", _)
        | (0x125f, 0x9418, "xpg", _) => "full",
        (0x1038, 0x161a, "steel", _) => "full:steelseries-apex-3",
        (0x1038, 0x1622, "steel", _) => "tkl",
        (0x1b1c, 0x1b3d, "k55", _) => "full",
        _ => return None,
    })
}
pub struct Family {
    pub id: &'static str,
    pub title: &'static str,
    pub models: &'static str,
}
macro_rules! families { ($(($id:literal,$title:literal,$models:literal)),+ $(,)?)=>{
pub const FAMILIES:&[Family]=&[$(Family{id:$id,title:$title,models:$models}),+];
}}
families![
    ("lamp", "LampArray", "ESP32-S2 · 87 LEDs"),
    ("hid", "LampArray HID", "Keyboards / mice / lights"),
    ("wooting", "Wooting", "One / Two / 60HE / 80HE"),
    (
        "razer",
        "Razer Chroma",
        "BlackWidow / Huntsman / Ornata / Cynosa / DeathStalker"
    ),
    ("steel", "SteelSeries", "Apex 3 / Apex 3 TKL"),
    (
        "logi",
        "Logitech G",
        "G213 / G410 / G512 / G513 / G810 / G910 / Pro"
    ),
    ("hyperx", "HyperX", "Alloy FPS RGB"),
    ("xpg", "XPG", "Summoner"),
    ("corsair", "Corsair RGB", "K65 / K68 / K70 / K95"),
    ("k55", "Corsair K55", "RGB · 3 zones"),
    ("ducky", "Ducky", "Shine 7 / One 2 RGB / TKL"),
    ("acer", "Acer Nitro", "ENEC · zone RGB"),
    ("asus", "ASUS ROG", "Strix / SCAR · per key"),
    ("msi", "MSI", "SteelSeries laptop · 3 zones"),
    ("vial", "VialRGB", "Vial · RGB Matrix"),
    ("qmk", "QMK", "OpenRGB firmware · rev 9 / B–E"),
    ("sense", "DualSense", "PS5 / Edge · USB + Bluetooth"),
    ("ds4", "DualShock 4", "PS4 · USB + Bluetooth"),
    ("kone", "ROCCAT Kone", "XTD / AIMO / Pure Ultra / Pro / Air / XP"),
    ("viper", "Razer", "Viper Mini / Mouse Dock Chroma"),
    ("g203", "Logitech", "G203 Lightsync"),
    ("qck", "SteelSeries", "QcK Prism Cloth M / XL"),
    ("mp750", "Cooler Master", "MP750 M / L / XL"),
    (
        "node",
        "Corsair",
        "Lighting Node Pro / Core · Commander Pro"
    ),
    ("nzxt", "NZXT", "Hue 2 / Ambient / Kraken X3"),
    ("aura", "ASUS Aura", "USB motherboard headers"),
    ("uni", "Lian Li", "UNI HUB SL"),
    ("a1", "Cooler Master", "ARGB Gen 2 A1 / V2 / Mini"),
    ("g933", "Logitech", "G933 headset"),
    ("arctis", "SteelSeries", "Arctis 5 / v2"),
    ("wled", "WLED", "DDP / DRGB"),
    ("artnet", "Art-Net", "ArtDMX"),
    ("sacn", "sACN", "E1.31"),
    ("adalight", "Adalight", "Serial · Ada"),
    ("hue", "Philips Hue", "Bridge · local API"),
    ("nano", "Nanoleaf", "External control v2"),
    ("govee", "Govee", "LAN · RGB"),
    ("lifx", "LIFX", "LAN · SetColor"),
    ("yeelight", "Yeelight", "LAN · RGB"),
    ("mqtt", "MQTT / HA", "JSON light / MQTT 3.1.1"),
    ("ha", "Home Assistant", "WebSocket · light"),
];
pub const DEFAULTS: &str = include_str!("../assets/outputs.json");
pub fn settings_path() -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    let base = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Application Support");
    #[cfg(not(target_os = "macos"))]
    let base = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    base.join("RgbHub/outputs.json")
}
pub fn enabled(config: &serde_json::Value, id: &str) -> bool {
    config[id].as_bool().unwrap_or(true)
}

pub fn firmware_directory() -> std::path::PathBuf {
    settings_path().with_file_name("firmware")
}

// Hold one OS lease across discovery, ISP, verification and possible recovery.
// The target lives beside the lock: Windows disallows reading a locked file.
pub fn acquire_firmware(usb:(u16,u16))->std::io::Result<std::fs::File>{
    let dir=firmware_directory();
    std::fs::create_dir_all(&dir)?;
    let lease=std::fs::OpenOptions::new().create(true).truncate(false).read(true).write(true)
        .open(dir.join("maintenance.lock"))?;
    lease.try_lock()?;
    std::fs::write(dir.join("target.json"),serde_json::to_vec(&usb)?)?;
    Ok(lease)
}

pub fn firmware_target()->Option<(u16,u16)>{
    let dir=firmware_directory();
    let f=std::fs::OpenOptions::new().read(true).write(true).open(dir.join("maintenance.lock")).ok()?;
    if !matches!(f.try_lock(),Err(std::fs::TryLockError::WouldBlock)){return None;}
    serde_json::from_slice(&std::fs::read(dir.join("target.json")).ok()?).ok()
}

pub fn group(index: usize) -> &'static [Family] {
    let usb = FAMILIES.iter().position(|f| f.id == "sense").unwrap();
    let lan = FAMILIES.iter().position(|f| f.id == "wled").unwrap();
    match index {
        0 => &FAMILIES[..usb],
        1 => &FAMILIES[usb..lan],
        _ => &FAMILIES[lan..],
    }
}
pub fn create_settings() -> std::io::Result<std::path::PathBuf> {
    use std::io::Write;
    let path = settings_path();
    std::fs::create_dir_all(path.parent().unwrap())?;
    let mut options = std::fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    match options.write(true).create_new(true).open(&path) {
        Ok(mut f) => f.write_all(DEFAULTS.as_bytes())?,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    Ok(path)
}
#[test]
fn output_pages() {
    let mut ids = std::collections::HashSet::new();
    for i in 0..3 {
        assert!(group(i).len() <= 16);
        for f in group(i) {
            assert!(ids.insert(f.id))
        }
    }
    assert_eq!(ids.len(), FAMILIES.len());
}

pub fn visible(
    page: usize,
    all: bool,
    detected: &[String],
    config: &serde_json::Value,
) -> Vec<&'static Family> {
    group(page)
        .iter()
        .filter(|f| {
            all || (enabled(config, f.id) && (page == 2 || detected.iter().any(|id| id == f.id)))
        })
        .collect()
}
#[test]
fn visibility() {
    let ids = vec!["lamp".into(), "wooting".into()];
    let cfg = serde_json::json!({"lamp":false,"wled":true});
    assert_eq!(
        visible(0, false, &ids, &cfg)
            .iter()
            .map(|f| f.id)
            .collect::<Vec<_>>(),
        ["wooting"]
    );
    assert_eq!(visible(2, false, &ids, &cfg).len(), group(2).len());
    assert_eq!(visible(0, true, &ids, &cfg).len(), group(0).len());
    assert!(visible(0, false, &[], &cfg).is_empty());
}
