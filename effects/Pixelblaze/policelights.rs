// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/2riJoFnGwt5TmWSet
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 63e4062d04b9e2594e09a115b7d3b89cc80f985f31ef686e18cc9ce190afc7b0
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
    id: "pixelblaze:63e4062d04b9e2594e09a115b7d3b89cc80f985f31ef686e18cc9ce190afc7b0",
    name: "policeLights",
    source: "Pixelblaze",
    sha256: Some("c6eb0c2df1fadd7c8a84e2b8a57361c605262375ebbe792c19b36709a4f0c6b3"),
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
    v_blinkrate: f64,
    v_blocksize: f64,
    v_color: f64,
    v_firstcolor: f64,
    v_livecount: f64,
    v_secondcolor: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_blinkrate = f64::NAN;
        self.v_blocksize = f64::NAN;
        self.v_color = f64::NAN;
        self.v_firstcolor = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_firstcolor = 1.0;
        self.v_timer = 0.0;
        self.v_blinkrate = 200.0;
        self.v_blocksize = 10.0;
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
    fn f_beforeRender(&mut self, mut v_l240_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l240_delta));
        if pb::truth(
            (if (self.v_timer) > (self.v_blinkrate) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_timer = 0.0;
            if pb::truth(
                (if (self.v_firstcolor) == (1.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_firstcolor = 0.7;
                self.v_secondcolor = 1.0;
            } else {
                self.v_firstcolor = 1.0;
                self.v_secondcolor = 0.7;
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l484_index: f64) -> f64 {
        if pb::truth(f64::from(
            pb::int(((v_l484_index) / (self.v_blocksize))) & pb::int(1.0),
        )) {
            self.v_color = self.v_firstcolor;
        } else {
            self.v_color = self.v_secondcolor;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_color, 1.0, 1.0);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
