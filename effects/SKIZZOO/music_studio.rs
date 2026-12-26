// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 591e41c2b418093284a188f89e96feb98c3afb26
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/591e41c2b418093284a188f89e96feb98c3afb26/Music%20Studio.html
// Source SHA-256: d436936cf58287acc40c296f55ed0fe74bb53197706ea601d287c061119327e1
// Kernel SHA-256: 032cacac44251ff393b31db1281def13cdf6341450eb2061b21858a72e1cedd0  organic/music.rs
// Kernel SHA-256: a0c1302014a10c7289c304a622adf3a3367cabc56ef03d19eb7a7563e8064100  organic/scenes.rs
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
    key: "d436936cf58287acc40c296f55ed0fe74bb53197706ea601d287c061119327e1",
    title: "Music Studio",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const TRACKS: [Track; 24] = [
    Track {
        name: "House - Disco Iris",
        colors: ["#ff2669", "#813aff", "#28faff"],
        rate: 1.0,
        release: 0.22,
        threshold: 0.14,
    },
    Track {
        name: "Techno - Steel Vault",
        colors: ["#ff4108", "#ffab20", "#afffff"],
        rate: 1.25,
        release: 0.16,
        threshold: 0.12,
    },
    Track {
        name: "Trance - Sky Cathedral",
        colors: ["#5242ff", "#08d9ff", "#ff66ee"],
        rate: 0.8,
        release: 0.38,
        threshold: 0.16,
    },
    Track {
        name: "Drum and Bass - Split Rail",
        colors: ["#b0ff13", "#00dda0", "#7195ff"],
        rate: 1.6,
        release: 0.13,
        threshold: 0.1,
    },
    Track {
        name: "Dubstep - Jawbreaker",
        colors: ["#9122ff", "#fd1877", "#ffe24b"],
        rate: 0.85,
        release: 0.17,
        threshold: 0.18,
    },
    Track {
        name: "Hardstyle - Impact Zone",
        colors: ["#ff132a", "#ff7610", "#ffec93"],
        rate: 1.35,
        release: 0.14,
        threshold: 0.1,
    },
    Track {
        name: "Hip Hop - Twin Subs",
        colors: ["#ff9d16", "#fa2445", "#ffe298"],
        rate: 0.65,
        release: 0.3,
        threshold: 0.15,
    },
    Track {
        name: "Trap - Hi Hat Rain",
        colors: ["#3c44ff", "#d322ff", "#55ffee"],
        rate: 1.0,
        release: 0.15,
        threshold: 0.12,
    },
    Track {
        name: "Phonk - Drift Apex",
        colors: ["#ff1840", "#ac18ff", "#05faff"],
        rate: 1.15,
        release: 0.2,
        threshold: 0.14,
    },
    Track {
        name: "Reggaeton - Dembow Steps",
        colors: ["#ff3052", "#ffa619", "#32ffd9"],
        rate: 0.95,
        release: 0.19,
        threshold: 0.12,
    },
    Track {
        name: "Afrobeats - Sun Weave",
        colors: ["#ff4817", "#ffc11c", "#10fba0"],
        rate: 0.9,
        release: 0.25,
        threshold: 0.11,
    },
    Track {
        name: "Funk - Groove Tiles",
        colors: ["#9821ff", "#ff3880", "#ffdb21"],
        rate: 1.05,
        release: 0.18,
        threshold: 0.1,
    },
    Track {
        name: "Rock - Stage Dive",
        colors: ["#ec1434", "#ff9010", "#83dfff"],
        rate: 1.0,
        release: 0.23,
        threshold: 0.13,
    },
    Track {
        name: "Metal - Fault Line",
        colors: ["#ff092c", "#ab183c", "#d1f6ff"],
        rate: 1.45,
        release: 0.11,
        threshold: 0.09,
    },
    Track {
        name: "Punk - Tape Shred",
        colors: ["#ff1475", "#fcff23", "#0bfec9"],
        rate: 1.5,
        release: 0.15,
        threshold: 0.1,
    },
    Track {
        name: "Pop - Candy Orbit",
        colors: ["#ff2790", "#8544ff", "#36efff"],
        rate: 0.95,
        release: 0.26,
        threshold: 0.12,
    },
    Track {
        name: "Disco - Mirror Ball",
        colors: ["#724aff", "#ff38a0", "#ffcc50"],
        rate: 0.85,
        release: 0.21,
        threshold: 0.11,
    },
    Track {
        name: "Latin - Flamenco Fans",
        colors: ["#ff153c", "#ff5714", "#ffdb6c"],
        rate: 1.15,
        release: 0.19,
        threshold: 0.1,
    },
    Track {
        name: "Jazz - Blue Note",
        colors: ["#2944ff", "#15ccff", "#ffaf36"],
        rate: 0.56,
        release: 0.34,
        threshold: 0.08,
    },
    Track {
        name: "Soul - Velvet Fold",
        colors: ["#8026ef", "#ff206e", "#ff984a"],
        rate: 0.48,
        release: 0.46,
        threshold: 0.1,
    },
    Track {
        name: "Lo-Fi - Rainy Window",
        colors: ["#453ac2", "#eb599c", "#ffc376"],
        rate: 0.44,
        release: 0.48,
        threshold: 0.09,
    },
    Track {
        name: "Classical - String Garden",
        colors: ["#2843b7", "#ffb84c", "#fff0b0"],
        rate: 0.39,
        release: 0.55,
        threshold: 0.07,
    },
    Track {
        name: "Ambient - Polar Bloom",
        colors: ["#3143ee", "#00bcab", "#8effe4"],
        rate: 0.3,
        release: 0.79,
        threshold: 0.08,
    },
    Track {
        name: "Cinematic - Eclipse Rising",
        colors: ["#ff4815", "#7143ff", "#ffeab0"],
        rate: 0.42,
        release: 0.65,
        threshold: 0.09,
    },
];
fn palette(name: &str) -> Option<Palette<'static>> {
    match name {
        "Candlelight" => Some(["#692307", "#ab520e", "#df8c27"]),
        "Cherry Cola" => Some(["#640327", "#ad052d", "#dc334c"]),
        "Copper Teal" => Some(["#a7360a", "#e48629", "#069fa4"]),
        "Deep Violet" => Some(["#360892", "#7412bc", "#d43194"]),
        "Ember" => Some(["#840313", "#cf2105", "#ed730e"]),
        "Frost" => Some(["#143791", "#108ed9", "#69cfeb"]),
        "Lavender Mist" => Some(["#4c37ab", "#9c62d6", "#e093d2"]),
        "Miami Sunset" => Some(["#7115bd", "#e52265", "#fd8317"]),
        "Midnight Tide" => Some(["#1723ad", "#005dbc", "#00c5b9"]),
        "Monochrome" => Some(["#484848", "#818181", "#c6c6c6"]),
        "Moonlight" => Some(["#33394e", "#6a7894", "#a7b3cd"]),
        "Northern Lights" => Some(["#122d98", "#008c81", "#48d77d"]),
        "Ocean Glass" => Some(["#005674", "#00a4a8", "#58d6aa"]),
        "Rose Gold" => Some(["#922451", "#cd5460", "#eba061"]),
        "Sapphire" => Some(["#101f73", "#0b41c8", "#247dfe"]),
        "Solar Flare" => Some(["#cc0b38", "#f05a10", "#efbb13"]),
        "Tokyo Nights" => Some(["#4912bd", "#e31282", "#03bad6"]),
        "Toxic Lime" => Some(["#064e44", "#0a9c31", "#9adb05"]),
        _ => None,
    }
}

light_kernel!("organic/music.rs");

light_kernel!("organic/scenes.rs");

impl Snapshot for Kernel {}
