// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 004cfe30c44c7f16d17d7d3783a8debc5ac5c542
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/004cfe30c44c7f16d17d7d3783a8debc5ac5c542/Aetheria%20Ambient%20Studio.html
// Source SHA-256: 99ebc0a744f9b21566bf305f6da6bc497700b3ef99e78d327da2a5d0aedd7436
// Kernel SHA-256: 94e009a69c7e3887b48fd6903ee7f9fa66d55d09020c119f8374ef4b6366de06  organic/ambient.rs
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    non_snake_case
)]
use super::*;
pub(super) const INFO: Info = Info {
    key: "99ebc0a744f9b21566bf305f6da6bc497700b3ef99e78d327da2a5d0aedd7436",
    title: "Aetheria Ambient Studio",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn palette(name: &str) -> [[u8; 3]; 4] {
    match name {
        "Cosmic Twilight" => [[35, 25, 90], [120, 45, 220], [0, 215, 255], [255, 110, 190]],
        "Emerald Aurora" => [[8, 40, 28], [0, 255, 160], [30, 220, 240], [160, 80, 255]],
        "Cyberpunk Neon" => [[40, 10, 65], [255, 0, 128], [0, 240, 255], [255, 230, 0]],
        "Glacial Deep" => [
            [10, 25, 50],
            [40, 140, 255],
            [130, 230, 255],
            [235, 250, 255],
        ],
        "Solar Gold" => [[60, 20, 10], [255, 80, 20], [255, 190, 0], [255, 245, 160]],
        "Obsidian Chrome" => [
            [20, 24, 32],
            [120, 135, 155],
            [215, 225, 240],
            [255, 255, 255],
        ],
        "Bioluminescent Lagoon" => [[5, 30, 45], [0, 180, 190], [50, 255, 190], [220, 120, 255]],
        "Ethereal Lavender" => [
            [35, 20, 50],
            [150, 90, 220],
            [210, 160, 255],
            [255, 210, 240],
        ],
        "Sunset Vaporwave" => [
            [50, 15, 65],
            [255, 85, 120],
            [255, 160, 70],
            [110, 225, 255],
        ],
        "Matrix Phosphor" => [[5, 25, 12], [0, 180, 60], [60, 255, 110], [190, 255, 200]],
        _ => [[35, 25, 90], [120, 45, 220], [0, 215, 255], [255, 110, 190]],
    }
}

light_kernel!("organic/ambient.rs");

impl Snapshot for Kernel {}
