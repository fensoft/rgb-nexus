//! Direct HID outputs. Each interface owns its handle and consumes only the newest frame.
use super::*;
use hidapi::{HidApi, HidDevice};
use rgb_hub::keyboards::enabled;
use rgb_hub::with_hid_setup;
use rgb_hub::scene;
#[path = "topology.rs"]
mod topology;
use std::{
    collections::HashSet,
    ffi::CString,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
#[path = "layouts.rs"]
mod layouts;
#[path = "outputs/locks.rs"]
mod locks;
use locks::LockLamps;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "extras.rs"]
mod extras;
#[path = "kone.rs"]
mod kone;
#[cfg(target_os = "macos")]
#[path = "outputs/hotplug.rs"]
mod hotplug;
#[path = "lighting.rs"]
pub(super) mod lighting;
type Color = [u8; 3];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LampProfile {
    Standard,
    Esp,
    Smk,
    SmkX51,
}

impl LampProfile {
    fn report(self, id: u8) -> u8 {
        // SMK reserves IDs 1..7 on the shared keyboard interface.
        if matches!(self, Self::SmkX51 | Self::Smk) {
            id + 7
        } else {
            id
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Protocol {
    Kone(kone::Model),
    Peripheral(&'static str, bool),
    Corsair(u16),
    Acer,
    Asus,
    Msi,
    Ducky(bool),
    Lamp(LampProfile),
    Wooting(bool),
    Razer { extended: bool, tx: u8, mode: u8 },
    Apex(bool),
    G213,
    Logitech(u16),
    Alloy,
    Summoner,
    Vial,
    Qmk,
}
impl Protocol {
    fn id(self) -> &'static str {
        match self {
            Self::Kone(_) => "kone",
            Self::Peripheral(id, _) => id,
            Self::Corsair(0x1b3d) => "k55",
            Self::Corsair(_) => "corsair",
            Self::Acer => "acer",
            Self::Asus => "asus",
            Self::Msi => "msi",
            Self::Ducky(_) => "ducky",
            Self::Lamp(LampProfile::Esp) => "lamp",
            Self::Lamp(_) => "hid",
            Self::Wooting(_) => "wooting",
            Self::Razer { .. } => "razer",
            Self::Apex(_) => "steel",
            Self::G213 | Self::Logitech(_) => "logi",
            Self::Alloy => "hyperx",
            Self::Summoner => "xpg",
            Self::Vial => "vial",
            Self::Qmk => "qmk",
        }
    }
}
// Only specific HID collections, never every interface of a vendor.
fn identify(v: u16, p: u16, i: i32, page: u16, u: u16) -> Vec<Protocol> {
    use Protocol::*;
    let kind = match (v, p, i, page, u) {
        (0x1e7d, _, _, _, _) if page != 0x59 => {
            return kone::identify(p, i, (page, u))
                .map(Kone)
                .into_iter()
                .collect()
        }
        (0xcafe, 0x4010, _, 0x59, _) => Lamp(LampProfile::Esp),
        (0x258a, 0x0016 | 0x001a, _, 0x59, 1) => Lamp(LampProfile::SmkX51),
        (0x258a, 0x002a | 0x001f | 0x013b, _, 0x59, 1) | (0x05ac, 0x024f, _, 0x59, 1) =>
            return vec![Lamp(LampProfile::Smk),Lamp(LampProfile::Standard)],
        (_, _, _, 0x59, 1) => Lamp(LampProfile::Standard),
        (0x31e3, _, _, 0x1337 | 0xff55, _)
            if p & 15 <= 2
                && matches!(
                    p & 0xfff0,
                    0x1100
                        | 0x1200
                        | 0x1210
                        | 0x1220
                        | 0x1230
                        | 0x1300
                        | 0x1310
                        | 0x1320
                        | 0x1340
                        | 0x1400
                ) =>
        {
            Wooting(page == 0xff55)
        }
        (
            0x1b1c,
            0x1b3d | 0x1b17 | 0x1b37 | 0x1b39 | 0x1b4f | 0x1b13 | 0x1b33 | 0x1b38 | 0x1b49 | 0x1b6b
            | 0x1b55 | 0x1b11 | 0x1b2d | 0x1b82,
            1,
            0xffc2,
            _,
        ) => Corsair(p),
        (0x0cf2, 0x5130, _, 0xff5a, 1) => Acer,
        (0x0b05, 0x19b6 | 0x1866, _, 0xff31, 0x79) if rog_board() => Asus,
        (0x1770, 0xff00, _, _, _) => Msi,
        (0x04d9, 0x0348 | 0x0356, 1, _, _) => Ducky(p == 0x0356),
        (
            0x046d,
            0xc330 | 0xc342 | 0xc33c | 0xc331 | 0xc337 | 0xc32b | 0xc335 | 0xc339,
            1,
            0xff43,
            0x604,
        ) => Logitech(p),
        (0x046d, 0xc336, 1, 0xff43, 0x602) => G213,
        (0x1038, 0x161a, 3, _, _) => Apex(false),
        (0x1038, 0x1622, 1, 0xffc0, 1) => Apex(true),
        (0x0951, 0x16dc, 2, 0xff01, _) => Alloy,
        (0x125f, 0x9418, 2, 0xff01, 1) => Summoner,
        (0x1532, 0x0203 | 0x0209 | 0x0216, 2, 1, 2) => Razer {
            extended: false,
            tx: 255,
            mode: 255,
        },
        (0x1532, 0x0221, 2, 1, 2) => Razer {
            extended: false,
            tx: 63,
            mode: 63,
        },
        (0x1532, 0x0295 | 0x0292 | 0x0298, 3, 12, 1)
        | (0x1532, 0x021e | 0x0227 | 0x022a | 0x0241 | 0x0243 | 0x0257, 2, 1, 2) => Razer {
            extended: true,
            tx: 63,
            mode: 63,
        },
        (0x1532, 0x0293 | 0x0228 | 0x025d | 0x025e, 2, 1, 2)
        | (0x1532, 0x0266 | 0x0282 | 0x02a6 | 0x026b | 0x026c, 3, 12, 1) => Razer {
            extended: true,
            tx: 31,
            mode: 31,
        },
        (0x1532, 0x024e, 3, 12, 1) | (0x1532, 0x025a | 0x0a24, 2, 1, 2) => Razer {
            extended: true,
            tx: 31,
            mode: 63,
        },
        (_, _, _, 0xff60, 0x61) => return vec![Vial, Qmk],
        _ => return extras::identify(v, p, i, page, u).into_iter().collect(),
    };
    #[cfg(target_os = "macos")]
    if matches!(kind, Acer | Asus | Msi) {
        return Vec::new();
    }
    vec![kind]
}
fn sample(g: &Grid, x: usize, y: usize) -> Color {
    // Real keys map to themselves, even when explicitly black. Only empty
    // padding cells inherit the nearest key, with CELLS order breaking ties.
    static NEAREST: LazyLock<[usize; 132]> = LazyLock::new(|| {
        std::array::from_fn(|k| {
            *CELLS
                .iter()
                .min_by_key(|&&c| {
                    (c % 22).abs_diff(k % 22).pow(2) + (c / 22).abs_diff(k / 22).pow(2)
                })
                .unwrap()
        })
    });
    let k = y.min(5) * 22 + x.min(21);
    if g[k] == [0; 3] {
        g[NEAREST[k]]
    } else {
        g[k]
    }
}
#[cfg(not(windows))]
fn rog_board() -> bool {
    false
}
#[cfg(windows)]
fn rog_board() -> bool {
    use win::Win32::System::Registry::*;
    let key: Vec<u16> = r"HARDWARE\DESCRIPTION\System\BIOS"
        .encode_utf16()
        .chain([0])
        .collect();
    let value: Vec<u16> = "BaseBoardProduct".encode_utf16().chain([0]).collect();
    let mut buf = [0u16; 128];
    let mut len = 256;
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    rc == 0
        && matches!(
            String::from_utf16_lossy(&buf).trim_end_matches('\0'),
            "G533ZM" | "G533ZW" | "G614JZ" | "G614PM" | "G713RW" | "G733QR" | "G733PZ"
        )
}
fn zone(g: &Grid, z: usize, count: usize) -> Color {
    let mut sum = [0usize; 3];
    let mut n = 0;
    for k in CELLS {
        if (k % 22 - 1) * count / 17 == z {
            n += 1;
            for c in 0..3 {
                sum[c] += g[k][c] as usize
            }
        }
    }
    sum.map(|v| (v / n.max(1)) as u8)
}
trait Transport {
    fn write(&self, data: &[u8]) -> Result<usize>;
    fn read_timeout(&self, data: &mut [u8], timeout: i32) -> Result<usize>;
    fn send_feature_report(&self, data: &[u8]) -> Result<()>;
    fn get_feature_report(&self, data: &mut [u8]) -> Result<usize>;
}
impl Transport for HidDevice {
    fn write(&self, data: &[u8]) -> Result<usize> {
        Ok(HidDevice::write(self, data)?)
    }
    fn read_timeout(&self, data: &mut [u8], timeout: i32) -> Result<usize> {
        Ok(HidDevice::read_timeout(self, data, timeout)?)
    }
    fn send_feature_report(&self, data: &[u8]) -> Result<()> {
        Ok(HidDevice::send_feature_report(self, data)?)
    }
    fn get_feature_report(&self, data: &mut [u8]) -> Result<usize> {
        Ok(HidDevice::get_feature_report(self, data)?)
    }
}
fn write(d: &impl Transport, b: &[u8]) -> Result<()> {
    if d.write(b)? < b.len() {
        return Err("short HID write".into());
    }
    Ok(())
}
fn packet(d: &impl Transport, data: &[u8]) -> Result<()> {
    let mut b = [0; 65];
    b[1..1 + data.len()].copy_from_slice(data);
    write(d, &b)
}
fn feature(d: &impl Transport, b: &[u8]) -> Result<()> {
    d.send_feature_report(b)?;
    Ok(())
}
fn razer(tx: u8, class: u8, command: u8, len: u8, args: &[u8]) -> [u8; 91] {
    let mut b = [0; 91];
    b[2] = tx;
    b[6..9].copy_from_slice(&[len, class, command]);
    b[9..9 + args.len()].copy_from_slice(args);
    b[89] = b[3..89].iter().fold(0, |v, b| v ^ b);
    b
}
fn hsv([r, g, b]: Color) -> Color {
    let [r, g, b] = [r, g, b].map(f32::from);
    let hi = r.max(g).max(b);
    let delta = hi - r.min(g).min(b);
    if delta == 0. {
        return [0, 0, hi as u8];
    }
    let h = if hi == r {
        (g - b) / delta
    } else if hi == g {
        2. + (b - r) / delta
    } else {
        4. + (r - g) / delta
    };
    [
        (h.rem_euclid(6.) * 256. / 6.) as u8,
        (delta * 255. / hi).round() as u8,
        hi as u8,
    ]
}
fn exchange<const N: usize>(d: &impl Transport, data: &[u8]) -> Result<[u8; N]> {
    let mut b = [0; N];
    b[1..1 + data.len()].copy_from_slice(data);
    write(d, &b)?;
    if d.read_timeout(&mut b, 150)? != N - 1 {
        return Err("unexpected HID response length".into());
    }
    Ok(b)
}
fn vial(d: &impl Transport, cmd: &[u8]) -> Result<[u8; 33]> {
    let b = exchange::<33>(d, cmd)?;
    if b[..2] != cmd[..2] {
        return Err("VialRGB unsupported".into());
    }
    Ok(b)
}
fn qmk(d: &impl Transport, cmd: &[u8]) -> Result<[u8; 65]> {
    let b = exchange::<65>(d, cmd)?;
    if b[0] != cmd[0] {
        return Err("unexpected QMK reply".into());
    }
    Ok(b)
}
fn position(x: u8, y: u8) -> usize {
    ((y.min(64) as usize * 5 + 32) / 64) * 22 + 1 + (x.min(224) as usize * 20 + 112) / 224
}
#[derive(Default)]
struct X51History {
    last: Option<[Color; 87]>,
    full: Option<Instant>,
    partial: bool,
}

impl X51History {
    fn refresh_due(&self, now: Instant) -> bool {
        self.partial
            && self
                .full
                .is_some_and(|t| now.duration_since(t) >= Duration::from_secs(1))
    }
}

struct Device<T = HidDevice> {
    d: T,
    commit: Option<T>,
    revision: u8,
    kind: Protocol,
    map: Vec<usize>,
    locks: LockLamps,
    restore: Vec<u8>,
    interval: u64,
}
impl<T: Transport> Device<T> {
    fn open(d: T, kind: Protocol) -> Result<Self> {
        let mut map = Vec::new();
        let mut locks = LockLamps::default();
        let mut restore = vec![];
        let mut interval = 16;
        let mut revision = 0;
        match kind {
            Protocol::Acer => {
                let mut ids = [0xa1, 0, 0, 0, 0];
                if d.get_feature_report(&mut ids)? != 5
                    || ids[1] > 3
                    || !ids[2..2 + ids[1] as usize].contains(&0x21)
                {
                    return Err("Nitro keyboard target missing".into());
                }
                feature(&d, &[0xa2, 0x21])?;
                let mut caps = [0; 9];
                caps[0] = 0xa3;
                if d.get_feature_report(&mut caps)? != 9
                    || caps[1] != 0x21
                    || !(2..=16).contains(&caps[4])
                {
                    return Err("Nitro zone descriptor".into());
                }
                map.resize(caps[4] as usize, 0);
            }
            Protocol::Asus => {
                let mut start = [0; 64];
                start[..2].copy_from_slice(&[0x5d, 0xbc]);
                feature(&d, &start)?;
            }
            Protocol::Lamp(profile) => {
                let esp = profile == LampProfile::Esp;
                let mut a = [0; 23];
                a[0] = profile.report(1);
                if d.get_feature_report(&mut a)
                    .map_err(|e| format!("LampArray GET attributes: {e}"))?
                    != 23
                    || a[0] != profile.report(1)
                {
                    return Err("LampArray attributes".into());
                }
                let n = u16::from_le_bytes([a[1], a[2]]);
                if esp && n != 87
                    || !esp && (!(1..=512).contains(&n) || !(1..=8).contains(&word(&a[15..])))
                {
                    return Err("unsupported LampArray".into());
                }
                interval = 5.max((word(&a[19..]) as u64).div_ceil(1000).min(1000));
                if profile == LampProfile::SmkX51
                    && n == 87
                    && matches!(word(&a[3..]), 360000 | 380000)
                    && word(&a[7..]) == 120000
                {
                    map.extend_from_slice(&CELLS);
                    // The 380 mm SMK Zero reports Left GUI (usage E3) last,
                    // after Right Arrow, rather than between Ctrl and Alt.
                    if word(&a[3..]) == 380000 {
                        map[77..].rotate_left(1);
                    }
                    locks = LockLamps::TKL;
                } else {
                    let mut coords = Vec::new();
                    for id in 0..n {
                        let [lo, hi] = id.to_le_bytes();
                        feature(&d, &[profile.report(2), lo, hi])
                            .map_err(|e| format!("LampArray SELECT {id}: {e}"))?;
                        let mut b = [0; 29];
                        b[0] = profile.report(3);
                        if d.get_feature_report(&mut b)
                            .map_err(|e| format!("LampArray GET lamp {id}: {e}"))?
                            != 29
                            || b[..3] != [profile.report(3), lo, hi]
                        {
                            return Err("lamp descriptor mismatch".into());
                        }
                        if word(&a[15..]) == 1 {
                            locks.bind(id as usize, b[28]);
                        }
                        coords.push((word(&b[3..]), word(&b[7..])));
                    }
                    let scale = |v: u32, max: u32, k: usize| {
                        ((v as f64 * k as f64 / max.max(1) as f64).round() as usize).min(k)
                    };
                    let xmax = coords.iter().map(|p| p.0).max().unwrap();
                    let ymax = coords.iter().map(|p| p.1).max().unwrap();
                    for (x, y) in coords {
                        let (x, y) = if esp {
                            (
                                (x as f64 / 19000.).round_ties_even() as usize,
                                (y as f64 / 19000.).round_ties_even() as usize,
                            )
                        } else {
                            (1 + scale(x, xmax, 20), scale(y, ymax, 5))
                        };
                        if x >= 22 || y >= 6 {
                            return Err("lamp bounds".into());
                        }
                        map.push(22 * y + x)
                    }
                    if esp {
                        locks.caps = locks.caps.or_else(|| map.iter().position(|&c| c == CELLS[50]));
                        locks.scroll = locks.scroll.or_else(|| map.iter().position(|&c| c == CELLS[14]));
                    } else if matches!(profile, LampProfile::Smk | LampProfile::SmkX51)
                        && matches!(n, 87 | 88) && locks == LockLamps::default()
                    {
                        locks = LockLamps::TKL;
                    }
                }
            }
            Protocol::Vial => {
                let b = exchange::<33>(&d, &[0xfe, 0])?;
                if !(4..=32).contains(&word(&b)) || b[12] & 1 == 0 {
                    return Err("not VialRGB".into());
                }
                let info = vial(&d, &[8, 0x40])?;
                let count = vial(&d, &[8, 0x43])?;
                let n = u16::from_le_bytes([count[2], count[3]]);
                if !(1..=512).contains(&n) || info[4] == 0 {
                    return Err("invalid VialRGB capabilities".into());
                }
                for i in 0..n {
                    let [lo, hi] = i.to_le_bytes();
                    let p = vial(&d, &[8, 0x44, lo, hi])?;
                    map.push(position(p[2], p[3]));
                }
                let mode = vial(&d, &[8, 0x41])?;
                restore.extend_from_slice(&[7, 0x41]);
                restore.extend_from_slice(&mode[2..8]);
            }
            Protocol::Qmk => {
                let rev = qmk(&d, &[1])?;
                revision = rev[1];
                if !matches!(revision, 9 | 11..=14) {
                    return Err("unsupported QMK RGB version".into());
                }
                let info = qmk(&d, &[3])?;
                let n = info[1] as usize;
                if n == 0 {
                    return Err("empty matrix".into());
                }
                if revision == 9 {
                    for i in 0..n {
                        let p = qmk(&d, &[5, i as u8])?;
                        map.push(position(p[1], p[2]))
                    }
                } else {
                    for i in (0..n).step_by(8) {
                        let count = (n - i).min(8);
                        let p = qmk(&d, &[5, i as u8, count as u8])?;
                        for k in 0..count {
                            let off = 1 + k * 7;
                            map.push(position(p[off], p[off + 1]))
                        }
                    }
                }
                let old = qmk(&d, &[4])?;
                restore = vec![7, old[3], old[4], old[5], old[1], old[2], 0];
            }
            Protocol::Peripheral("arctis" | "qck" | "mp750", _) => interval = 100,
            Protocol::Peripheral("a1", _) => interval = 34,
            Protocol::Kone(_) => interval = 40,
            Protocol::Alloy => interval = 35,
            _ => {}
        }
        Ok(Self {
            d,
            kind,
            map,
            locks,
            restore,
            interval,
            commit: None,
            revision,
        })
    }
    fn lamp_control(&self, autonomous: bool) -> Result<()> {
        let Protocol::Lamp(profile) = self.kind else {
            return Err("not a LampArray".into());
        };
        feature(&self.d, &[profile.report(6), u8::from(autonomous)])
    }
    fn activate(&self) -> Result<()> {
        let d = &self.d;
        match self.kind {
            Protocol::Kone(m) => m.start(d)?,
            Protocol::Peripheral("a1", _) => extras::a1_start(d)?,
            Protocol::Peripheral("g933", _) => {
                for z in [0, 1] {
                    let mut b = [0; 20];
                    b[..5].copy_from_slice(&[17, 255, 4, 202, z]);
                    write(d, &b)?
                }
            }
            Protocol::Corsair(pid) => {
                let special = matches!(
                    pid,
                    0x1b3d | 0x1b2d | 0x1b82 | 0x1b38 | 0x1b49 | 0x1b6b | 0x1b55 | 0x1b4f
                );
                if special {
                    packet(d, &[7, 4, 2])?
                }
                packet(d, &[7, 5, 2, 0, 3])?;
                if special {
                    packet(d, &[7, 5, 8, 0, 1])?
                }
            }
            Protocol::Ducky(_) => {
                packet(d, &[0x41, 1])?;
                wait(2)
            }
            Protocol::Lamp(_) => self.lamp_control(false)?,
            Protocol::Wooting(_) => {
                feature(d, &[0, 0xd0, 0xda, 33, 0, 0, 0, 0])?;
                wait(50)
            }
            Protocol::Apex(tkl) => {
                let mut b = vec![0; if tkl { 65 } else { 33 }];
                if tkl {
                    b[1] = 0x23;
                    b[2] = 16
                } else {
                    b[1] = 10;
                    b[3] = 100
                }
                write(d, &b)?
            }
            Protocol::Summoner => {
                let mut b = [0; 265];
                b[0] = 7;
                b[1] = 0xea;
                write(d, &b)?;
                wait(2)
            }
            Protocol::Qmk => {
                qmk(d, &[7, 0, 255, 255, 1, 128, 0])?;
            }
            Protocol::Vial => {
                exchange::<33>(d, &[7, 0x41, 1, 0, 128, 0, 255, 255])?;
            }
            _ => {}
        }
        Ok(())
    }
    fn release(&self) {
        match self.kind {
            Protocol::Kone(m) => m.release(&self.d),
            Protocol::Peripheral("a1", _) => {
                wait(10);
                let _ = packet(&self.d, &[128, 1, 2, 0]);
            }
            Protocol::Peripheral("node", _) => {
                let ch = lighting::strip("node").channel.min(1);
                let _ = packet(&self.d, &[0x38, ch, 1]);
                let _ = packet(&self.d, &[0x33, 255]);
            }
            Protocol::Corsair(_) => {
                let _ = packet(&self.d, &[7, 4, 1]);
            }
            Protocol::Lamp(_) => {
                let _ = self.lamp_control(true);
            }
            Protocol::Qmk => {
                let _ = qmk(&self.d, &self.restore);
            }
            Protocol::Vial => {
                let _ = exchange::<33>(&self.d, &self.restore);
            }
            _ => {}
        }
    }
    fn frame(&self, g: &Grid) -> Result<()> {
        self.write_colors(g, None)
    }
    fn write_colors(&self, g: &Grid, native: Option<&[Color]>) -> Result<()> {
        self.write_subset(g, native, None)
    }

    // Compare the final colors, not the source grid: calibration, brightness
    // and transitions between native and legacy input all affect lamp values.
    fn write_x51(
        &self,
        g: &Grid,
        native: Option<&[Color]>,
        history: &mut X51History,
        now: Instant,
    ) -> Result<bool> {
        let colors: [Color; 87] = std::array::from_fn(|i| {
            let cell = self.map[i];
            native.map_or_else(|| sample(g, cell % 22, cell / 22), |v| v[i])
        });
        let mut changed = [0usize; 87];
        let mut count = 0;
        if let Some(last) = &history.last {
            for (i, (a, b)) in colors.iter().zip(last).enumerate() {
                if a != b {
                    changed[count] = i;
                    count += 1;
                }
            }
            if count == 0 && !history.refresh_due(now) {
                return Ok(false);
            }
        }
        // A uniform frame already fits in a single range report. Periodically
        // refresh all lamps, even if an animation stops just after a delta.
        let partial = count > 0
            && count <= 80
            && history
                .full
                .is_some_and(|t| now.duration_since(t) < Duration::from_secs(1))
            && colors.iter().any(|c| *c != colors[0]);
        self.write_subset(g, Some(&colors), partial.then_some(&changed[..count]))?;
        if !partial {
            history.full = Some(now);
        }
        history.partial = partial;
        history.last = Some(colors);
        Ok(true)
    }

    fn write_subset(
        &self,
        g: &Grid,
        native: Option<&[Color]>,
        indices: Option<&[usize]>,
    ) -> Result<()> {
        let first = self.send_frame(g, native, indices);
        if self.kind != Protocol::Lamp(LampProfile::SmkX51) || first.is_ok() {
            return first;
        }
        // A reset or another lighting client may have restored autonomous mode.
        // Reacquire once and replay the entire staged image, not just its tail.
        wait(20);
        self.activate().map_err(|e| format!("X51 reacquire: {e}"))?;
        self.send_frame(g, native, None)
    }

    fn send_frame(
        &self,
        g: &Grid,
        native: Option<&[Color]>,
        indices: Option<&[usize]>,
    ) -> Result<()> {
        let segment = |i: usize, n| native.map_or_else(|| zone(g, i, n), |px| px[i]);
        let color = |i: usize, cell: usize| {
            native.map_or_else(|| sample(g, cell % 22, cell / 22), |v| v[i])
        };
        let d = &self.d;
        match self.kind {
            Protocol::Acer => {
                for i in 0..self.map.len() {
                    let [r, g, b] = segment(i, self.map.len());
                    let [lo, hi] = (1u16 << i).to_le_bytes();
                    feature(d, &[0xa4, 0x21, 2, 100, 0, 1, r, g, b, lo, hi])?;
                }
            }
            Protocol::Asus => {
                for start in (0usize..167).step_by(16) {
                    let n = (167 - start).min(16);
                    let mut report = [0; 64];
                    report[..9].copy_from_slice(&[0x5d, 0xbc, 0, 1, 1, 1, start as u8, n as u8, 0]);
                    for j in 0..n {
                        let k = start + j;
                        report[9 + j * 3..12 + j * 3]
                            .copy_from_slice(&color(k, topology::asus_cell(k)));
                    }
                    feature(d, &report)?;
                }
            }
            Protocol::Kone(m) => m.send(d, g, native)?,
            Protocol::Peripheral(id, bt) => extras::send(d, id, bt, g, native)?,
            Protocol::Msi => {
                for n in 1..=7 {
                    let [r, g, b] = segment(if n <= 3 { n - 1 } else { 1 }, 3);
                    feature(d, &[1, 2, 64, n as u8, r, g, b, 236])?
                }
            }
            Protocol::Ducky(tkl) => {
                let mut pixels = [0; 465];
                for (i, &(led, cell)) in topology::ducky(tkl).iter().enumerate() {
                    let j = led as usize * 3;
                    pixels[j..j + 3].copy_from_slice(&color(i, cell as usize))
                }
                let mut header = [0; 65];
                header[1] = 0x56;
                header[2] = 0x81;
                header[5] = 1;
                header[9] = 8;
                header[13..17].fill(0xaa);
                write(d, &header)?;
                wait(2);
                let mut start = 0;
                for k in 0..8 {
                    let mut b = [0; 65];
                    b[1..4].copy_from_slice(&[0x56, 0x83, k]);
                    let offset = if k == 0 {
                        b[5] = 1;
                        b[9] = 128;
                        b[10] = 1;
                        b[12] = 193;
                        b[17..21].fill(255);
                        25
                    } else {
                        5
                    };
                    let n = (65 - offset).min(pixels.len() - start);
                    b[offset..offset + n].copy_from_slice(&pixels[start..start + n]);
                    start += n;
                    write(d, &b)?;
                    wait(2)
                }
                packet(d, &[0x51, 0x28, 0, 0, 255])?;
            }
            Protocol::Corsair(0x1b3d) => {
                let mut b = vec![7, 0x25, 0, 0];
                for i in 0..3 {
                    b.extend(segment(i, 3))
                }
                packet(d, &b)?
            }
            Protocol::Corsair(pid) => {
                let (map, size) = topology::corsair(pid);
                let mut channels = [[0; 168]; 3];
                for (i, &(led, cell)) in map.iter().enumerate() {
                    let color = color(i, cell as usize);
                    for c in 0..3 {
                        channels[c][led as usize] = color[c]
                    }
                }
                for (c, channel) in channels.iter().enumerate() {
                    for (i, data) in channel[..size].chunks(60).enumerate() {
                        let mut b = [0; 65];
                        b[1..4].copy_from_slice(&[127, i as u8 + 1, data.len() as u8]);
                        b[5..5 + data.len()].copy_from_slice(data);
                        write(d, &b)?
                    }
                    packet(d, &[7, 0x28, c as u8 + 1, 3, if c == 2 { 2 } else { 1 }])?
                }
            }
            Protocol::Lamp(profile) => {
                let esp = profile == LampProfile::Esp;
                // A uniform X51 effect needs a single 10-byte range, not 11
                // fragmented 51-byte writes to the keyboard's 8-byte EP0.
                if profile == LampProfile::SmkX51 && self.map.len() == 87 {
                    let [r, gc, b] = color(0, self.map[0]);
                    if self
                        .map
                        .iter()
                        .enumerate()
                        .all(|(i, &cell)| color(i, cell) == [r, gc, b])
                    {
                        return feature(d, &[profile.report(5), 1, 0, 0, 86, 0, r, gc, b, 255])
                            .map_err(|e| format!("X51 range: {e}").into());
                    }
                }
                let count = indices.map_or(self.map.len(), <[usize]>::len);
                for start in (0..count).step_by(8) {
                    let len = (count - start).min(8);
                    let mut p = [0; 51];
                    p[..3].copy_from_slice(&[
                        profile.report(4),
                        len as u8,
                        (start + len == count) as u8,
                    ]);
                    for k in 0..len {
                        let index = indices.map_or(start + k, |ids| ids[start + k]);
                        let cell = self.map[index];
                        p[3 + 2 * k..5 + 2 * k].copy_from_slice(&(index as u16).to_le_bytes());
                        let j = 19 + 4 * k;
                        p[j..j + 3].copy_from_slice(&if esp && native.is_none() {
                            g[cell]
                        } else {
                            color(index, cell)
                        });
                        p[j + 3] = 255
                    }
                    if matches!(profile, LampProfile::Smk | LampProfile::SmkX51) {
                        wait(2);
                    }
                    feature(d, &p)
                        .map_err(|e| format!("LampArray frame group {}: {e}", start / 8))?;
                }
            }
            Protocol::Wooting(v3) => {
                let mut b = vec![0; if v3 { 2046 } else { 257 }];
                b[..4].copy_from_slice(&if v3 {
                    [4, 0xd1, 0xda, 11]
                } else {
                    [0, 0xd0, 0xda, 11]
                });
                for i in 0..126 {
                    let [r, g, b1] = color(i, topology::matrix(i)).map(u16::from);
                    let v = ((r >> 3) << 11) | ((g >> 2) << 5) | (b1 >> 3);
                    b[4 + 2 * i..6 + 2 * i].copy_from_slice(&v.to_le_bytes())
                }
                write(d, &b)?
            }
            Protocol::Apex(tkl) => {
                let mut b = vec![0; if tkl { 65 } else { 33 }];
                let n = if tkl { 8 } else { 10 };
                b[1] = if tkl { 0x21 } else { 0x0b };
                if tkl {
                    b[2] = 255
                }
                for i in 0..n {
                    b[3 + i * 3..6 + i * 3].copy_from_slice(&segment(i, n))
                }
                write(d, &b)?
            }
            Protocol::Logitech(pid) => {
                let commit = self
                    .commit
                    .as_ref()
                    .ok_or("missing Logitech short-report collection")?;
                let g910 = matches!(pid, 0xc32b | 0xc335);
                let count = topology::logitech_count(pid);
                for start in (0..count).step_by(14) {
                    let mut report = [0; 64];
                    report[..8].copy_from_slice(&[
                        18,
                        255,
                        if g910 { 15 } else { 12 },
                        if g910 { 61 } else { 58 },
                        0,
                        1,
                        0,
                        14,
                    ]);
                    for k in 0..14.min(count - start) {
                        let i = start + k;
                        let off = 8 + 4 * k;
                        let (usage, cell) = topology::logitech(i);
                        report[off] = usage;
                        report[off + 1..off + 4].copy_from_slice(&color(i, cell));
                    }
                    write(d, &report)?;
                }
                let mut b = [0; 20];
                b[..4].copy_from_slice(&if g910 {
                    [17, 255, 15, 93]
                } else {
                    [17, 255, 12, 90]
                });
                write(commit, &b)?;
            }
            Protocol::G213 => {
                for z in 0..5 {
                    let mut b = [0; 20];
                    b[..6].copy_from_slice(&[17, 255, 12, 58, z + 1, 1]);
                    b[6..9].copy_from_slice(&segment(z as usize, 5));
                    b[9] = 2;
                    write(d, &b)?;
                    d.read_timeout(&mut b, 8)?;
                }
            }
            Protocol::Alloy => {
                for channel in 0..3 {
                    let mut b = [0; 264];
                    b[..4].copy_from_slice(&[7, 22, 1 + channel as u8, 0xa0]);
                    for (j, (idx, cell)) in topology::alloy().enumerate() {
                        b[idx as usize] = color(j, cell as usize)[channel];
                    }
                    feature(d, &b)?;
                    wait(10)
                }
            }
            Protocol::Summoner => {
                let mut pixels = [0; 504];
                for (i, (idx, cell)) in topology::summoner().enumerate() {
                    let j = idx as usize * 4;
                    pixels[j] = 100;
                    pixels[j + 1..j + 4].copy_from_slice(&color(i, cell as usize));
                }
                for (i, chunk) in pixels.chunks(256).enumerate() {
                    let mut b = [0; 265];
                    b[..5].copy_from_slice(&[7, 0xa3, 8, 0, i as u8]);
                    b[6..6 + chunk.len()].copy_from_slice(chunk);
                    write(d, &b)?;
                    wait(2)
                }
            }
            Protocol::Razer { extended, tx, mode } => {
                for row in 0..6 {
                    let mut data = if extended {
                        vec![0, 0, row, 0, 21]
                    } else {
                        vec![255, row, 0, 21]
                    };
                    data.extend_from_slice(
                        native.unwrap_or(g)[row as usize * 22..row as usize * 22 + 22]
                            .as_flattened(),
                    );
                    feature(
                        d,
                        &if extended {
                            razer(tx, 15, 3, 71, &data)
                        } else {
                            razer(tx, 3, 11, 70, &data)
                        },
                    )?;
                    wait(1)
                }
                feature(
                    d,
                    &if extended {
                        razer(mode, 15, 2, 12, &[0, 0, 8])
                    } else {
                        razer(mode, 3, 10, 2, &[5, 0])
                    },
                )?;
            }
            Protocol::Vial => {
                for (i, chunk) in self.map.chunks(9).enumerate() {
                    let [lo, hi] = ((i * 9) as u16).to_le_bytes();
                    let mut b = vec![7, 0x42, lo, hi, chunk.len() as u8];
                    for (k, &cell) in chunk.iter().enumerate() {
                        b.extend(hsv(color(i * 9 + k, cell)))
                    }
                    vial(d, &b)?;
                }
            }
            Protocol::Qmk => {
                for (i, chunk) in self.map.chunks(15).enumerate() {
                    let mut b = if self.revision < 13 {
                        vec![9, (i * 15) as u8, chunk.len() as u8]
                    } else {
                        vec![9, chunk.len() as u8]
                    };
                    for (k, &cell) in chunk.iter().enumerate() {
                        if self.revision >= 13 {
                            b.push((15 * i + k) as u8);
                        }
                        b.extend(color(i * 15 + k, cell))
                    }
                    let mut report = [0; 65];
                    report[1..1 + b.len()].copy_from_slice(&b);
                    write(d, &report)?;
                }
            }
        }
        Ok(())
    }
}

fn stream(
    device: &Device,
    stop: &AtomicBool,
    key: diagnostics::Key,
    topology: Option<&Topology>,
) -> Result<()> {
    let mut last = None;
    let mut previous = None;
    let generation = state().resumes;
    let mut last_send = Instant::now();
    let mut check = Instant::now();
    let x51 = device.kind == Protocol::Lamp(LampProfile::SmkX51) && device.map.len() == 87;
    let mut history = X51History::default();
    let mut autonomous = false;
    loop {
        let (sample, (mut native, probe), canvas, epoch, local) = {
            let mut s = state();
            if stop.load(Ordering::Relaxed) || s.suspended || s.resumes != generation {
                break;
            }
            if s.lamp_autonomous(key) {
                // Suppress every source, including native frames and calibration.
                // Keep the worker alive for health checks and host-mode resume.
                (None, (None, None), false, s.output_epoch, true)
            } else {
                let direct = s.canvas_colors(key);
                let canvas = direct.0.is_some();
                let colors = if canvas {
                    direct
                } else {
                    topology.map_or((None, None), |t| s.native_colors(t.device, Instant::now()))
                };
                (s.read_frame(key), colors, canvas, s.output_epoch, false)
            }
        };
        if local && !autonomous {
            device.lamp_control(true)?;
            last = None;
            previous = None;
            history = X51History::default();
        }
        autonomous = local;
        let (grid, stamp) = sample.unzip();
        let g = grid.map(|frame| {
            if canvas {
                frame
            } else {
                lighting::mapped(device.kind.id(), &frame)
            }
        });
        if let (Some(colors), Some(t)) = (&mut native, topology) {
            if !canvas {
                lighting::map_native(key.0, t, colors);
            }
            if let Some((i, color)) = probe {
                colors[i] = color;
            }
        }
        let track_locks = cfg!(windows) && device.locks != LockLamps::default() && g.is_some();
        if let (true, Some(grid), None) = (track_locks, &g, probe) {
            device.overlay_locks(grid, &mut native, locks::active());
        }
        let keepalive = matches!(device.kind, Protocol::Peripheral("a1", _))
            || matches!(device.kind, Protocol::Peripheral("node", _))
                && last_send.elapsed() >= Duration::from_secs(1);
        let changed = native != previous
            || (native.is_none() && g != last)
            || (g.is_some() && (keepalive || history.refresh_due(Instant::now())));
        if changed {
            if let Some(frame) = g {
                if last.is_none() {
                    device.activate()?
                }
                let sent = if x51 {
                    device.write_x51(&frame, native.as_deref(), &mut history, Instant::now())?
                } else if let Some(colors) = native.as_deref() {
                    device.write_colors(&frame, Some(colors))?;
                    true
                } else {
                    device.frame(&frame)?;
                    true
                };
                if sent {
                    last_send = Instant::now();
                    state().written(key, stamp.flatten(), last_send);
                }
            } else {
                history = X51History::default();
                device.release()
            }
            last = g;
            previous = native;
        }
        if let Protocol::Lamp(profile) = device.kind {
            if check.elapsed() > Duration::from_secs(2)
                && (profile != LampProfile::SmkX51 || last_send.elapsed() > Duration::from_secs(2))
            {
                let mut attrs = [0; 23];
                attrs[0] = profile.report(1);
                if device
                    .d
                    .get_feature_report(&mut attrs)
                    .map_err(|e| format!("LampArray health check: {e}"))?
                    != 23
                {
                    return Err("lamp disconnected".into());
                }
                check = Instant::now()
            }
        }
        let interval = device.interval.max(lighting::interval(device.kind.id()));
        // After an unchanged sample the preceding transfer has already
        // observed its minimum delay. Sleep until new work, with a bounded
        // timeout for health checks. Probes and keepalives run on a clock.
        if !changed
            && probe.is_none()
            && !history.partial
            && interval < 250
            && !matches!(device.kind, Protocol::Peripheral("a1" | "node", _))
        {
            let timeout = if track_locks { 75 } else { 250 };
            drop(
                OUTPUT_CHANGED
                    .wait_timeout_while(state(), Duration::from_millis(timeout), |s| {
                        s.output_epoch == epoch
                            && s.resumes == generation
                            && !s.suspended
                            && !stop.load(Ordering::Relaxed)
                    })
                    .unwrap(),
            );
        } else {
            wait_frame(interval, generation);
        }
    }
    if last.is_some() {
        device.release()
    }
    Ok(())
}
// Count the whole lifetime of a USB handle, including initialization before
// the device becomes visible in diagnostics. Shutdown closes admission first.
pub(super) struct UsbLease;
impl UsbLease {
    pub(super) fn acquire() -> Option<Self> {
        let mut hub = state();
        if hub.stopping || hub.suspended {
            return None;
        }
        hub.usb_workers += 1;
        Some(Self)
    }
}
impl Drop for UsbLease {
    fn drop(&mut self) {
        state().usb_workers -= 1;
        POWER.notify_all();
    }
}

fn open_hid(open: impl FnOnce() -> hidapi::HidResult<HidDevice>) -> hidapi::HidResult<HidDevice> {
    let result = with_hid_setup(open);
    #[cfg(target_os = "macos")]
    if result.is_err() {
        output::HID_OPEN_FAILED.store(true, Ordering::Relaxed);
    }
    result
}

struct Worker {
    usb: (u16,u16),
    stop: Arc<AtomicBool>,
    handle: thread::JoinHandle<()>,
    choices: Vec<Protocol>,
}
fn worker(api: Arc<HidApi>, path: CString, choices: Vec<Protocol>, usb:(u16,u16)) -> Worker {
    let allowed = choices.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let quit = stop.clone();
    let builder = thread::Builder::new().name(format!("RGB USB {}", allowed[0].id()));
    let run = move || {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let Some(_lease) = UsbLease::acquire() else { return };
        let mut hash = DefaultHasher::new();
        path.hash(&mut hash);
        let instance = hash.finish();
        let mut id = allowed[0].id();
        let result = (|| -> Result<()> {
            let mut selected = None;
            for &kind in &allowed {
                id = kind.id();
                let handle = open_hid(|| api.open_path(&path))?;
                let mut dev = match Device::open(handle, kind) {
                    Ok(v) => v,
                    Err(e) if kind == *allowed.last().unwrap() => return Err(e),
                    Err(_) => continue,
                };
                if let Protocol::Logitech(pid) = kind {
                    let serial = api
                        .device_list()
                        .find(|x| x.path() == path.as_c_str())
                        .and_then(|x| x.serial_number())
                        .filter(|s| !s.trim().is_empty());
                    let mut matches = api.device_list().filter(|x| {
                        x.vendor_id() == 0x046d
                            && x.product_id() == pid
                            && x.interface_number() == 1
                            && x.usage_page() == 0xff43
                            && x.usage() == 0x602
                            && serial.is_none_or(|sn| x.serial_number() == Some(sn))
                    });
                    let info = matches.next().ok_or("missing Logitech control interface")?;
                    if matches.next().is_some() {
                        return Err("ambiguous Logitech control interface".into());
                    }
                    dev.commit = Some(open_hid(|| info.open_device(&api))?);
                }
                selected = Some(dev);
                break;
            }
            let dev = selected.ok_or("no compatible protocol")?;
            if state().stopping {
                dev.release();
                return Ok(());
            }
            let info = api.device_list().find(|i| i.path() == path.as_c_str());
            let mut topology = info.and_then(|i| dev.topology(i));
            {
                let mut s = state();
                if s.keyboards.len() >= scene::MAX_DEVICES {
                    topology = None;
                }
                if let Some(t) = &topology {
                    s.keyboards.push(t.clone());
                }
                *s.outputs.entry(id).or_default() += 1;
                s.diagnostics.open((id, instance));
                s.errors.remove(id);
                if id == "lamp" {
                    s.cells = dev.map.clone()
                }
            }
            let count = match dev.kind {
                Protocol::Kone(m) => m.count(),
                _ => 1,
            };
            lighting::register(
                (id, instance),
                topology.as_ref(),
                count,
                info.and_then(topology::serial),
            );
            let result = stream(&dev, &quit, (id, instance), topology.as_ref());
            state().surfaces.remove(&(id, instance));
            if result.is_err() {
                dev.release()
            }
            let mut s = state();
            if let Some(t) = topology {
                s.keyboards.retain(|d| d.device != t.device);
                s.native.retain(|d| d.device != t.device);
            }
            if result.is_ok() {
                s.diagnostics.close((id, instance), false);
            }
            if let Some(n) = s.outputs.get_mut(id) {
                *n -= 1;
                if *n == 0 {
                    s.outputs.remove(id);
                    if id == "lamp" {
                        s.cells.clear()
                    }
                }
            }
            result
        })();
        if let Err(e) = result {
            let mut s = state();
            s.diagnostics.close((id, instance), true);
            s.failures += 1;
            s.errors.insert(id, e.to_string());
        }
    };
    let handle = builder.spawn(run).expect("spawn USB output worker");
    Worker {
        usb,
        stop,
        handle,
        choices,
    }
}
// Check hotplug without opening every HID collection during RGB streaming.
#[cfg(windows)]
fn input_handles() -> Option<Vec<usize>> {
    use win::Win32::UI::Input::{GetRawInputDeviceList, RAWINPUTDEVICELIST};
    let size = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut count = 0;
    // The device count can change between calls. Fall back to discovery on error.
    if unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &mut count, size) } != 0 {
        return None;
    }
    let mut list = Vec::<RAWINPUTDEVICELIST>::with_capacity(count as usize);
    let read = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut count, size) };
    if read as usize > list.capacity() || read == u32::MAX {
        return None;
    }
    // Windows initialized exactly the returned number of entries.
    unsafe {
        list.set_len(read as usize);
    }
    let mut handles: Vec<_> = list.iter().map(|d| d.hDevice as usize).collect();
    handles.sort_unstable();
    Some(handles)
}

pub fn run() {
    let mut idle = idle::Settings::default();
    #[cfg(target_os = "macos")]
    let watcher = hotplug::Watch::start();
    #[cfg(target_os = "macos")]
    let mut scan_policy = hotplug::ScanPolicy::default();
    #[cfg(target_os = "macos")]
    let mut snapshot: Option<Arc<HidApi>> = None;
    #[cfg(windows)]
    let mut snapshot: Option<(Vec<usize>, Arc<HidApi>, Instant)> = None;
    let mut workers = HashMap::<CString, Worker>::new();
    let mut config = Value::Null;
    let mut retry = HashMap::<CString, Instant>::new();
    while !state().stopping {
        idle.poll();
        let next = output::CONFIG.lock().unwrap().clone();
        if config != next {
            config = next;
            retry.clear();
            state().errors.clear();
        }
        state().configure_lamps(&config);
        let maintenance = rgb_hub::keyboards::firmware_target();
        if maintenance.is_none() {
            state().firmware_released = None;
        }
        lighting::refresh(&config);
        let mut seen = HashSet::new();
        let mut detected = HashSet::new();
        let suspended = state().suspended;
        #[cfg(windows)]
        if suspended {
            snapshot = None;
        }
        #[cfg(target_os = "macos")]
        if suspended {
            snapshot = None;
        }
        if !suspended {
            #[cfg(windows)]
            let handles = input_handles();
            #[cfg(windows)]
            let cached = snapshot
                .as_ref()
                .filter(|(old, _, time)| {
                    Some(old) == handles.as_ref() && time.elapsed() < Duration::from_secs(300)
                })
                .map(|(_, api, _)| api.clone());
            #[cfg(target_os = "macos")]
            let (watching, generation) = watcher.as_ref().map_or((false, 0), |w| w.state());
            #[cfg(target_os = "macos")]
            let resumes = state().resumes;
            #[cfg(target_os = "macos")]
            let cached = snapshot
                .as_ref()
                .filter(|_| {
                    !scan_policy.needs_scan(watching, generation, resumes, Instant::now())
                })
                .cloned();
            #[cfg(not(any(windows, target_os = "macos")))]
            let cached: Option<Arc<HidApi>> = None;
            let api = if let Some(api) = cached {
                api
            } else {
                let Ok(api) = rgb_hub::scan_hid() else {
                    wait(1500);
                    continue;
                };
                // Share the scanner snapshot instead of rescanning USB for each retry.
                let api = Arc::new(api);
                #[cfg(target_os = "macos")]
                {
                    scan_policy.record(generation, resumes, Instant::now());
                    snapshot = Some(api.clone());
                }
                #[cfg(windows)]
                {
                    snapshot = handles.map(|h| (h, api.clone(), Instant::now()));
                }
                api
            };
            // X77 ANSI and the X51 share 258A:0016 and 87 lamps. Only
            // the X51 release exposes the separate Fn collection.
            let x51_input = api.device_list().any(|d|
                (d.vendor_id(),d.product_id(),d.usage_page(),d.usage())==(0x258a,0x0016,0xff51,1));
            for info in api.device_list() {
                let usb=(info.vendor_id(),info.product_id());
                if maintenance == Some(usb) {
                    continue;
                }
                let mut candidates = identify(
                    info.vendor_id(),
                    info.product_id(),
                    info.interface_number(),
                    info.usage_page(),
                    info.usage(),
                );
                for k in &mut candidates {
                    if usb == (0x258a, 0x0016) && *k == Protocol::Lamp(LampProfile::SmkX51) && !x51_input {
                        *k=Protocol::Lamp(LampProfile::Smk);
                    }
                    detected.insert(k.id());
                    if let Protocol::Peripheral("sense" | "ds4", bt) = k {
                        *bt = matches!(info.bus_type(), hidapi::BusType::Bluetooth);
                    }
                }
                let choices: Vec<_> = candidates
                    .into_iter()
                    .filter(|k| enabled(&config, k.id()))
                    .collect();
                if choices.is_empty() {
                    continue;
                };
                let path = info.path().to_owned();
                seen.insert(path.clone());
                if let Some(w) = workers.get(&path) {
                    if w.choices != choices {
                        w.stop.store(true, Ordering::Relaxed)
                    }
                    continue;
                }
                if retry
                    .get(&path)
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(5))
                {
                    continue;
                }
                workers.insert(path.clone(), worker(api.clone(), path, choices,usb));
            }
        }
        state().detected = detected;
        workers.retain(|path, w| {
            if !seen.contains(path) {
                w.stop.store(true, Ordering::Relaxed)
            }
            if w.handle.is_finished() {
                if !w.stop.load(Ordering::Relaxed) {
                    retry.insert(path.clone(), Instant::now());
                }
                false
            } else {
                true
            }
        });
        retry.retain(|p, _| seen.contains(p));
        state().firmware_released = maintenance.filter(|usb|!workers.values().any(|w|w.usb==*usb));
        wait(900)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn xtd_only_uses_the_talkfx_collection() {
        let xtd = |interface, page, usage| identify(0x1e7d, 0x2e22, interface, page, usage);
        assert_eq!(xtd(0, 0x0b, 0), [Protocol::Kone(kone::Model::Xtd)]);
        for (interface, page, usage) in [(0, 1, 2), (0, 0x0c, 1), (0, 0x0a, 0), (1, 1, 6)] {
            assert!(xtd(interface, page, usage).is_empty());
        }
    }

    #[test]
    fn allowlist() {
        #[cfg(target_os = "macos")]
        {
            assert!(identify(0x0cf2, 0x5130, 0, 0xff5a, 1).is_empty());
            assert!(identify(0x1770, 0xff00, 0, 0, 0).is_empty());
        }
        assert_eq!(identify(0x046d, 0xc336, 1, 0xff43, 0x602), [Protocol::G213]);
        assert!(identify(0x046d, 0xc336, 1, 1, 6).is_empty());
        assert!(identify(0x1532, 0xffff, 2, 1, 2).is_empty());
        assert!(identify(0x31e3, 0x131f, 2, 0x1337, 1).is_empty());
        assert_eq!(
            identify(0x31e3, 0x1312, 2, 0x1337, 1),
            [Protocol::Wooting(false)]
        );
        assert!(identify(0x1234, 0x4321, 0, 1, 6).is_empty());
    }
    #[test]
    fn mapping() {
        for i in 0..132 {
            let _ = sample(&BLACK, i % 22, i / 22);
        }
        for n in [5, 8, 10] {
            for k in 0..n {
                assert_eq!(zone(&[[200, 70, 30]; 132], k, n), [200, 70, 30])
            }
        }
        assert_eq!(hsv([255, 0, 0]), [0, 255, 255]);
        assert_eq!(hsv([0, 255, 0]), [85, 255, 255]);
        assert_eq!(hsv([0, 0, 0]), [0, 0, 0]);
        assert_eq!(position(224, 64), 131);
        assert!(layouts::FPS.iter().all(|&x| x == 255 || x < 106));
        assert!(layouts::XPG.iter().all(|&x| x == 255 || x < 126));
    }
    #[test]
    fn razer_crc() {
        let p = razer(63, 15, 2, 12, &[0, 0, 8]);
        assert_eq!(p[89], 12 ^ 15 ^ 2 ^ 8);
        assert_eq!(p[11], 8);
        assert_eq!(p[90], 0)
    }
}

#[cfg(test)]
mod wire_tests {
    use super::*;
    #[test]
    fn lamp_locks_track_toggles_on_static_and_native_frames() {
        let dev = Device {
            d: Fake::default(), commit: None, revision: 0,
            kind: Protocol::Lamp(LampProfile::SmkX51),
            map: CELLS.to_vec(), restore: vec![], interval: 20,
            locks: LockLamps::TKL,
        };
        let grid = [[0, 0, 90]; 132];
        let mut history = X51History::default();
        let now = Instant::now();
        for (active, lit) in [
            ([false, false], &[][..]),
            ([true, false], &[50][..]),
            ([true, true], &[50, 14][..]),
            ([false, true], &[14][..]),
            ([false, false], &[][..]),
        ] {
            let mut native = None;
            dev.overlay_locks(&grid, &mut native, active);
            assert!(dev.write_x51(&grid, native.as_deref(), &mut history, now).unwrap());
            for (i, color) in history.last.unwrap().iter().enumerate() {
                let on = lit.contains(&i);
                assert_eq!(*color, if on { [90, 0, 0] } else { [0, 0, 90] });
            }
        }
        let mut native = Some(vec![[60, 0, 0]; 87]);
        dev.overlay_locks(&grid, &mut native, [true, false]);
        assert_eq!(native.unwrap()[50], [0, 60, 60]);
        let mut off = Some(vec![[0; 3]; 87]);
        dev.overlay_locks(&grid, &mut off, [true, true]);
        assert_eq!(off.unwrap(), vec![[0; 3]; 87]);
    }
    #[test]
    fn lamp_locks_use_hid_bindings_even_for_shared_coordinates() {
        let mut locks = LockLamps::default();
        locks.bind(0, 0x47);
        locks.bind(1, 0x04);
        locks.bind(2, 0x39);
        let dev = Device {
            d: Fake::default(),
            commit: None,
            revision: 0,
            kind: Protocol::Lamp(LampProfile::Standard),
            map: vec![1; 3],
            restore: vec![],
            interval: 16,
            locks,
        };
        let grid = [[0, 80, 0]; 132];
        let mut colors = None;
        dev.overlay_locks(&grid, &mut colors, [true, false]);
        assert_eq!(colors.unwrap(), [[0, 80, 0], [0, 80, 0], [80, 0, 0]]);
        let mut colors = None;
        dev.overlay_locks(&grid, &mut colors, [false, true]);
        assert_eq!(colors.unwrap(), [[80, 0, 0], [0, 80, 0], [0, 80, 0]]);
    }
    #[test]
    fn canvas_colors_reach_mouse_strip_and_zones_without_grid_resampling() {
        let colors = [[7, 8, 9], [0, 0, 0], [10, 11, 12]];
        for kind in [
            Protocol::Kone(kone::Model::Xtd),
            Protocol::Peripheral("aura", false),
            Protocol::Corsair(0x1b3d),
        ] {
            let dev = Device {
                locks: LockLamps::default(),
                d: Fake::default(),
                commit: None,
                revision: 0,
                kind,
                map: vec![],
                restore: vec![],
                interval: 0,
            };
            let n = if matches!(kind, Protocol::Kone(_)) {
                1
            } else {
                3
            };
            dev.write_colors(&[[255; 3]; 132], Some(&colors[..n]))
                .unwrap();
            let packets = dev.d.0.borrow();
            let off = if n == 1 { 10 } else { 5 };
            assert_eq!(
                &packets[0][off..off + 3 * n],
                colors[..n].as_flattened(),
                "{kind:?}"
            );
        }
    }
    #[test]
    fn v2_distinguishes_top_row_and_numpad_in_hid_packets() {
        let dev = Device {
            locks: LockLamps::default(),
            d: Fake::default(),
            commit: Some(Fake::default()),
            revision: 0,
            kind: Protocol::Logitech(0xc331),
            map: vec![],
            restore: vec![],
            interval: 16,
        };
        let sites = dev.sites();
        assert_eq!(sites.len(), 104);
        assert_eq!(sites[17], (30, 24));
        assert_eq!(sites[98], (89, 106));
        let mut colors = vec![[0; 3]; 104];
        colors[17] = [0, 0, 255];
        colors[98] = [255, 0, 0];
        dev.write_colors(&BLACK, Some(&colors)).unwrap();
        let packets = dev.d.0.borrow();
        assert_eq!(&packets[1][20..24], &[30, 0, 0, 255]);
        assert_eq!(&packets[7][8..12], &[89, 255, 0, 0]);
        assert_eq!(&packets[7][12..16], &[90, 0, 0, 0]);
    }

    #[test]
    fn v2_lamp_does_not_merge_shared_positions_or_replace_black() {
        let dev = Device {
            locks: LockLamps::default(),
            d: Fake::default(),
            commit: None,
            revision: 0,
            kind: Protocol::Lamp(LampProfile::Standard),
            map: vec![106; 512],
            restore: vec![],
            interval: 16,
        };
        let mut colors = vec![[0; 3]; 512];
        colors[511] = [4, 5, 6];
        dev.write_colors(&[[255; 3]; 132], Some(&colors)).unwrap();
        let packets = dev.d.0.borrow();
        assert_eq!(packets.len(), 64);
        assert_eq!(&packets[63][43..50], &[0, 0, 0, 255, 4, 5, 6]);
    }
    use std::cell::RefCell;
    #[derive(Default)]
    struct Fake(RefCell<Vec<Vec<u8>>>);
    impl Transport for Fake {
        fn write(&self, b: &[u8]) -> Result<usize> {
            self.0.borrow_mut().push(b.to_vec());
            Ok(b.len())
        }
        fn send_feature_report(&self, b: &[u8]) -> Result<()> {
            self.write(b)?;
            Ok(())
        }
        fn get_feature_report(&self, _: &mut [u8]) -> Result<usize> {
            Err("unexpected descriptor query".into())
        }
        fn read_timeout(&self, b: &mut [u8], _: i32) -> Result<usize> {
            let reports = self.0.borrow();
            let last = reports.last().unwrap();
            b[..last.len() - 1].copy_from_slice(&last[1..]);
            Ok(last.len() - 1)
        }
    }
    #[test]
    fn x51_firmware_mode_uses_lamparray_control() {
        let dev = Device {
            locks: LockLamps::TKL,
            d: Fake::default(), commit: None, revision: 0,
            kind: Protocol::Lamp(LampProfile::SmkX51),
            map: CELLS.to_vec(), restore: vec![], interval: 20,
        };
        dev.lamp_control(true).unwrap();
        dev.activate().unwrap();
        let packets = dev.d.0.take();
        assert_eq!(&packets[0][..2], &[13, 1]);
        assert_eq!(&packets[1][..2], &[13, 0]);
    }
    #[test]
    fn x51_delta_preserves_indices_black_and_final_commit() {
        let dev = Device {
            locks: LockLamps::default(),
            d: Fake::default(),
            commit: None,
            revision: 0,
            kind: Protocol::Lamp(LampProfile::SmkX51),
            map: CELLS.to_vec(),
            restore: vec![],
            interval: 20,
        };
        let mut history = X51History::default();
        let now = Instant::now();
        let mut colors = [[1, 2, 3]; 87];
        colors[4] = [9, 8, 7];
        dev.write_x51(&BLACK, Some(&colors), &mut history, now)
            .unwrap();
        assert_eq!(dev.d.0.take().len(), 11);
        for i in [0, 3, 10, 11, 12, 29, 48, 85, 86] {
            colors[i] = [0; 3];
        }
        dev.write_x51(&BLACK, Some(&colors), &mut history, now)
            .unwrap();
        let packets = dev.d.0.take();
        assert_eq!(packets.len(), 2);
        assert_eq!(&packets[0][..7], &[11, 8, 0, 0, 0, 3, 0]);
        assert_eq!(&packets[1][..5], &[11, 1, 1, 86, 0]);
        assert_eq!(&packets[1][19..23], &[0, 0, 0, 255]);
        dev.write_x51(
            &BLACK,
            Some(&colors),
            &mut history,
            now + Duration::from_secs(2),
        )
        .unwrap();
        assert_eq!(dev.d.0.take().len(), 11);
        let mut grid = BLACK;
        grid[CELLS[4]] = [9, 8, 7];
        dev.write_x51(&grid, None, &mut history, now + Duration::from_secs(4))
            .unwrap();
        dev.d.0.take();
        grid[CELLS[77]] = [4, 5, 6];
        dev.write_x51(&grid, None, &mut history, now + Duration::from_secs(4))
            .unwrap();
        let packets = dev.d.0.take();
        assert_eq!(packets.len(), 1);
        assert_eq!(&packets[0][..5], &[11, 1, 1, 77, 0]);
        assert_eq!(&packets[0][19..23], &[4, 5, 6, 255]);
    }

    #[test]
    fn x51_replays_full_frame_after_interruption() {
        struct Flaky(Fake);
        impl Transport for Flaky {
            fn send_feature_report(&self, b: &[u8]) -> Result<()> {
                self.0.write(b)?;
                if self.0 .0.borrow().len() == 2 {
                    return Err("interrupted".into());
                }
                Ok(())
            }
            fn write(&self, _: &[u8]) -> Result<usize> {
                unreachable!()
            }
            fn read_timeout(&self, _: &mut [u8], _: i32) -> Result<usize> {
                unreachable!()
            }
            fn get_feature_report(&self, _: &mut [u8]) -> Result<usize> {
                unreachable!()
            }
        }
        let dev = Device {
            locks: LockLamps::default(),
            d: Flaky(Fake::default()),
            commit: None,
            revision: 0,
            kind: Protocol::Lamp(LampProfile::SmkX51),
            map: (0..9).collect(),
            restore: vec![],
            interval: 20,
        };
        dev.frame(&[[1, 2, 3]; 132]).unwrap();
        let log = dev.d.0 .0.into_inner();
        assert_eq!(log.len(), 5);
        assert_eq!(log[2], [13, 0]);
        assert_eq!(log[0], log[3]);
        assert_eq!(log[1], log[4]);
    }
    #[test]
    fn x51_uniform_frame_is_one_range() {
        let p = render(Protocol::Lamp(LampProfile::SmkX51), 87, 0);
        assert_eq!(p, vec![vec![12, 1, 0, 0, 86, 0, 255, 128, 0, 255]]);
    }
    #[test]
    fn smk_zero_x51_maps_left_gui_after_arrows() {
        struct Zero;
        impl Transport for Zero {
            fn get_feature_report(&self, b: &mut [u8]) -> Result<usize> {
                assert_eq!(b[0], 8);
                // Array attributes captured on 258A:001A.
                b.copy_from_slice(&[
                    8, 87, 0, 0x60, 0xcc, 5, 0, 0xc0, 0xd4, 1, 0, 0x20, 0x4e, 0, 0,
                    1, 0, 0, 0, 0x20, 0x4e, 0, 0,
                ]);
                Ok(b.len())
            }
            fn write(&self, _: &[u8]) -> Result<usize> { unreachable!() }
            fn send_feature_report(&self, _: &[u8]) -> Result<()> { unreachable!() }
            fn read_timeout(&self, _: &mut [u8], _: i32) -> Result<usize> { unreachable!() }
        }
        let kind = identify(0x258a, 0x001a, 1, 0x59, 1)[0];
        let dev = Device::open(Zero, kind).unwrap();
        assert_eq!(&dev.map[..77], &CELLS[..77]);
        assert_eq!(&dev.map[77..86], &CELLS[78..]);
        assert_eq!(dev.map[86], CELLS[77]);
        assert_eq!(rgb_hub::keyboards::detected_model(0x258a, 0x001a, "hid", 87), Some("tkl"));
    }

    #[test]
    #[ignore = "read-only check of the attached SMK APAYADO K61 attributes"]
    fn k61_detect_read_only() {
        let api = HidApi::new().unwrap();
        let info = api.device_list().find(|d| {
            (d.vendor_id(), d.product_id(), d.usage_page(), d.usage()) == (0x258a, 0x013b, 0x59, 1)
                && d.product_string() == Some("SMK APAYADO K61")
        }).unwrap();
        let kind = identify(0x258a, 0x013b, info.interface_number(), 0x59, 1)[0];
        let dev = Device::open(info.open_device(&api).unwrap(), kind).unwrap();
        assert_eq!(dev.map.len(), 61);
        assert_eq!(dev.locks.caps, Some(28));
        let topology = dev.topology(info).unwrap();
        assert_eq!(topology.model.as_deref(), Some("mini:smk-apayado-k61"));
    }

    #[test]
    fn smk_apayado_k61() {
        assert_eq!(
            identify(0x258a, 0x013b, 1, 0x59, 1),
            [Protocol::Lamp(LampProfile::Smk), Protocol::Lamp(LampProfile::Standard)]
        );
        assert!(identify(0x258a, 0x013b, 0, 1, 6).is_empty());
        let model = |driver, n| rgb_hub::keyboards::detected_model(0x258a, 0x013b, driver, n);
        assert_eq!(model("smk", 61), Some("mini:smk-apayado-k61"));
        assert_eq!(model("smk", 68), None);
        assert_eq!(model("hid", 61), None);
    }

    #[test]
    fn lamp_report_ids() {
        for (vid, pid, id) in [(0x258a, 0x0016, 11), (0x258a, 0x001a, 11), (0x258a,0x002a,11),
            (0x258a,0x001f,11), (0x258a,0x013b,11), (0x05ac,0x024f,11), (0xcafe, 0x4010, 4), (1, 2, 4)] {
            let kind = identify(vid, pid, 1, 0x59, 1)[0];
            let dev = Device {
                locks: LockLamps::default(),
                d: Fake::default(),
                commit: None,
                revision: 0,
                kind,
                map: CELLS.to_vec(),
                restore: vec![],
                interval: 20,
            };
            let mut grid = [[0; 3]; 132];
            grid[CELLS[0]] = [1, 2, 3];
            dev.frame(&grid).unwrap();
            let packets = dev.d.0.into_inner();
            assert_eq!(packets.len(), 11);
            assert!(packets.iter().all(|p| p[0] == id));
            assert_eq!(packets[10][1..3], [7, 1]);
        }
    }

    #[test]
    #[ignore = "read-only check of the attached SMK X51 attributes"]
    fn x51_detect_read_only() {
        let api = HidApi::new().unwrap();
        let info = api
            .device_list()
            .find(|d| {
                d.vendor_id() == 0x258a
                    && d.product_id() == 0x16
                    && d.usage_page() == 0x59
                    && d.usage() == 1
            })
            .unwrap();
        let protocol = identify(
            info.vendor_id(),
            info.product_id(),
            info.interface_number(),
            info.usage_page(),
            info.usage(),
        );
        assert_eq!(protocol, [Protocol::Lamp(LampProfile::SmkX51)]);
        let mut attributes = [0u8; 23];
        attributes[0] = LampProfile::SmkX51.report(1);
        assert_eq!(
            info.open_device(&api)
                .unwrap()
                .get_feature_report(&mut attributes)
                .unwrap(),
            23
        );
        let n = u16::from_le_bytes([attributes[1], attributes[2]]) as usize;
        let model = rgb_hub::keyboards::detected_model(
            info.vendor_id(),
            info.product_id(),
            protocol[0].id(),
            n,
        );
        println!(
            "Detected {model:?}, {n} lamps, {} x {} um",
            word(&attributes[3..]),
            word(&attributes[7..])
        );
        assert_eq!(model, Some("tkl:smk-x51"));
    }

    #[test]
    #[ignore = "requires a connected SMK X51"]
    fn live_x51() {
        let api = HidApi::new().unwrap();
        let info = api
            .device_list()
            .find(|i| {
                i.vendor_id() == 0x258a
                    && i.product_id() == 0x16
                    && i.usage_page() == 0x59
                    && i.usage() == 1
            })
            .unwrap();
        let kind = identify(0x258a, 0x16, 1, 0x59, 1)[0];
        let dev = Device::open(info.open_device(&api).unwrap(), kind).unwrap();
        assert_eq!(dev.map, CELLS);
        dev.activate().unwrap();
        let result = (0..1500).try_for_each(|i| {
            let mut grid = [[0, 32, 64 + (i % 120) as u8]; 132];
            if i % 10 == 0 {
                grid[CELLS[0]] = [0; 3];
            }
            let r = dev.frame(&grid).map_err(|e| format!("frame {i}: {e}"));
            wait(dev.interval);
            r
        });
        dev.release();
        result.unwrap();
    }

    fn render(kind: Protocol, n: usize, revision: u8) -> Vec<Vec<u8>> {
        let dev = Device {
            locks: LockLamps::default(),
            d: Fake::default(),
            commit: Some(Fake::default()),
            revision,
            kind,
            map: (0..n).map(|i| i % 132).collect(),
            restore: vec![],
            interval: 0,
        };
        dev.frame(&[[255, 128, 0]; 132]).unwrap();
        dev.d.0.into_inner()
    }
    #[test]
    fn accessory_reports() {
        for (id, lengths) in [
            ("sense", vec![48]),
            ("ds4", vec![32]),
            ("a1", vec![65; 3]),
            ("g933", vec![20; 2]),
            ("arctis", vec![37; 12]),
            ("node", vec![65; 5]),
            ("nzxt", vec![64; 3]),
            ("uni", vec![11, 194, 11]),
            ("aura", vec![65]),
            ("viper", vec![91, 91]),
            ("mp750", vec![65]),
            ("g203", vec![20, 20]),
            ("qck", vec![525, 65]),
        ] {
            let reports = render(Protocol::Peripheral(id, false), 0, 0);
            assert_eq!(
                reports.iter().map(Vec::len).collect::<Vec<_>>(),
                lengths,
                "{id}"
            );
        }
    }
    #[test]
    fn xtd_averages_only_the_three_rightmost_columns() {
        let mut grid = [[255, 0, 0]; 132];
        for k in CELLS {
            grid[k] = match k % 22 {
                15 => [0, 130, 0],
                16 => [0, 0, 130],
                17 => [0, 130, 130],
                _ => [255, 0, 0],
            };
        }
        let d = Fake::default();
        kone::Model::Xtd.send(&d, &grid, None).unwrap();
        // Four, five and four keys respectively; both TalkFX colors match.
        assert_eq!(&d.0.borrow()[0][10..], &[0, 80, 90, 0, 80, 90]);
    }

    #[test]
    fn kone_reports() {
        use kone::Model::*;
        for (model, len, offset) in [
            (Xtd, 16, 10),
            (Aimo, 46, 2),
            (Pro, 11, 2),
            (Pure, 11, 2),
            (Air, 65, 10),
            (Xp, 122, 2),
        ] {
            let packets = render(Protocol::Kone(model), 0, 0);
            assert_eq!(packets.len(), 1);
            assert_eq!(packets[0].len(), len);
            assert_eq!(&packets[0][offset..offset + 3], &[255, 128, 0]);
        }
    }
    #[test]
    fn hardware_reports() {
        use Protocol::*;
        for (kind, len, count) in [
            (Asus, 64, 11),
            (G213, 20, 5),
            (Logitech(0xc331), 64, 8),
            (Apex(false), 33, 1),
            (Apex(true), 65, 1),
            (Wooting(false), 257, 1),
            (Wooting(true), 2046, 1),
            (Msi, 8, 7),
            (Alloy, 264, 3),
            (Summoner, 265, 2),
            (Ducky(false), 65, 10),
            (Ducky(true), 65, 10),
            (Corsair(0x1b3d), 65, 1),
            (Corsair(0x1b17), 65, 12),
            (Corsair(0x1b33), 65, 12),
            (Corsair(0x1b49), 65, 12),
            (Corsair(0x1b11), 65, 12),
            (Corsair(0x1b2d), 65, 12),
            (
                Razer {
                    extended: true,
                    tx: 31,
                    mode: 63,
                },
                91,
                7,
            ),
            (
                Razer {
                    extended: false,
                    tx: 255,
                    mode: 255,
                },
                91,
                7,
            ),
        ] {
            let reports = render(kind, 0, 0);
            assert_eq!(reports.len(), count, "{kind:?}");
            assert!(reports.iter().all(|p| p.len() == len), "{kind:?}");
        }
        assert_eq!(&render(Acer, 4, 0)[3][9..], &[8, 0]);
        assert_eq!(
            &render(Wooting(false), 0, 0)[0][..6],
            &[0, 208, 218, 11, 0, 252]
        );
        assert_eq!(&render(G213, 0, 0)[4][4..10], &[5, 1, 255, 128, 0, 2]);
        assert_eq!(
            &render(Corsair(0x1b49), 0, 0)[11][..6],
            &[0, 7, 40, 3, 3, 2]
        );
        assert_eq!(
            &render(Logitech(0xc331), 0, 0)[0][8..12],
            &[41, 255, 128, 0]
        );
    }
    #[test]
    fn partial_packets_and_large_arrays() {
        let p = render(Protocol::Lamp(LampProfile::Standard), 257, 0);
        assert_eq!(p.len(), 33);
        assert_eq!(&p[32][..5], &[4, 1, 1, 0, 1]);
        assert!(p[..32].iter().all(|v| v[2] == 0));
        let p = render(Protocol::Vial, 19, 0);
        assert_eq!(&p[2][..6], &[0, 7, 66, 18, 0, 1]);
        for rev in [9, 11, 12, 13, 14] {
            let p = render(Protocol::Qmk, 17, rev);
            assert_eq!(p.len(), 2);
            assert_eq!(
                &p[1][..4],
                if rev < 13 {
                    &[0, 9, 15, 2]
                } else {
                    &[0, 9, 2, 15]
                }
            );
        }
    }
    #[test]
    fn all_outputs_default_enabled() {
        for family in rgb_hub::keyboards::FAMILIES {
            assert!(enabled(&Value::Null, family.id));
            assert!(!enabled(&json!({(family.id):false}), family.id));
        }
    }
}
