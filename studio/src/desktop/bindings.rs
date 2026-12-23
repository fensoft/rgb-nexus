//! Per-attachment routes. Persistent mappings are local, not part of portable profiles.
use super::*;
use scene::{Batch, DeviceFrame, Topology};
use std::collections::{BTreeMap, HashSet};

#[test]
fn v2_ambiguous_units_never_share_or_auto_apply_calibration() {
    let mut rig = Rig::default();
    let a = Topology {
        device: 1,
        revision: 8,
        name: "test".into(),
        stable: Some("same".into()),
        model: None,
        zones: 0,
        leds: vec![(0, 24), (1, 106), (2, 90)],
    };
    let mut b = a.clone();
    b.device = 2;
    rig.update(vec![a.clone(), b.clone()]);
    rig.assign(1, 17, 1).unwrap();
    rig.assign(2, 17, 2).unwrap();
    assert_ne!(rig.boards[0].slot, rig.boards[1].slot);
    rig.status(&mut Value::Null);
    assert_eq!(rig.boards[0].keys[1], Some(17));
    rig.update(vec![]);
    rig.update(vec![b]);
    assert!(!rig.boards[0].persistent);
    assert_eq!(rig.boards[0].keys[0], Some(17));
    assert!(rig.recall(2));
    assert_eq!(rig.boards[0].keys[1], Some(17));
    assert!(rig.recall(2));
    assert_eq!(rig.boards[0].keys[2], Some(17));
}

#[test]
fn v2_stable_mapping_survives_attach_but_not_revision_change() {
    let mut rig = Rig::default();
    let mut t = Topology {
        device: 1,
        revision: 8,
        name: "test".into(),
        stable: Some("unique".into()),
        model: None,
        zones: 0,
        leds: vec![(0, 24), (1, 106)],
    };
    rig.update(vec![t.clone()]);
    rig.assign(1, 17, 1).unwrap();
    t.device = 2;
    rig.update(vec![t.clone()]);
    assert_eq!(rig.boards[0].keys[1], Some(17));
    t.revision = 9;
    rig.update(vec![t.clone()]);
    assert_eq!(rig.boards[0].keys[0], Some(17));
    rig.assign(2, 17, 1).unwrap();
    rig.reset(2).unwrap();
    assert_eq!(rig.boards[0].keys[0], Some(17));
    assert!(rig.assign(2, 17, 2).is_err());
}

#[derive(Clone)]
pub(super) struct Board {
    pub t: Topology,
    pub keys: Vec<Option<usize>>,
    pub persistent: bool,
    pub slot: String,
}
impl Board {
    fn family(t: &Topology) -> String {
        format!(
            "{}-{:016x}",
            t.stable.as_deref().unwrap_or("manual"),
            t.revision
        )
    }
    fn defaults(t: &Topology) -> Vec<Option<usize>> {
        let mut used = HashSet::new();
        t.leds
            .iter()
            .map(|&(_, c)| scene::key_at(c as usize).filter(|k| used.insert(*k)))
            .collect()
    }
    fn restore(&mut self, keys: &[Option<usize>]) -> bool {
        let mut used = HashSet::new();
        if keys.len() != self.t.leds.len()
            || !keys.iter().flatten().all(|&k| k < 105 && used.insert(k))
        {
            return false;
        }
        self.keys.clone_from_slice(keys);
        true
    }
}
#[derive(Default)]
pub(super) struct Rig {
    pub boards: Arc<Vec<Board>>,
    pub probe: Option<(u64, usize, Instant)>,
    pub v2: bool,
    saved: BTreeMap<String, Vec<Option<usize>>>,
    file: Option<PathBuf>,
}
impl Rig {
    pub fn load() -> Self {
        let file = Profile::path().with_file_name("calibration.json");
        let saved = fs::read(&file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self {
            saved,
            file: Some(file),
            ..Self::default()
        }
    }
    pub fn update(&mut self, devices: Vec<Topology>) {
        if self.boards.iter().map(|b| &b.t).eq(&devices) {
            return;
        }
        let mut next = Vec::new();
        let mut changed = false;
        for t in &devices {
            let family = Board::family(t);
            // Remember duplicate serials across restarts. A lone returning board
            // must not silently inherit its twin's last calibration.
            let marker = format!("ambiguous:{family}");
            if t.stable.is_some() && devices.iter().filter(|d| d.stable == t.stable).count() > 1 {
                changed |= self.saved.insert(marker.clone(), Vec::new()).is_none();
            }
            let persistent = t.stable.is_some() && !self.saved.contains_key(&marker);
            let slot = if persistent {
                family
            } else {
                format!("{family}:{:016x}", t.device)
            };
            let mut board = Board {
                t: t.clone(),
                keys: Board::defaults(t),
                persistent,
                slot,
            };
            if let Some(previous) = self
                .boards
                .iter()
                .find(|b| b.t == *t && b.persistent == persistent)
            {
                board.keys.clone_from(&previous.keys);
                board.slot.clone_from(&previous.slot);
            } else if persistent {
                if let Some(keys) = self.saved.get(&board.slot) {
                    board.restore(keys);
                }
            }
            next.push(board);
        }
        if self
            .probe
            .is_some_and(|(id, _, _)| !next.iter().any(|b| b.t.device == id))
        {
            self.probe = None;
        }
        self.boards = Arc::new(next);
        if changed {
            if let Err(e) = Self::save(self.file.as_ref(), &self.saved) {
                eprintln!("Cannot persist duplicate keyboard marker: {e}");
            }
        }
    }
    pub fn status(&mut self, v: &mut Value) {
        self.v2 = v["effectsVersion"] == 2;
        if v.is_null() {
            self.probe = None;
            return;
        }
        let mut devices: Vec<Topology> = v
            .get_mut("keyboards")
            .filter(|a| self.v2 && a.as_array().is_some_and(|a| a.len() <= scene::MAX_DEVICES))
            .and_then(|a| serde_json::from_value(a.take()).ok())
            .unwrap_or_default();
        let mut ids = HashSet::new();
        devices.retain(|d| d.valid() && ids.insert(d.device));
        self.update(devices);
    }
    pub fn next_saved(&self, b: &Board) -> Option<(usize, String)> {
        let family = Board::family(&b.t);
        let slots: Vec<_> = self
            .saved
            .keys()
            .filter(|k| k.starts_with(&family))
            .enumerate()
            .filter(|(_, k)| {
                !self
                    .boards
                    .iter()
                    .any(|other| other.t.device != b.t.device && &other.slot == *k)
            })
            .collect();
        let index = slots
            .iter()
            .position(|(_, k)| *k == &b.slot)
            .map_or(0, |i| i + 1);
        slots
            .get(index)
            .or_else(|| slots.first())
            .map(|(i, k)| (i + 1, (*k).clone()))
    }
    pub fn recall(&mut self, device: u64) -> bool {
        let Some((_, slot)) = self
            .boards
            .iter()
            .find(|b| b.t.device == device)
            .and_then(|b| self.next_saved(b))
        else {
            return false;
        };
        let Some(b) = Arc::make_mut(&mut self.boards)
            .iter_mut()
            .find(|b| b.t.device == device)
        else {
            return false;
        };
        if b.restore(&self.saved[&slot]) {
            b.slot = slot;
            true
        } else {
            false
        }
    }
    pub fn assign(&mut self, device: u64, key: usize, index: usize) -> std::io::Result<()> {
        self.change(device, Some((key, index)))
    }
    pub fn reset(&mut self, device: u64) -> std::io::Result<()> {
        self.change(device, None)
    }
    fn change(&mut self, device: u64, assignment: Option<(usize, usize)>) -> std::io::Result<()> {
        let mut next = self.saved.clone();
        let board = Arc::make_mut(&mut self.boards)
            .iter_mut()
            .find(|b| b.t.device == device)
            .ok_or(std::io::ErrorKind::NotConnected)?;
        let mut keys = board.keys.clone();
        if let Some((key, index)) = assignment {
            if index >= keys.len() || key >= 105 {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            if let Some(old) = keys.iter().position(|k| *k == Some(key)) {
                keys.swap(old, index);
            }
            keys[index] = Some(key);
            next.insert(board.slot.clone(), keys.clone());
        } else {
            keys = Board::defaults(&board.t);
            next.remove(&board.slot);
        }
        Self::save(self.file.as_ref(), &next)?;
        board.keys = keys;
        self.saved = next;
        self.probe = None;
        Ok(())
    }
    fn save(
        file: Option<&PathBuf>,
        next: &BTreeMap<String, Vec<Option<usize>>>,
    ) -> std::io::Result<()> {
        if let Some(path) = file {
            fs::create_dir_all(path.parent().unwrap())?;
            let tmp = path.with_extension("tmp");
            fs::write(&tmp, serde_json::to_vec(&next)?)?;
            fs::rename(tmp, path)?;
        }
        Ok(())
    }
}

pub(super) struct Route {
    device: u64,
    revision: u64,
    pub indices: Vec<usize>,
}
/// Compile once per topology, layout or calibration change. Additional lamps
/// each get a separate script sample even when reference coordinates collide.
pub(super) fn routes(boards: &[Board], points: &mut models::Points) -> Vec<Route> {
    let count = points.len();
    boards
        .iter()
        .filter(|b| !b.t.leds.is_empty())
        .map(|b| {
            let indices =
                b.t.leds
                    .iter()
                    .zip(&b.keys)
                    .map(|(&(_, cell), &key)| {
                        if let Some(k) = key.filter(|&k| k < count) {
                            return k;
                        }
                        let i = points.len();
                        let c = cell as u16;
                        points.push([((c % 22) * 2 + 1) * 320 / 44, ((c / 22) * 2 + 1) * 200 / 12]);
                        i
                    })
                    .collect();
            Route {
                device: b.t.device,
                revision: b.t.revision,
                indices,
            }
        })
        .collect()
}
pub(super) fn batch(colors: &[[u8; 3]], routes: &[Route], probe: Option<(u64, usize)>) -> Batch {
    let legacy = std::array::from_fn(|i| colors.get(i).copied().unwrap_or_default());
    let devices = routes
        .iter()
        .filter_map(|r| {
            let colors = r
                .indices
                .iter()
                .map(|&i| colors.get(i).copied())
                .collect::<Option<Vec<_>>>()?;
            Some(DeviceFrame {
                device: r.device,
                revision: r.revision,
                colors,
                probe: probe.filter(|p| p.0 == r.device).map(|p| p.1),
            })
        })
        .collect();
    Batch { legacy, devices }
}
