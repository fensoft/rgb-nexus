//! The report writers and the capability announcement share the same order.
use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::AtomicU64;
pub(super) fn ducky(tkl: bool) -> &'static [(u8, u8)] {
    if tkl {
        layouts::DUCKY_TKL
    } else {
        layouts::DUCKY
    }
}
pub(super) fn corsair(pid: u16) -> (&'static [(u8, u8)], usize) {
    match pid {
        0x1b11 => (layouts::K95, 168),
        0x1b2d | 0x1b82 => (layouts::PLAT, 168),
        0x1b33 => (layouts::LUX, 144),
        0x1b38 | 0x1b49 | 0x1b6b | 0x1b55 => (layouts::MK2, 144),
        _ => (layouts::CORSAIR, 144),
    }
}
pub(super) fn matrix(i: usize) -> usize {
    i % 21 + 1 + 22 * (i / 21)
}
pub(super) fn asus_cell(i: usize) -> usize {
    i % 21 + 1 + 22 * (i / 21).saturating_sub(1).min(5)
}
pub(super) fn logitech(i: usize) -> (u8, usize) {
    if i < CELLS.len() {
        (pipes::HID[i] as u8, CELLS[i])
    } else {
        (scene::PAD_HID[i - CELLS.len()], scene::PAD[i - CELLS.len()])
    }
}
pub(super) fn logitech_count(pid: u16) -> usize {
    if matches!(pid, 0xc330 | 0xc339) {
        87
    } else {
        104
    }
}
pub(super) fn alloy() -> impl Iterator<Item = (u16, u8)> {
    layouts::FPS
        .iter()
        .enumerate()
        .filter(|(_, idx)| **idx != 255)
        .map(|(i, &idx)| {
            (
                layouts::CHANNEL[idx as usize] as u16,
                (1 + i % 23 * 20 / 22 + 22 * (i / 23)) as u8,
            )
        })
}
pub(super) fn summoner() -> impl Iterator<Item = (u16, u8)> {
    layouts::XPG
        .iter()
        .enumerate()
        .filter(|(_, idx)| **idx != 255)
        .map(|(i, &idx)| (idx as u16, matrix(i) as u8))
}
fn fingerprint(value: impl Hash) -> u64 {
    let mut hash = DefaultHasher::new();
    value.hash(&mut hash);
    hash.finish()
}
pub(super) fn serial(info: &hidapi::DeviceInfo) -> Option<String> {
    info.serial_number()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.chars().all(|c| c == '0'))
        .map(|sn| {
            format!(
                "{:016x}",
                fingerprint((info.vendor_id(), info.product_id(), sn))
            )
        })
}
impl<T: Transport> Device<T> {
    pub(super) fn sites(&self) -> Vec<(u16, u8)> {
        use Protocol::*;
        let indexed = |map: &[(u8, u8)]| map.iter().map(|&(i, c)| (i as u16, c)).collect();
        match self.kind {
            Lamp(_) | Vial | Qmk => self
                .map
                .iter()
                .enumerate()
                .map(|(i, &c)| (i as u16, c as u8))
                .collect(),
            Logitech(pid) => (0..logitech_count(pid))
                .map(|i| {
                    let (usage, cell) = logitech(i);
                    (usage as u16, cell as u8)
                })
                .collect(),
            Asus => (0..167).map(|i| (i as u16, asus_cell(i) as u8)).collect(),
            Razer { .. } => (0..132).map(|i| (i, i as u8)).collect(),
            Wooting(_) => (0..126).map(|i| (i as u16, matrix(i) as u8)).collect(),
            Ducky(tkl) => indexed(ducky(tkl)),
            Corsair(0x1b3d) => vec![],
            Corsair(pid) => indexed(corsair(pid).0),
            Alloy => alloy().collect(),
            Summoner => summoner().collect(),
            _ => vec![],
        }
    }

    pub(super) fn topology(&self, info: &hidapi::DeviceInfo) -> Option<scene::Topology> {
        use Protocol::*;
        let zones = match self.kind {
            Kone(_) | Peripheral(..) => return None,
            G213 => 5,
            Msi | Corsair(0x1b3d) => 3,
            Acer => self.map.len(),
            Apex(true) => 8,
            Apex(false) => 10,
            _ => 0,
        };
        let leds = self.sites();
        let vid = info.vendor_id();
        let pid = info.product_id();
        let revision = fingerprint((
            vid,
            pid,
            info.release_number(),
            info.interface_number(),
            info.usage_page(),
            info.usage(),
            self.revision,
            &leds,
            zones,
        ));
        let stable = serial(info);
        static NEXT: LazyLock<AtomicU64> = LazyLock::new(|| {
            AtomicU64::new(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64
                    & !scene::CANVAS_ID
                    | 1,
            )
        });
        let reported = info
            .product_string()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(self.kind.id());
        let product = match (self.kind,vid,pid,leds.len()) {
            (Lamp(LampProfile::Smk),0x258a,0x0016,88)=>"CIY X77 ISO",
            (Lamp(LampProfile::Smk),0x258a,0x0016,87)=>"CIY X77 / ZUOYA X51",
            (Lamp(LampProfile::Smk),0x258a,0x002a,61)=>"E-YOOSO Z11",
            (Lamp(LampProfile::Smk),0x258a,0x001f,87)=>"Genesis Thor 300",
            (Lamp(LampProfile::Smk),0x05ac,0x024f,64)=>"NuPhy Air60 v1",
            _=>reported,
        };
        let name = format!(
            "{} · {vid:04X}:{pid:04X}",
            product
                .chars()
                .filter(|c| !c.is_control())
                .take(34)
                .collect::<String>()
        );
        // Distinguish SMK from standard HID and the X51 Fn profile on shared USB IDs.
        let driver = if self.kind == Lamp(LampProfile::Smk) { "smk" } else { self.kind.id() };
        let model = rgb_hub::keyboards::detected_model(vid, pid, driver, leds.len()).map(String::from);
        let t = scene::Topology {
            device: NEXT.fetch_add(1, Ordering::Relaxed),
            revision,
            stable,
            name,
            model,
            leds,
            zones,
        };
        t.valid().then_some(t)
    }
}
