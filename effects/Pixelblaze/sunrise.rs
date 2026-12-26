// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/GCwuPigteHfPT4nAT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: HedgeHawk
// Source SHA-256: 1bc7246e5fc5214258961bc5a5e549a39d41390e52d62f16b658245b5b25aa50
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
    id: "pixelblaze:1bc7246e5fc5214258961bc5a5e549a39d41390e52d62f16b658245b5b25aa50",
    name: "Sunrise",
    source: "Pixelblaze",
    sha256: Some("b078ae9a3becf47b75e444bf6ec96a4d65ab77eef46b2767aeb267f52851fab1"),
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
    v_altBrightness: f64,
    v_color: f64,
    v_disableAltMode: f64,
    v_idx: f64,
    v_livecount: f64,
    v_risetime: f64,
    v_secondcolor: f64,
    v_speedup: f64,
    v_t: f64,
    v_t0: f64,
    v_t1: f64,
    v_t2: f64,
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
        self.v_altBrightness = f64::NAN;
        self.v_color = f64::NAN;
        self.v_disableAltMode = f64::NAN;
        self.v_idx = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_risetime = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speedup = f64::NAN;
        self.v_t = f64::NAN;
        self.v_t0 = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_disableAltMode = 1.0;
        self.v_speedup = 100.0;
        self.v_risetime = ((9.15) / (self.v_speedup));
        self.v_color = 0.02;
        self.v_altBrightness = 0.3;
        self.v_t0 = ({
            let (__arg0,) = (self.v_risetime,);
            self.pb.time(__arg0)
        });
        self.v_t1 = 0.0;
        self.v_t2 = 0.0;
        self.v_t = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l1105_delta: f64) -> f64 {
        self.v_t = ((((1.0)
            + ({
                let (__arg0,) = (self.v_risetime,);
                self.pb.time(__arg0)
            }))
            - (self.v_t0))
            % (1.0));
        self.v_t1 = max(self.v_t1, pb::clamp(((2.0) * (self.v_t)), 0.0, 1.0));
        self.v_t2 = max(
            self.v_t2,
            pb::clamp((((2.0) * (self.v_t)) - (1.0)), 0.0, 1.0),
        );
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1541_index: f64) -> f64 {
        if pb::truth(self.v_disableAltMode) {
            self.v_idx = ((v_l1541_index) / (132.0));
            if pb::truth((if (self.v_t2) == (0.0) { 1.0 } else { 0.0 })) {
                self.v_v = pb::clamp(
                    (((-(1.0)) + (pb::triangle(self.v_idx))) + ((2.0) * (self.v_t1))),
                    0.0,
                    1.0,
                );
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (self.v_color, 1.0, self.v_v);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                self.v_v = pb::clamp(
                    (((-(1.0)) + (pb::triangle(self.v_idx))) + ((2.0) * (self.v_t2))),
                    0.0,
                    1.0,
                );
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (self.v_color, ((1.0) - (self.v_v)), 1.0);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_color, 1.0, self.v_altBrightness);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
