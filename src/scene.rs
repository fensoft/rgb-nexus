//! Native output contract. The legacy image is for game/zone adapters, never a
//! lookup table for an individually addressed frame.
use crate::{Frame, CELLS};
use serde::{Deserialize, Serialize};
use std::io::{self, ErrorKind, Read, Write};
pub const MAX_DEVICES: usize = 32;
pub const MAX_LEDS: usize = 512;
pub const PAD: [usize; 17] = [
    40, 41, 42, 43, 62, 63, 64, 65, 84, 85, 86, 106, 107, 108, 109, 128, 130,
];
pub const PAD_HID: [u8; 17] = [
    83, 84, 85, 86, 95, 96, 97, 87, 92, 93, 94, 89, 90, 91, 88, 98, 99,
];

pub fn key_at(cell: usize) -> Option<usize> {
    CELLS
        .iter()
        .chain(&PAD)
        .chain(&[90])
        .position(|&n| n == cell)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Topology {
    /// Fresh per attachment, unlike the optional persistent hardware fingerprint.
    pub device: u64,
    pub revision: u64,
    pub stable: Option<String>,
    pub name: String,
    pub model: Option<String>,
    /// (driver address, placement hint on the 22x6 reference keyboard).
    /// A shared placement never collapses two addresses.
    pub leds: Vec<(u16, u8)>,
    pub zones: usize,
}
impl Topology {
    pub fn valid(&self) -> bool {
        self.device != 0
            && self.name.len() <= 160
            && self.stable.as_ref().is_none_or(|s| s.len() <= 64)
            && ((self.leds.is_empty() && (1..=16).contains(&self.zones))
                || (self.zones == 0
                    && (1..=MAX_LEDS).contains(&self.leds.len())
                    && self.leds.iter().all(|&(_, c)| c < 132)))
    }
    pub fn accepts(&self, frame: &DeviceFrame) -> bool {
        self.device == frame.device
            && self.revision == frame.revision
            && frame.colors.len() == self.leds.len()
            && frame.valid()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFrame {
    pub device: u64,
    pub revision: u64,
    pub colors: Vec<[u8; 3]>,
    /// Index in the validated address list, never a raw USB command.
    pub probe: Option<usize>,
}
impl DeviceFrame {
    fn valid(&self) -> bool {
        self.device != 0
            && (1..=MAX_LEDS).contains(&self.colors.len())
            && self.probe.is_none_or(|i| i < self.colors.len())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub legacy: Frame,
    pub devices: Vec<DeviceFrame>,
}
fn invalid() -> io::Error {
    ErrorKind::InvalidData.into()
}
fn read<const N: usize>(r: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    r.read_exact(&mut bytes)?;
    Ok(bytes)
}
impl Batch {
    pub fn valid(&self) -> bool {
        self.devices.len() <= MAX_DEVICES
            && self.devices.iter().filter(|v| v.probe.is_some()).count() <= 1
            && self
                .devices
                .iter()
                .enumerate()
                .all(|(i, f)| f.valid() && !self.devices[..i].iter().any(|a| a.device == f.device))
    }
    pub fn write_to(&self, w: &mut impl Write) -> io::Result<()> {
        if !self.valid() {
            return Err(invalid());
        }
        let mut bytes = Vec::with_capacity(
            266 + self
                .devices
                .iter()
                .map(|d| 20 + d.colors.len() * 3)
                .sum::<usize>(),
        );
        bytes.extend(b"RGB2");
        bytes.push(self.devices.len() as u8);
        bytes.extend(self.legacy.as_flattened());
        for d in &self.devices {
            bytes.extend(d.device.to_le_bytes());
            bytes.extend(d.revision.to_le_bytes());
            bytes.extend((d.colors.len() as u16).to_le_bytes());
            bytes.extend(d.probe.map_or(u16::MAX, |p| p as u16).to_le_bytes());
            bytes.extend(d.colors.as_flattened());
        }
        w.write_all(&bytes)
    }
    pub fn read_from(r: &mut impl Read) -> io::Result<Self> {
        let header = read::<5>(r)?;
        if &header[..4] != b"RGB2" || header[4] as usize > MAX_DEVICES {
            return Err(invalid());
        }
        let mut batch = Self {
            legacy: [[0; 3]; 87],
            devices: Vec::with_capacity(header[4] as usize),
        };
        r.read_exact(batch.legacy.as_flattened_mut())?;
        for _ in 0..header[4] {
            let device = u64::from_le_bytes(read(r)?);
            let revision = u64::from_le_bytes(read(r)?);
            let n = u16::from_le_bytes(read(r)?) as usize;
            let probe = u16::from_le_bytes(read(r)?);
            if !(1..=MAX_LEDS).contains(&n) {
                return Err(invalid());
            }
            let mut colors = vec![[0; 3]; n];
            r.read_exact(colors.as_flattened_mut())?;
            batch.devices.push(DeviceFrame {
                device,
                revision,
                colors,
                probe: (probe != u16::MAX).then_some(probe as usize),
            });
        }
        if !batch.valid() {
            return Err(invalid());
        }
        Ok(batch)
    }
}
