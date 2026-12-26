// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/sEnLA7DKfxKPdZS48
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 5781a27e4bb1ba75c53ddc64a2e90f0748d1be45e071dcd59864fb0a677a2233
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
    id: "pixelblaze:5781a27e4bb1ba75c53ddc64a2e90f0748d1be45e071dcd59864fb0a677a2233",
    name: "Christmas Lights",
    source: "Pixelblaze",
    sha256: Some("5781a27e4bb1ba75c53ddc64a2e90f0748d1be45e071dcd59864fb0a677a2233"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Ticks", "number", 0, 100, 50),
    ],
    create: || Box::new(Pattern::<Kernel>::new(false)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_offset: f64,
    v_ticks: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_offset = f64::NAN;
        self.v_ticks = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_offset = 0.0;
        self.v_timer = 0.0;
        self.v_ticks = 0.5;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderTicks(arg_0)
        });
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
    fn f_beforeRender(&mut self, mut v_l186_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l186_delta));
        if pb::truth(
            (if (self.v_timer) > ((self.v_ticks) * (10000.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_timer = 0.0;
            self.v_offset = ((self.v_offset) + (1.0));
            if pb::truth((if (self.v_offset) == (6.0) { 1.0 } else { 0.0 })) {
                self.v_offset = 0.0;
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l348_index: f64) -> f64 {
        v_l348_index = ((v_l348_index) - (self.v_offset));
        if pb::truth(
            (if ((v_l348_index) % (2.0)) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
        }
        if pb::truth(
            (if ((v_l348_index) % (6.0)) == (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(1.0, 0.0, 0.0);
                f64::NAN
            });
        }
        if pb::truth(
            (if ((v_l348_index) % (6.0)) == (3.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.0, 1.0, 0.0);
                f64::NAN
            });
        }
        if pb::truth(
            (if ((v_l348_index) % (6.0)) == (5.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(1.0, 1.0, 1.0);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderTicks(&mut self, mut v_l142_v: f64) -> f64 {
        self.v_ticks = v_l142_v;
        f64::NAN
    }
}
