//! Lock indicators belong to physical lamps, not the rotated source grid.
use super::*;

#[derive(Default, PartialEq, Eq)]
pub(super) struct LockLamps {
    pub(super) caps: Option<usize>,
    pub(super) scroll: Option<usize>,
}

impl LockLamps {
    pub(super) const TKL: Self = Self {
        caps: Some(50),
        scroll: Some(14),
    };

    // LampAttributesResponse.InputBinding is a USB keyboard usage, not a VK.
    pub(super) fn bind(&mut self, id: usize, usage: u8) {
        match usage {
            0x39 => self.caps = Some(id),
            0x47 => self.scroll = Some(id),
            _ => {}
        }
    }
}

#[cfg(windows)]
pub(super) fn active() -> [bool; 2] {
    use win::Win32::UI::{
        Input::KeyboardAndMouse::{GetKeyState, VK_CAPITAL, VK_SCROLL},
        WindowsAndMessaging::{PeekMessageW, MSG, PM_NOREMOVE},
    };
    // Synchronize this worker's input queue before reading the toggle bits.
    unsafe {
        let mut msg = MSG::default();
        PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
        [VK_CAPITAL, VK_SCROLL].map(|key| GetKeyState(key.into()) & 1 != 0)
    }
}

#[cfg(not(windows))]
pub(super) fn active() -> [bool; 2] {
    [false; 2]
}

impl<T> Device<T> {
    pub(super) fn overlay_locks(
        &self,
        grid: &Grid,
        native: &mut Option<Vec<Color>>,
        [caps, scroll]: [bool; 2],
    ) {
        let ids = [
            self.locks.caps.filter(|_| caps),
            self.locks.scroll.filter(|_| scroll),
        ];
        if ids == [None; 2] {
            return;
        }
        let colors = native.get_or_insert_with(|| {
            self.map
                .iter()
                .map(|&cell| {
                    if self.kind == Protocol::Lamp(LampProfile::Esp) {
                        grid[cell]
                    } else {
                        sample(grid, cell % 22, cell / 22)
                    }
                })
                .collect()
        });
        // Respect dimming and all-black frames, even if this key itself is dark.
        let peak = colors.iter().flatten().copied().max().unwrap_or(0);
        for id in ids.into_iter().flatten() {
            let [r, g, b] = colors[id];
            colors[id] = if r > g.max(b) {
                [0, peak, peak]
            } else {
                [peak, 0, 0]
            };
        }
    }
}
