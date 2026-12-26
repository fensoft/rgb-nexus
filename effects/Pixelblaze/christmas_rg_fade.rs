// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/JrF3tFojCMTpmAp3q
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 501d3727d5ee027a01d8c03113750f041dbde583637a945b89269990556929cf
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
    id: "pixelblaze:501d3727d5ee027a01d8c03113750f041dbde583637a945b89269990556929cf",
    name: "Christmas RG Fade",
    source: "Pixelblaze",
    sha256: Some("501d3727d5ee027a01d8c03113750f041dbde583637a945b89269990556929cf"),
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
    v_green: f64,
    v_hues: Buffer,
    v_i: f64,
    v_red: f64,
    v_v: f64,
    v_vals: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_green = f64::NAN;
        self.v_i = f64::NAN;
        self.v_red = f64::NAN;
        self.v_v = f64::NAN;
        self.v_vals = Buffer::zeros(132.0);
        self.v_hues = Buffer::zeros(132.0);
        self.v_green = 1.0;
        self.v_red = 0.33;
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
    fn f_beforeRender(&mut self, mut v_l83_delta: f64) -> f64 {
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_vals.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) - (((0.002) * (v_l83_delta)) * (0.1)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_vals.clone()).get(self.v_i)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    if pb::truth(
                        (if (self.pb.random(1.0)) > (0.5) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_hues.clone();
                            let key = self.v_i;
                            let val = self.v_red;
                            buf.set(key, val)
                        });
                    } else {
                        let _ = ({
                            let buf = self.v_hues.clone();
                            let key = self.v_i;
                            let val = self.v_green;
                            buf.set(key, val)
                        });
                    }
                    let _ = ({
                        let buf = self.v_vals.clone();
                        let key = self.v_i;
                        let val = self.pb.random(1.0);
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l399_index: f64) -> f64 {
        self.v_v =
            (((self.v_vals.clone()).get(v_l399_index)) * ((self.v_vals.clone()).get(v_l399_index)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = ((self.v_hues.clone()).get(v_l399_index), 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
