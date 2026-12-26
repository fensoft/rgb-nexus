// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/cGFZd6F5W8m7jqYT4
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 28eb3adffb14b7feabc34e1da2558f77e5c1bbf0ddff5709aeaf14c6d85eb790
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
    id: "pixelblaze:28eb3adffb14b7feabc34e1da2558f77e5c1bbf0ddff5709aeaf14c6d85eb790",
    name: "Example - Button w/ debounce",
    source: "Pixelblaze",
    sha256: Some("ea281c05df4778c195ee1b89cf6596ee7e0ec431b06d1ba70c5475d0b1f0330c"),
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
    v_buttonPin: f64,
    v_debounceTimer: f64,
    v_h: f64,
    v_lastButtonState: f64,
    v_livecount: f64,
    v_mode: f64,
    v_numModes: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_timer: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_buttonPin = f64::NAN;
        self.v_debounceTimer = f64::NAN;
        self.v_h = f64::NAN;
        self.v_lastButtonState = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_buttonPin = 4.0;
        self.v_debounceTimer = 0.0;
        self.v_lastButtonState = 1.0;
        self.v_mode = 0.0;
        self.v_numModes = 3.0;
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l268_delta: f64) -> f64 {
        let mut v_l268_newState: f64 = f64::NAN;
        v_l268_newState = ((1.0) - (self.pb.button_pressed()));
        if pb::truth(
            (if (v_l268_newState) == (self.v_lastButtonState) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_debounceTimer = 0.0;
        } else {
            self.v_debounceTimer = ((self.v_debounceTimer) + (v_l268_delta));
        }
        if pb::truth(
            (if (self.v_debounceTimer) > (50.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_lastButtonState = v_l268_newState;
            if pb::truth((if (v_l268_newState) == (0.0) { 1.0 } else { 0.0 })) {
                self.v_mode = (((self.v_mode) + (1.0)) % (self.v_numModes));
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l819_index: f64) -> f64 {
        self.v_h = ((self.v_mode) / (self.v_numModes));
        self.v_s = 1.0;
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
