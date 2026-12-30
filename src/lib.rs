#[cfg(any(windows, target_os = "macos"))]
extern crate self as rgb_hub;
pub mod compositor;
pub mod diagnostics;
mod effects;
mod hid_setup;
pub use hid_setup::with_hid_setup;

pub fn scan_hid() -> hidapi::HidResult<hidapi::HidApi> {
    with_hid_setup(|| {
        let api = hidapi::HidApi::new()?;
        #[cfg(target_os = "macos")]
        api.set_open_exclusive(false);
        Ok(api)
    })
}

pub mod keyboards;
#[cfg(any(windows, target_os = "macos"))]
#[path = "bin/hub/mod.rs"]
mod bridge;
#[cfg(any(windows, target_os = "macos"))]
pub use bridge::output;
pub mod output_form;
pub mod plugins;
pub mod power;
pub mod scene;
pub use effects::*;
pub type Frame = [[u8; 3]; 87];
pub const CELLS: [usize; 87] = [
    1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32,
    33, 34, 35, 36, 37, 38, 39, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61,
    67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 80, 89, 91, 92, 93, 94, 95, 96, 97, 98, 99,
    100, 102, 104, 111, 112, 113, 117, 121, 122, 123, 124, 125, 126, 127,
];
pub fn grid(f: &Frame) -> [[u8; 3]; 132] {
    let mut g = [[0; 3]; 132];
    for (i, c) in CELLS.iter().zip(f) {
        g[*i] = *c;
    }
    g
}
pub fn packet(f: &Frame) -> [u8; 263] {
    let mut b = [0; 263];
    b[..2].copy_from_slice(&[2, 2]);
    b[2..].copy_from_slice(f.as_flattened());
    b
}
pub fn decode(b: &[u8]) -> Option<Frame> {
    if b.len() != 263 || b[0] != 2 || b[1] == 0 {
        return None;
    }
    Some(std::array::from_fn(|i| {
        b[2 + i * 3..5 + i * 3].try_into().unwrap()
    }))
}
#[cfg(test)]
mod tests;
