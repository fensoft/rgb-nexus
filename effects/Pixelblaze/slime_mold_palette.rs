// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/vYzzPfsKSJHPFgE7Q
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 458627e9376c9d62686ee0a970c24607697e879096491e197c15945ef19ee781
#![allow(
    unused_imports,
    unused_parens,
    non_snake_case,
    unused_mut,
    unused_assignments,
    unused_variables,
    dead_code,
    unreachable_code
)]
use crate::compiled::{
    patterns::{self, Buffer, Grid, Pattern, Program, Tensor, Volume},
    pixel as pb,
    prelude::*,
    Parameter,
};
pub const INFO: EffectInfo = EffectInfo {
    id: "pixelblaze:458627e9376c9d62686ee0a970c24607697e879096491e197c15945ef19ee781",
    name: "Slime mold palette",
    source: "Pixelblaze",
    sha256: Some("3d29f6c618c715bdac1e8906e1375acda20b392e2a9d34d276e262cffa7409a3"),
    audio: false,
    clock: false,
    parameters: &[Parameter::new(
        "hubTempo",
        "Tempo (%)",
        "number",
        1,
        300,
        100,
    )],
    create: || Box::new(Pattern::<Kernel>::new(false)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_Analogous_1: Buffer,
    v_BlacK_Blue_Magenta_White: Buffer,
    v_BlacK_Magenta_Red: Buffer,
    v_BlacK_Red_Magenta_Yellow: Buffer,
    v_Blue_Cyan_Yellow: Buffer,
    v_Colorfull: Buffer,
    v_Coral_reef: Buffer,
    v_Fuschia_7: Buffer,
    v_GMT_drywet: Buffer,
    v_Magenta_Evening: Buffer,
    v_Pink_Purple: Buffer,
    v_Sunset_Real: Buffer,
    v_allPalettes: Grid,
    v_autoRedraw: f64,
    v_currentPalette: f64,
    v_departure: Buffer,
    v_emptySlot: f64,
    v_es_autumn_19: Buffer,
    v_es_emerald_dragon_08: Buffer,
    v_es_landscape_33: Buffer,
    v_es_landscape_64: Buffer,
    v_es_ocean_breeze_036: Buffer,
    v_es_ocean_breeze_068: Buffer,
    v_es_pinksplash_07: Buffer,
    v_es_pinksplash_08: Buffer,
    v_es_rivendell_15: Buffer,
    v_es_vintage_01: Buffer,
    v_es_vintage_57: Buffer,
    v_fire: Buffer,
    v_gr64_hult: Buffer,
    v_gr65_hult: Buffer,
    v_i: f64,
    v_ib15: Buffer,
    v_ib_jul01: Buffer,
    v_initialSeeds: f64,
    v_lastMatch: f64,
    v_lastNeighbor: f64,
    v_lava: Buffer,
    v_livecount: f64,
    v_mapIndex: f64,
    v_mappingPhase: f64,
    v_matches: Buffer,
    v_needsMapping: f64,
    v_neighborCount: f64,
    v_neighborhoodCenter: f64,
    v_neighborhoodMap: Buffer,
    v_neighborhoodRadius: f64,
    v_neighbors: Buffer,
    v_numNeighbors: f64,
    v_opsPerCycle: f64,
    v_pixels: Buffer,
    v_pixelsDrawn: f64,
    v_rainbow: Buffer,
    v_rainbowsherbet: Buffer,
    v_redrawSeconds: f64,
    v_redrawTimer: f64,
    v_retro2_16: Buffer,
    v_rgi_15: Buffer,
    v_searchComplete: f64,
    v_secondcolor: f64,
    v_tgtColor: f64,
    v_tgtIndex: f64,
    v_tgtX: f64,
    v_tgtY: f64,
    v_timer: f64,
    v_totalDist: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_autoRedraw = f64::NAN;
        self.v_currentPalette = f64::NAN;
        self.v_emptySlot = f64::NAN;
        self.v_i = f64::NAN;
        self.v_initialSeeds = f64::NAN;
        self.v_lastMatch = f64::NAN;
        self.v_lastNeighbor = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mapIndex = f64::NAN;
        self.v_mappingPhase = f64::NAN;
        self.v_needsMapping = f64::NAN;
        self.v_neighborCount = f64::NAN;
        self.v_neighborhoodCenter = f64::NAN;
        self.v_neighborhoodRadius = f64::NAN;
        self.v_numNeighbors = f64::NAN;
        self.v_opsPerCycle = f64::NAN;
        self.v_pixelsDrawn = f64::NAN;
        self.v_redrawSeconds = f64::NAN;
        self.v_redrawTimer = f64::NAN;
        self.v_searchComplete = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_tgtColor = f64::NAN;
        self.v_tgtIndex = f64::NAN;
        self.v_tgtX = f64::NAN;
        self.v_tgtY = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_totalDist = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_numNeighbors = 8.0;
        self.v_initialSeeds = 1.0;
        self.v_neighborhoodRadius = 0.2;
        self.v_opsPerCycle = 1024.0;
        self.v_matches = Buffer::zeros(8.0);
        self.v_neighborhoodMap =
            Buffer::zeros(f64::ceil((((132.0) * (self.v_numNeighbors)) / (2.0))));
        self.v_pixels = Buffer::zeros(132.0);
        self.v_neighbors = Buffer::zeros(self.v_numNeighbors);
        self.v_lastMatch = (((self.v_matches.clone()).length()) - (1.0));
        self.v_lastNeighbor = ((self.v_numNeighbors) - (1.0));
        self.v_emptySlot = ((32767.0) + ((32767.0) / (65536.0)));
        self.v_mapIndex = 0.0;
        self.v_tgtIndex = 0.0;
        self.v_tgtX = 0.0;
        self.v_tgtY = 0.0;
        self.v_needsMapping = 1.0;
        self.v_tgtColor = 0.0;
        self.v_neighborCount = 0.0;
        self.v_totalDist = 0.0;
        self.v_searchComplete = 0.0;
        self.v_neighborhoodCenter = 0.0;
        self.v_pixelsDrawn = 0.0;
        self.v_redrawTimer = 0.0;
        self.v_redrawSeconds = 30.0;
        self.v_autoRedraw = 1.0;
        let _ = self.f_triggerRemap();
        self.v_mappingPhase = 0.0;
        self.v_ib_jul01 = Buffer::from_vec(vec![
            0.0, 0.761, 0.004, 0.004, 0.369, 0.004, 0.114, 0.071, 0.518, 0.224, 0.514, 0.11, 1.0,
            0.443, 0.004, 0.004,
        ]);
        self.v_es_vintage_57 = Buffer::from_vec(vec![
            0.0, 0.008, 0.004, 0.004, 0.208, 0.071, 0.004, 0.0, 0.408, 0.271, 0.114, 0.004, 0.6,
            0.655, 0.529, 0.039, 1.0, 0.18, 0.22, 0.016,
        ]);
        self.v_es_vintage_01 = Buffer::from_vec(vec![
            0.0, 0.016, 0.004, 0.004, 0.2, 0.063, 0.0, 0.004, 0.298, 0.38, 0.408, 0.012, 0.396,
            1.0, 0.514, 0.075, 0.498, 0.263, 0.035, 0.016, 0.6, 0.063, 0.0, 0.004, 0.898, 0.016,
            0.004, 0.004, 1.0, 0.016, 0.004, 0.004,
        ]);
        self.v_es_rivendell_15 = Buffer::from_vec(vec![
            0.0, 0.004, 0.055, 0.02, 0.396, 0.063, 0.141, 0.055, 0.647, 0.22, 0.267, 0.118, 0.949,
            0.588, 0.612, 0.388, 1.0, 0.588, 0.612, 0.388,
        ]);
        self.v_rgi_15 = Buffer::from_vec(vec![
            0.0, 0.016, 0.004, 0.122, 0.122, 0.216, 0.004, 0.063, 0.247, 0.773, 0.012, 0.027,
            0.373, 0.231, 0.008, 0.067, 0.498, 0.024, 0.008, 0.133, 0.624, 0.153, 0.024, 0.129,
            0.749, 0.439, 0.051, 0.125, 0.875, 0.22, 0.035, 0.137, 1.0, 0.086, 0.024, 0.149,
        ]);
        self.v_retro2_16 =
            Buffer::from_vec(vec![0.0, 0.737, 0.529, 0.004, 1.0, 0.18, 0.027, 0.004]);
        self.v_Analogous_1 = Buffer::from_vec(vec![
            0.0, 0.012, 0.0, 1.0, 0.247, 0.09, 0.0, 1.0, 0.498, 0.263, 0.0, 1.0, 0.749, 0.557, 0.0,
            0.176, 1.0, 1.0, 0.0, 0.0,
        ]);
        self.v_es_pinksplash_08 = Buffer::from_vec(vec![
            0.0, 0.494, 0.043, 1.0, 0.498, 0.773, 0.004, 0.086, 0.686, 0.824, 0.616, 0.675, 0.867,
            0.616, 0.012, 0.439, 1.0, 0.616, 0.012, 0.439,
        ]);
        self.v_es_pinksplash_07 = Buffer::from_vec(vec![
            0.0, 0.898, 0.004, 0.004, 0.239, 0.949, 0.016, 0.247, 0.396, 1.0, 0.047, 1.0, 0.498,
            0.976, 0.318, 0.988, 0.6, 1.0, 0.043, 0.922, 0.757, 0.957, 0.02, 0.267, 1.0, 0.91,
            0.004, 0.02,
        ]);
        self.v_Coral_reef = Buffer::from_vec(vec![
            0.0, 0.157, 0.78, 0.773, 0.196, 0.039, 0.596, 0.608, 0.376, 0.004, 0.435, 0.471, 0.376,
            0.169, 0.498, 0.635, 0.545, 0.039, 0.286, 0.435, 1.0, 0.004, 0.133, 0.278,
        ]);
        self.v_es_ocean_breeze_068 = Buffer::from_vec(vec![
            0.0, 0.392, 0.612, 0.6, 0.2, 0.004, 0.388, 0.537, 0.396, 0.004, 0.267, 0.329, 0.408,
            0.137, 0.557, 0.659, 0.698, 0.0, 0.247, 0.459, 1.0, 0.004, 0.039, 0.039,
        ]);
        self.v_es_ocean_breeze_036 = Buffer::from_vec(vec![
            0.0, 0.004, 0.024, 0.027, 0.349, 0.004, 0.388, 0.435, 0.6, 0.565, 0.82, 1.0, 1.0, 0.0,
            0.286, 0.322,
        ]);
        self.v_departure = Buffer::from_vec(vec![
            0.0, 0.031, 0.012, 0.0, 0.165, 0.09, 0.027, 0.0, 0.247, 0.294, 0.149, 0.024, 0.329,
            0.663, 0.388, 0.149, 0.416, 0.835, 0.663, 0.467, 0.455, 1.0, 1.0, 1.0, 0.541, 0.529,
            1.0, 0.541, 0.58, 0.086, 1.0, 0.094, 0.667, 0.0, 1.0, 0.0, 0.749, 0.0, 0.533, 0.0,
            0.831, 0.0, 0.216, 0.0, 1.0, 0.0, 0.216, 0.0,
        ]);
        self.v_es_landscape_64 = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.145, 0.008, 0.098, 0.004, 0.298, 0.059, 0.451, 0.02, 0.498, 0.31,
            0.835, 0.004, 0.502, 0.494, 0.827, 0.184, 0.51, 0.737, 0.82, 0.969, 0.6, 0.565, 0.714,
            0.804, 0.8, 0.231, 0.459, 0.98, 1.0, 0.004, 0.145, 0.753,
        ]);
        self.v_es_landscape_33 = Buffer::from_vec(vec![
            0.0, 0.004, 0.02, 0.0, 0.075, 0.125, 0.09, 0.004, 0.149, 0.631, 0.216, 0.004, 0.247,
            0.898, 0.565, 0.004, 0.259, 0.153, 0.557, 0.29, 1.0, 0.004, 0.016, 0.004,
        ]);
        self.v_rainbowsherbet = Buffer::from_vec(vec![
            0.0, 1.0, 0.129, 0.016, 0.169, 1.0, 0.267, 0.098, 0.337, 1.0, 0.027, 0.098, 0.498, 1.0,
            0.322, 0.404, 0.667, 1.0, 1.0, 0.949, 0.82, 0.165, 1.0, 0.086, 1.0, 0.341, 1.0, 0.255,
        ]);
        self.v_gr65_hult = Buffer::from_vec(vec![
            0.0, 0.969, 0.69, 0.969, 0.188, 1.0, 0.533, 1.0, 0.349, 0.863, 0.114, 0.886, 0.627,
            0.027, 0.322, 0.698, 0.847, 0.004, 0.486, 0.427, 1.0, 0.004, 0.486, 0.427,
        ]);
        self.v_gr64_hult = Buffer::from_vec(vec![
            0.0, 0.004, 0.486, 0.427, 0.259, 0.004, 0.365, 0.31, 0.408, 0.204, 0.255, 0.004, 0.51,
            0.451, 0.498, 0.004, 0.588, 0.204, 0.255, 0.004, 0.788, 0.004, 0.337, 0.282, 0.937,
            0.0, 0.216, 0.176, 1.0, 0.0, 0.216, 0.176,
        ]);
        self.v_GMT_drywet = Buffer::from_vec(vec![
            0.0, 0.184, 0.118, 0.008, 0.165, 0.835, 0.576, 0.094, 0.329, 0.404, 0.859, 0.204,
            0.498, 0.012, 0.859, 0.812, 0.667, 0.004, 0.188, 0.839, 0.831, 0.004, 0.004, 0.435,
            1.0, 0.004, 0.027, 0.129,
        ]);
        self.v_ib15 = Buffer::from_vec(vec![
            0.0, 0.443, 0.357, 0.576, 0.282, 0.616, 0.345, 0.306, 0.349, 0.816, 0.333, 0.129, 0.42,
            1.0, 0.114, 0.043, 0.553, 0.537, 0.122, 0.153, 1.0, 0.231, 0.129, 0.349,
        ]);
        self.v_Fuschia_7 = Buffer::from_vec(vec![
            0.0, 0.169, 0.012, 0.6, 0.247, 0.392, 0.016, 0.404, 0.498, 0.737, 0.02, 0.259, 0.749,
            0.631, 0.043, 0.451, 1.0, 0.529, 0.078, 0.714,
        ]);
        self.v_es_emerald_dragon_08 = Buffer::from_vec(vec![
            0.0, 0.38, 1.0, 0.004, 0.396, 0.184, 0.522, 0.004, 0.698, 0.051, 0.169, 0.004, 1.0,
            0.008, 0.039, 0.004,
        ]);
        self.v_lava = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.18, 0.071, 0.0, 0.0, 0.376, 0.443, 0.0, 0.0, 0.424, 0.557, 0.012,
            0.004, 0.467, 0.686, 0.067, 0.004, 0.573, 0.835, 0.173, 0.008, 0.682, 1.0, 0.322,
            0.016, 0.737, 1.0, 0.451, 0.016, 0.792, 1.0, 0.612, 0.016, 0.855, 1.0, 0.796, 0.016,
            0.918, 1.0, 1.0, 0.016, 0.957, 1.0, 1.0, 0.278, 1.0, 1.0, 1.0, 1.0,
        ]);
        self.v_fire = Buffer::from_vec(vec![
            0.0, 0.004, 0.004, 0.0, 0.298, 0.125, 0.02, 0.0, 0.573, 0.753, 0.094, 0.0, 0.773,
            0.863, 0.412, 0.02, 0.941, 0.988, 1.0, 0.122, 0.98, 0.988, 1.0, 0.435, 1.0, 1.0, 1.0,
            1.0,
        ]);
        self.v_Colorfull = Buffer::from_vec(vec![
            0.0, 0.039, 0.333, 0.02, 0.098, 0.114, 0.427, 0.071, 0.235, 0.231, 0.541, 0.165, 0.365,
            0.325, 0.388, 0.204, 0.416, 0.431, 0.259, 0.251, 0.427, 0.482, 0.192, 0.255, 0.443,
            0.545, 0.137, 0.259, 0.455, 0.753, 0.459, 0.384, 0.486, 1.0, 1.0, 0.537, 0.659, 0.392,
            0.706, 0.608, 1.0, 0.086, 0.475, 0.682,
        ]);
        self.v_Magenta_Evening = Buffer::from_vec(vec![
            0.0, 0.278, 0.106, 0.153, 0.122, 0.51, 0.043, 0.2, 0.247, 0.835, 0.008, 0.251, 0.275,
            0.91, 0.004, 0.259, 0.298, 0.988, 0.004, 0.271, 0.424, 0.482, 0.008, 0.2, 1.0, 0.18,
            0.035, 0.137,
        ]);
        self.v_Pink_Purple = Buffer::from_vec(vec![
            0.0, 0.075, 0.008, 0.153, 0.098, 0.102, 0.016, 0.176, 0.2, 0.129, 0.024, 0.204, 0.298,
            0.267, 0.243, 0.49, 0.4, 0.463, 0.733, 0.941, 0.427, 0.639, 0.843, 0.969, 0.447, 0.851,
            0.957, 1.0, 0.478, 0.624, 0.584, 0.867, 0.584, 0.443, 0.306, 0.737, 0.718, 0.502,
            0.224, 0.608, 1.0, 0.573, 0.157, 0.482,
        ]);
        self.v_Sunset_Real = Buffer::from_vec(vec![
            0.0, 0.471, 0.0, 0.0, 0.086, 0.702, 0.086, 0.0, 0.2, 1.0, 0.408, 0.0, 0.333, 0.655,
            0.086, 0.071, 0.529, 0.392, 0.0, 0.404, 0.776, 0.063, 0.0, 0.51, 1.0, 0.0, 0.0, 0.627,
        ]);
        self.v_es_autumn_19 = Buffer::from_vec(vec![
            0.0, 0.102, 0.004, 0.004, 0.2, 0.263, 0.016, 0.004, 0.329, 0.463, 0.055, 0.004, 0.408,
            0.537, 0.596, 0.204, 0.439, 0.443, 0.255, 0.004, 0.478, 0.522, 0.584, 0.231, 0.486,
            0.537, 0.596, 0.204, 0.529, 0.443, 0.255, 0.004, 0.557, 0.545, 0.604, 0.18, 0.639,
            0.443, 0.051, 0.004, 0.8, 0.216, 0.012, 0.004, 0.976, 0.067, 0.004, 0.004, 1.0, 0.067,
            0.004, 0.004,
        ]);
        self.v_BlacK_Blue_Magenta_White = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.165, 0.0, 0.0, 0.176, 0.329, 0.0, 0.0, 1.0, 0.498, 0.165, 0.0,
            1.0, 0.667, 1.0, 0.0, 1.0, 0.831, 1.0, 0.216, 1.0, 1.0, 1.0, 1.0, 1.0,
        ]);
        self.v_BlacK_Magenta_Red = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.247, 0.165, 0.0, 0.176, 0.498, 1.0, 0.0, 1.0, 0.749, 1.0, 0.0,
            0.176, 1.0, 1.0, 0.0, 0.0,
        ]);
        self.v_BlacK_Red_Magenta_Yellow = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.165, 0.165, 0.0, 0.0, 0.329, 1.0, 0.0, 0.0, 0.498, 1.0, 0.0,
            0.176, 0.667, 1.0, 0.0, 1.0, 0.831, 1.0, 0.216, 0.176, 1.0, 1.0, 1.0, 0.0,
        ]);
        self.v_Blue_Cyan_Yellow = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 1.0, 0.247, 0.0, 0.216, 1.0, 0.498, 0.0, 1.0, 1.0, 0.749, 0.165, 1.0,
            0.176, 1.0, 1.0, 1.0, 0.0,
        ]);
        self.v_rainbow = Buffer::from_vec(vec![
            0.0, 0.2, 0.0, 0.0, 0.1, 1.0, 0.0, 0.0, 0.3, 1.0, 0.5, 0.0, 0.4, 0.5, 1.0, 0.0, 0.5,
            0.0, 1.0, 0.0, 0.55, 0.0, 1.0, 0.5, 0.6, 0.0, 0.5, 1.0, 0.65, 0.0, 0.0, 1.0, 0.7, 0.5,
            0.0, 1.0, 0.8, 1.0, 0.0, 1.0, 0.9, 0.2, 0.1, 0.5, 1.0, 0.2, 0.0, 0.0,
        ]);
        self.v_allPalettes = Grid::from_vec(vec![
            self.v_rainbow.clone(),
            self.v_rainbow.clone(),
            self.v_rainbow.clone(),
            self.v_rainbow.clone(),
            self.v_rainbow.clone(),
            self.v_ib_jul01.clone(),
            self.v_es_vintage_57.clone(),
            self.v_es_vintage_01.clone(),
            self.v_es_rivendell_15.clone(),
            self.v_rgi_15.clone(),
            self.v_retro2_16.clone(),
            self.v_Analogous_1.clone(),
            self.v_es_pinksplash_08.clone(),
            self.v_es_pinksplash_07.clone(),
            self.v_Coral_reef.clone(),
            self.v_es_ocean_breeze_068.clone(),
            self.v_es_ocean_breeze_036.clone(),
            self.v_departure.clone(),
            self.v_es_landscape_64.clone(),
            self.v_es_landscape_33.clone(),
            self.v_rainbowsherbet.clone(),
            self.v_gr65_hult.clone(),
            self.v_gr64_hult.clone(),
            self.v_GMT_drywet.clone(),
            self.v_ib15.clone(),
            self.v_Fuschia_7.clone(),
            self.v_es_emerald_dragon_08.clone(),
            self.v_lava.clone(),
            self.v_fire.clone(),
            self.v_Colorfull.clone(),
            self.v_Magenta_Evening.clone(),
            self.v_Pink_Purple.clone(),
            self.v_Sunset_Real.clone(),
            self.v_es_autumn_19.clone(),
            self.v_BlacK_Blue_Magenta_White.clone(),
            self.v_BlacK_Magenta_Red.clone(),
            self.v_BlacK_Red_Magenta_Yellow.clone(),
            self.v_Blue_Cyan_Yellow.clone(),
        ]);
        self.v_currentPalette = 0.0;
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
        ({
            let arg_0: f64 = dt;
            self.f_beforeRender(arg_0)
        });
        if let Some(p) = &self.palette {
            p.palette(&self.pb);
        }
    }
    fn draw(&mut self, index: f64, x: f64, y: f64, z: f64) {
        ({
            let arg_0: f64 = index;
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l5888_deltaMs: f64) -> f64 {
        let mut v_l5888_i: f64 = f64::NAN;
        let mut v_l5888_k: f64 = f64::NAN;
        let mut v_l5888_offset: f64 = f64::NAN;
        v_l5888_k = 0.0;
        if pb::truth(self.v_needsMapping) {
            self.v_mappingPhase = 1.0;
            if pb::truth(
                (if (self.v_mapIndex) != (-(1.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                v_l5888_i = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l5888_i;
                                v_l5888_i += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l5888_i) < (self.v_numNeighbors) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l5888_offset = f64::floor(((v_l5888_i) / (2.0)));
                        let _ = ({
                            let arg_0: f64 = self.v_tgtIndex;
                            let arg_1: f64 = v_l5888_i;
                            let arg_2: f64 =
                                ((pb::frac((self.v_neighbors.clone()).get(f64::trunc(v_l5888_i))))
                                    * (65536.0));
                            self.f_setNeighborhoodMap(arg_0, arg_1, arg_2)
                        });
                    }
                }
            }
            if pb::truth(
                (if ({
                    let old = self.v_mapIndex;
                    self.v_mapIndex += 1.0;
                    self.v_mapIndex
                }) < (132.0)
                {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_tgtIndex = (self.v_pixels.clone()).get(f64::trunc(self.v_mapIndex));
                let _ = ({
                    let arg_0: f64 = self.v_tgtIndex;
                    let arg_1: f64 = ((((self.v_tgtIndex) % (22.0)) + (0.5)) / (22.0));
                    let arg_2: f64 = (((f64::floor(((self.v_tgtIndex) / (22.0)))) + (0.5)) / (6.0));
                    self.f_loadTargetCoords(arg_0, arg_1, arg_2)
                });
                let _ = ({
                    let items = self.v_neighbors.clone();
                    let dest = items.clone();
                    for ix in 0..items.length() as usize {
                        let next = self.v_emptySlot;
                        dest.set(ix as f64, next);
                    }
                    f64::NAN
                });
            } else {
                self.v_needsMapping = 0.0;
                let _ = self.f_triggerDraw();
            }
        } else {
            self.v_mappingPhase = 0.0;
            if pb::truth(
                (if (self.v_pixelsDrawn) < (132.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                v_l5888_k = self.f_getAvailablePoint();
                if pb::truth(
                    (if !pb::truth(self.v_searchComplete) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    return f64::NAN;
                }
                if pb::truth((if (v_l5888_k) >= (0.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = f64::trunc(v_l5888_k);
                        let val = self.v_tgtColor;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let old = self.v_pixelsDrawn;
                        self.v_pixelsDrawn += 1.0;
                        old
                    });
                } else {
                    let _ = self.f_triggerSeedPixel();
                }
                let _ = self.f_restartSearch();
            } else {
                if pb::truth(self.v_autoRedraw) {
                    self.v_redrawTimer = ((self.v_redrawTimer) + ((v_l5888_deltaMs) / (1000.0)));
                    if pb::truth(
                        (if (self.v_redrawTimer) >= (self.v_redrawSeconds) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = self.f_triggerDraw();
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_getAvailablePoint(&mut self) -> f64 {
        let mut v_l4492_cd: f64 = f64::NAN;
        v_l4492_cd = 0.0;
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_i) < (self.v_opsPerCycle) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if (self.v_neighborhoodCenter) < (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    if pb::truth(
                        (if ((self.v_pixels.clone()).get(f64::trunc(self.v_neighborhoodCenter)))
                            == (-(1.0))
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l4492_cd = ({
                            let arg_0: f64 = self.v_neighborhoodCenter;
                            self.f_radialColorDistance(arg_0)
                        });
                        if pb::truth((if (v_l4492_cd) >= (0.0) { 1.0 } else { 0.0 })) {
                            v_l4492_cd = ((((pb::round(((v_l4492_cd) * (256.0)))) * (64.0))
                                + (f64::from(pb::int(self.pb.random(100.0)) & pb::int(63.0))))
                                + ((self.v_neighborhoodCenter) / (65536.0)));
                            if pb::truth(
                                (if (v_l4492_cd)
                                    < ((self.v_matches.clone()).get(f64::trunc(self.v_lastMatch)))
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                let _ = ({
                                    let buf = self.v_matches.clone();
                                    let key = f64::trunc(self.v_lastMatch);
                                    let val = v_l4492_cd;
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let items = self.v_matches.clone();
                                    items.sort_by(|left, right| {
                                        ({
                                            let arg_0: f64 = left;
                                            let arg_1: f64 = right;
                                            self.f_orderNumbers(arg_0, arg_1)
                                        })
                                    });
                                    f64::NAN
                                });
                            }
                        }
                    }
                    let _ = ({
                        let old = self.v_neighborhoodCenter;
                        self.v_neighborhoodCenter += 1.0;
                        old
                    });
                } else {
                    self.v_searchComplete = 1.0;
                    break;
                }
            }
        }
        if pb::truth(
            (if ((self.v_matches.clone()).get(0.0)) == (self.v_emptySlot) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (-(1.0));
        }
        return ((pb::frac((self.v_matches.clone()).get(0.0))) * (65536.0));
        f64::NAN
    }
    fn f_inputNumberNumSeeds(&mut self, mut v_l2016_v: f64) -> f64 {
        self.v_initialSeeds = max(v_l2016_v, 1.0);
        f64::NAN
    }
    fn f_inputNumberRedrawSeconds(&mut self, mut v_l2901_v: f64) -> f64 {
        self.v_redrawSeconds = v_l2901_v;
        f64::NAN
    }
    fn f_loadTargetCoords(
        &mut self,
        mut v_l2963_index: f64,
        mut v_l2963_x: f64,
        mut v_l2963_y: f64,
    ) -> f64 {
        if pb::truth(
            (if (v_l2963_index) == (self.v_tgtIndex) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_tgtX = v_l2963_x;
            self.v_tgtY = v_l2963_y;
        }
        f64::NAN
    }
    fn f_orderNumbers(&mut self, mut v_l24005_a: f64, mut v_l24005_b: f64) -> f64 {
        return ((v_l24005_a) - (v_l24005_b));
        f64::NAN
    }
    fn f_radialColorDistance(&mut self, mut v_l3647_index: f64) -> f64 {
        let mut v_l3647_color: f64 = f64::NAN;
        let mut v_l3647_i: f64 = f64::NAN;
        let mut v_l3647_offset: f64 = f64::NAN;
        let mut v_l3647_value: f64 = f64::NAN;
        self.v_neighborCount = 0.0;
        self.v_totalDist = 0.0;
        self.v_tgtIndex = v_l3647_index;
        v_l3647_offset = f64::floor((((v_l3647_index) * (self.v_numNeighbors)) / (2.0)));
        v_l3647_value = 0.0;
        v_l3647_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3647_i;
                        v_l3647_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3647_i) < (self.v_numNeighbors) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3647_value = (self.v_neighborhoodMap.clone()).get(f64::trunc(v_l3647_offset));
                if pb::truth(f64::from(pb::int(v_l3647_i) & pb::int(1.0))) {
                    v_l3647_value = ((pb::frac(v_l3647_value)) * (65536.0));
                    let _ = ({
                        let old = v_l3647_offset;
                        v_l3647_offset += 1.0;
                        old
                    });
                } else {
                    v_l3647_value = f64::trunc(v_l3647_value);
                }
                if pb::truth((if (v_l3647_value) < (132.0) { 1.0 } else { 0.0 })) {
                    v_l3647_color = (self.v_pixels.clone()).get(f64::trunc(v_l3647_value));
                    if pb::truth((if (v_l3647_color) >= (0.0) { 1.0 } else { 0.0 })) {
                        self.v_totalDist = ((self.v_totalDist)
                            + (f64::abs(((v_l3647_color) - (self.v_tgtColor)))));
                        let _ = ({
                            let old = self.v_neighborCount;
                            self.v_neighborCount += 1.0;
                            old
                        });
                    }
                }
            }
        }
        return (if pb::truth(
            (if (self.v_neighborCount) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            ((self.v_totalDist) / (self.v_neighborCount))
        } else {
            (-(1.0))
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l24045_i: f64, mut v_l24045_x: f64, mut v_l24045_y: f64) -> f64 {
        if pb::truth(self.v_mappingPhase) {
            let _ = ({
                let arg_0: f64 = v_l24045_i;
                let arg_1: f64 = v_l24045_x;
                let arg_2: f64 = v_l24045_y;
                self.f_renderMapNeighborhood(arg_0, arg_1, arg_2)
            });
        } else {
            let _ = ({
                let arg_0: f64 = v_l24045_i;
                let arg_1: f64 = v_l24045_x;
                let arg_2: f64 = v_l24045_y;
                self.f_renderDrawColors(arg_0, arg_1, arg_2)
            });
        }
        f64::NAN
    }
    fn f_renderDrawColors(
        &mut self,
        mut v_l7223_index: f64,
        mut v_l7223_x: f64,
        mut v_l7223_y: f64,
    ) -> f64 {
        let mut v_l7223_color: f64 = f64::NAN;
        v_l7223_color = (self.v_pixels.clone()).get(f64::trunc(v_l7223_index));
        if pb::truth((if (v_l7223_color) > (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.paint(v_l7223_color, 1.0);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_renderMapNeighborhood(
        &mut self,
        mut v_l7347_index: f64,
        mut v_l7347_x: f64,
        mut v_l7347_y: f64,
    ) -> f64 {
        let mut v_l7347_tgtDist: f64 = f64::NAN;
        if pb::truth(
            (if (v_l7347_index) == (self.v_tgtIndex) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 1.0);
                f64::NAN
            });
            return f64::NAN;
        }
        v_l7347_tgtDist = hypot(((self.v_tgtX) - (v_l7347_x)), ((self.v_tgtY) - (v_l7347_y)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                0.0,
                0.0,
                ((0.1)
                    * (if (v_l7347_y) < ((self.v_mapIndex) / (132.0)) {
                        1.0
                    } else {
                        0.0
                    })),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        if pb::truth(
            (if (v_l7347_tgtDist) < (self.v_neighborhoodRadius) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l7347_tgtDist = ((((pb::round(((v_l7347_tgtDist) * (256.0)))) * (64.0))
                + (f64::from(pb::int(self.pb.random(100.0)) & pb::int(63.0))))
                + ((v_l7347_index) / (65536.0)));
            if pb::truth(
                (if (v_l7347_tgtDist)
                    < ((self.v_neighbors.clone()).get(f64::trunc(self.v_lastNeighbor)))
                {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let buf = self.v_neighbors.clone();
                    let key = f64::trunc(self.v_lastNeighbor);
                    let val = v_l7347_tgtDist;
                    buf.set(key, val)
                });
                let _ = ({
                    let items = self.v_neighbors.clone();
                    items.sort_by(|left, right| {
                        ({
                            let arg_0: f64 = left;
                            let arg_1: f64 = right;
                            self.f_orderNumbers(arg_0, arg_1)
                        })
                    });
                    f64::NAN
                });
                let _ = ({
                    self.pb.rgb(0.5, 0.5, 0.0);
                    f64::NAN
                });
            } else {
                let _ = ({
                    self.pb.rgb(0.3, 0.0, 0.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_restartSearch(&mut self) -> f64 {
        self.v_searchComplete = 0.0;
        self.v_neighborhoodCenter = 0.0;
        self.v_tgtColor = self.pb.random(1.0);
        let _ = ({
            let items = self.v_matches.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = self.v_emptySlot;
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        f64::NAN
    }
    fn f_setNeighborhoodMap(
        &mut self,
        mut v_l3132_pixelIndex: f64,
        mut v_l3132_neighborIndex: f64,
        mut v_l3132_value: f64,
    ) -> f64 {
        let mut v_l3132_offset: f64 = f64::NAN;
        let mut v_l3132_oldValue: f64 = f64::NAN;
        v_l3132_offset = f64::floor(
            ((((v_l3132_pixelIndex) * (self.v_numNeighbors)) + (v_l3132_neighborIndex)) / (2.0)),
        );
        v_l3132_oldValue = (self.v_neighborhoodMap.clone()).get(f64::trunc(v_l3132_offset));
        if pb::truth(f64::from(pb::int(v_l3132_neighborIndex) & pb::int(1.0))) {
            let _ = ({
                let buf = self.v_neighborhoodMap.clone();
                let key = f64::trunc(v_l3132_offset);
                let val = ((f64::trunc(v_l3132_oldValue)) + ((v_l3132_value) / (65536.0)));
                buf.set(key, val)
            });
        } else {
            let _ = ({
                let buf = self.v_neighborhoodMap.clone();
                let key = f64::trunc(v_l3132_offset);
                let val = ((pb::frac(v_l3132_oldValue)) + (f64::trunc(v_l3132_value)));
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_showNumberPalette(&mut self) -> f64 {
        return self.v_currentPalette;
        f64::NAN
    }
    fn f_shuffle(&mut self, mut v_l1363_arr: Buffer) -> f64 {
        let mut v_l1363_i: f64 = f64::NAN;
        let mut v_l1363_r: f64 = f64::NAN;
        let mut v_l1363_tmp: f64 = f64::NAN;
        v_l1363_i = (((v_l1363_arr.clone()).length()) - (1.0));
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1363_i;
                        v_l1363_i -= 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1363_i) > (0.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1363_r = f64::floor(self.pb.random(((v_l1363_i) + (1.0))));
                v_l1363_tmp = (v_l1363_arr.clone()).get(f64::trunc(v_l1363_i));
                let _ = ({
                    let buf = v_l1363_arr.clone();
                    let key = f64::trunc(v_l1363_i);
                    let val = (v_l1363_arr.clone()).get(f64::trunc(v_l1363_r));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l1363_arr.clone();
                    let key = f64::trunc(v_l1363_r);
                    let val = v_l1363_tmp;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_toggleAutoRedraw(&mut self, mut v_l2850_v: f64) -> f64 {
        self.v_autoRedraw = v_l2850_v;
        f64::NAN
    }
    fn f_triggerDraw(&mut self) -> f64 {
        if pb::truth(self.v_needsMapping) {
            return f64::NAN;
        }
        let _ = self.f_triggerRandomPalette();
        let _ = ({
            let items = self.v_pixels.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = (-(1.0));
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_pixelsDrawn = 0.0;
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_i) < (self.v_initialSeeds) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = self.f_triggerSeedPixel();
            }
        }
        let _ = self.f_restartSearch();
        self.v_redrawTimer = 0.0;
        f64::NAN
    }
    fn f_triggerRandomPalette(&mut self) -> f64 {
        self.v_currentPalette = f64::floor(
            ({
                let (__arg0,) = ((self.v_allPalettes.clone()).length(),);
                self.pb.random(__arg0)
            }),
        );
        let _ = ({
            self.palette =
                Some((self.v_allPalettes.clone()).row(f64::trunc(self.v_currentPalette)));
            f64::NAN
        });
        f64::NAN
    }
    fn f_triggerRemap(&mut self) -> f64 {
        let _ = ({
            let items = self.v_neighborhoodMap.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = self.v_emptySlot;
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = ({
            let items = self.v_pixels.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l1748_v = items.get(ix as f64);
                let mut v_l1748_i = ix as f64;
                let next = v_l1748_i;
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = ({
            let arg_0: Buffer = self.v_pixels.clone();
            self.f_shuffle(arg_0)
        });
        self.v_needsMapping = 1.0;
        self.v_mapIndex = (-(1.0));
        f64::NAN
    }
    fn f_triggerSeedPixel(&mut self) -> f64 {
        let mut v_l2112_i: f64 = f64::NAN;
        let mut v_l2112_index: f64 = f64::NAN;
        if pb::truth(
            (if (self.v_pixelsDrawn) >= (132.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        v_l2112_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2112_i;
                        v_l2112_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2112_i) < (100.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l2112_index = self.pb.random(132.0);
                if pb::truth(
                    (if ((self.v_pixels.clone()).get(f64::trunc(v_l2112_index))) == (-(1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = f64::trunc(v_l2112_index);
                        let val = self.pb.random(1.0);
                        buf.set(key, val)
                    });
                    let _ = ({
                        let old = self.v_pixelsDrawn;
                        self.v_pixelsDrawn += 1.0;
                        old
                    });
                    return f64::NAN;
                }
            }
        }
        f64::NAN
    }
}
