// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dYx8hx5965T6smBq8
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 701fdb26bad286e1d8a9d514ec0339960e21df1f1962506a135f53be252aae01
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
    id: "pixelblaze:701fdb26bad286e1d8a9d514ec0339960e21df1f1962506a135f53be252aae01",
    name: "Emoji Animation #2",
    source: "Pixelblaze",
    sha256: Some("701fdb26bad286e1d8a9d514ec0339960e21df1f1962506a135f53be252aae01"),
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
    v_Amax: f64,
    v_B: f64,
    v_Bmax: f64,
    v_Riris: f64,
    v_asymmetricEyes: f64,
    v_blink: f64,
    v_blinkInterval: f64,
    v_blinkLength: f64,
    v_blinkPhase: f64,
    v_eyePersonality: f64,
    v_frameDuration: f64,
    v_frameIndex: f64,
    v_frameTime: f64,
    v_frames: Tensor,
    v_irisHue: f64,
    v_irisSat: f64,
    v_lineThreshold: f64,
    v_midIris: f64,
    v_move: f64,
    v_moveDir: f64,
    v_moveInterval: f64,
    v_moveLength: f64,
    v_movePhase: f64,
    v_neyes: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_Amax = f64::NAN;
        self.v_B = f64::NAN;
        self.v_Bmax = f64::NAN;
        self.v_Riris = f64::NAN;
        self.v_asymmetricEyes = f64::NAN;
        self.v_blink = f64::NAN;
        self.v_blinkInterval = f64::NAN;
        self.v_blinkLength = f64::NAN;
        self.v_blinkPhase = f64::NAN;
        self.v_eyePersonality = f64::NAN;
        self.v_frameDuration = f64::NAN;
        self.v_frameIndex = f64::NAN;
        self.v_frameTime = f64::NAN;
        self.v_irisHue = f64::NAN;
        self.v_irisSat = f64::NAN;
        self.v_lineThreshold = f64::NAN;
        self.v_midIris = f64::NAN;
        self.v_move = f64::NAN;
        self.v_moveDir = f64::NAN;
        self.v_moveInterval = f64::NAN;
        self.v_moveLength = f64::NAN;
        self.v_movePhase = f64::NAN;
        self.v_neyes = f64::NAN;
        self.v_frames = Tensor::from_vec(vec![
            Volume::from_vec(vec![
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 255.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
            ]),
            Volume::from_vec(vec![
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 255.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
            ]),
            Volume::from_vec(vec![
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
                Grid::from_vec(vec![
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![255.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                    Buffer::from_vec(vec![0.0, 0.0, 0.0]),
                ]),
            ]),
        ]);
        self.v_frameIndex = 0.0;
        self.v_frameTime = 0.0;
        self.v_frameDuration = 800.0;
        self.v_neyes = 2.0;
        self.v_Amax = 0.5;
        self.v_Bmax = 0.2;
        self.v_Riris = 0.12;
        self.v_lineThreshold = 0.07;
        self.v_irisHue = 0.33;
        self.v_irisSat = 1.0;
        self.v_blinkInterval = 2.0;
        self.v_blinkLength = 0.5;
        self.v_moveInterval = 1.1;
        self.v_moveLength = 0.3;
        self.v_eyePersonality = 0.0;
        self.v_asymmetricEyes = 0.0;
        self.v_blink = 0.0;
        self.v_blinkPhase = 0.0;
        self.v_move = 0.0;
        self.v_movePhase = 0.0;
        self.v_moveDir = 1.0;
        self.v_midIris = 0.0;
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
    fn f_applyPersonality(&mut self) -> f64 {
        if pb::truth(
            (if (self.v_eyePersonality) == (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_Bmax = ((self.v_Bmax) * (0.7));
            self.v_blinkInterval = ((self.v_blinkInterval) * (0.5));
            self.v_moveInterval = ((self.v_moveInterval) * (2.0));
        } else {
            if pb::truth(
                (if (self.v_eyePersonality) == (2.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_Bmax = ((self.v_Bmax) * (1.3));
                self.v_blinkInterval = ((self.v_blinkInterval) * (2.0));
                self.v_moveInterval = ((self.v_moveInterval) * (0.5));
            } else {
                if pb::truth(
                    (if (self.v_eyePersonality) == (3.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_blinkInterval = ((self.v_blinkInterval) * (0.3));
                    self.v_moveInterval = ((self.v_moveInterval) * (0.3));
                    self.v_moveLength = ((self.v_moveLength) * (0.5));
                }
            }
        }
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l10438_delta: f64) -> f64 {
        self.v_frameTime = ((self.v_frameTime) + (v_l10438_delta));
        if pb::truth(
            (if (self.v_frameTime) >= (self.v_frameDuration) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_frameTime = 0.0;
            self.v_frameIndex =
                (((self.v_frameIndex) + (1.0)) % ((self.v_frames.clone()).length()));
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_blinkPhase) == (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_movePhase) == (0.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = self.f_applyPersonality();
        }
        self.v_movePhase = ((self.v_movePhase) + ((v_l10438_delta) / (1000.0)));
        if pb::truth(self.v_move) {
            if pb::truth(
                (if (self.v_movePhase) > (self.v_moveLength) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_movePhase = 0.0;
                self.v_move = 0.0;
                self.v_moveInterval = ((0.2) + (self.pb.random(0.7)));
            }
            self.v_midIris = (((self.v_moveDir) * ((wave(self.v_movePhase)) - (0.5))) / (2.0));
        } else {
            if pb::truth(
                (if (self.v_movePhase) > (self.v_moveInterval) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_movePhase = 0.0;
                self.v_moveDir = (if pb::truth(
                    (if (self.pb.random(1.0)) > (0.5) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    1.0
                } else {
                    (-(1.0))
                });
                self.v_move = 1.0;
            }
            self.v_midIris = 0.0;
        }
        self.v_blinkPhase = ((self.v_blinkPhase) + ((v_l10438_delta) / (1000.0)));
        if pb::truth(self.v_blink) {
            if pb::truth(
                (if (self.v_blinkPhase) > (self.v_blinkLength) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_blinkPhase = 0.0;
                self.v_blink = 0.0;
                self.v_blinkInterval = ((1.0) + (self.pb.random(1.0)));
            } else {
                self.v_B = pb::clamp(
                    ((self.v_B)
                        * (wave(((0.5) + ((self.v_blinkPhase) / ((2.0) * (self.v_blinkLength))))))),
                    0.05,
                    self.v_Bmax,
                );
            }
        } else {
            self.v_B = self.v_Bmax;
            if pb::truth(
                (if (self.v_blinkPhase) > (self.v_blinkInterval) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_blinkPhase = 0.0;
                self.v_blink = 1.0;
            }
        }
        f64::NAN
    }
    fn f_ellipseY(&mut self, mut v_l9487_x: f64, mut v_l9487_a: f64, mut v_l9487_b: f64) -> f64 {
        return ((v_l9487_b)
            * (f64::sqrt(((1.0) - (((v_l9487_x) * (v_l9487_x)) / ((v_l9487_a) * (v_l9487_a)))))));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l12161_index: f64,
        mut v_l12161_x0: f64,
        mut v_l12161_y0: f64,
    ) -> f64 {
        let mut v_l12161_b: f64 = f64::NAN;
        let mut v_l12161_brightness: f64 = f64::NAN;
        let mut v_l12161_currentAmax: f64 = f64::NAN;
        let mut v_l12161_currentRiris: f64 = f64::NAN;
        let mut v_l12161_dIris: f64 = f64::NAN;
        let mut v_l12161_dscale: f64 = f64::NAN;
        let mut v_l12161_g: f64 = f64::NAN;
        let mut v_l12161_ix: f64 = f64::NAN;
        let mut v_l12161_iy: f64 = f64::NAN;
        let mut v_l12161_pxCur: Buffer = Default::default();
        let mut v_l12161_r: f64 = f64::NAN;
        let mut v_l12161_v: f64 = f64::NAN;
        let mut v_l12161_val: f64 = f64::NAN;
        let mut v_l12161_x: f64 = f64::NAN;
        let mut v_l12161_y: f64 = f64::NAN;
        v_l12161_x = (((v_l12161_x0) - (0.5)) * (self.v_neyes));
        if pb::truth((if (self.v_neyes) > (1.0) { 1.0 } else { 0.0 })) {
            v_l12161_x = ((v_l12161_x)
                + (if pb::truth((if (v_l12161_x) > (0.0) { 1.0 } else { 0.0 })) {
                    (-(0.5))
                } else {
                    0.5
                }));
        }
        v_l12161_y = ((v_l12161_y0) - (0.5));
        v_l12161_currentRiris = self.v_Riris;
        v_l12161_currentAmax = self.v_Amax;
        if pb::truth(
            ({
                let __lhs = (if (self.v_asymmetricEyes) > (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l12161_x) > (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l12161_currentRiris = ((v_l12161_currentRiris) * (0.8));
            v_l12161_currentAmax = ((v_l12161_currentAmax) * (0.9));
        }
        v_l12161_dIris = hypot(
            (((self.v_midIris) - (v_l12161_x)) / (self.v_neyes)),
            v_l12161_y,
        );
        v_l12161_dscale = hypot(
            ((v_l12161_x) / (v_l12161_currentAmax)),
            ((v_l12161_y) / (self.v_B)),
        );
        v_l12161_v = 0.0;
        if pb::truth(
            ({
                let __lhs = (if !pb::truth(self.v_blink) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (v_l12161_dIris) < (v_l12161_currentRiris) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l12161_v = ((v_l12161_dIris) / (v_l12161_currentRiris));
            v_l12161_brightness = ((v_l12161_v) * (v_l12161_v));
            let _ = ({
                let (__arg0, __arg1, __arg2) =
                    (self.v_irisHue, self.v_irisSat, v_l12161_brightness);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth((if (v_l12161_dscale) < (1.0) { 1.0 } else { 0.0 })) {
                v_l12161_v = max(
                    ((v_l12161_dscale) - (self.v_lineThreshold)),
                    self.v_lineThreshold,
                );
                v_l12161_val = (((v_l12161_v) * (v_l12161_v)) * (v_l12161_v));
                v_l12161_val = ((v_l12161_val) * (v_l12161_val));
                let _ = ({
                    self.pb.rgb(v_l12161_val, v_l12161_val, v_l12161_val);
                    f64::NAN
                });
            } else {
                v_l12161_ix = pb::clamp(f64::floor(((v_l12161_x0) * (16.0))), 0.0, 15.0);
                v_l12161_iy = pb::clamp(f64::floor(((v_l12161_y0) * (16.0))), 0.0, 15.0);
                v_l12161_pxCur = (((self.v_frames.clone()).row(self.v_frameIndex))
                    .row(v_l12161_iy))
                .row(v_l12161_ix);
                v_l12161_r = (v_l12161_pxCur.clone()).get(0.0);
                v_l12161_g = (v_l12161_pxCur.clone()).get(1.0);
                v_l12161_b = (v_l12161_pxCur.clone()).get(2.0);
                let _ = ({
                    self.pb.rgb(
                        ((v_l12161_r) / (255.0)),
                        ((v_l12161_g) / (255.0)),
                        ((v_l12161_b) / (255.0)),
                    );
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
}
