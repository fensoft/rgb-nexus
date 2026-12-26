// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/8gjB89jqQojktXgc4
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 7dc59bcef655dd85d3a5c0b0f7ed40c412d0e80ff80ade45af97fd7db037a55a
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
    id: "pixelblaze:7dc59bcef655dd85d3a5c0b0f7ed40c412d0e80ff80ade45af97fd7db037a55a",
    name: "sparks",
    source: "Pixelblaze",
    sha256: Some("7d43e32d5a7fb7e92210ed1dd2af85e67712556565fbfc8bddbd54def533f1d4"),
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
    v_friction: f64,
    v_i: f64,
    v_livecount: f64,
    v_numSparks: f64,
    v_pixels: Buffer,
    v_secondcolor: f64,
    v_sparkX: Buffer,
    v_sparks: Buffer,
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
        self.v_friction = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_numSparks = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_numSparks = 20.0;
        self.v_friction = ((1.0) / (132.0));
        self.v_sparks = Buffer::zeros(self.v_numSparks);
        self.v_sparkX = Buffer::zeros(self.v_numSparks);
        self.v_pixels = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l127_delta: f64) -> f64 {
        v_l127_delta = ((v_l127_delta) * (0.1));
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
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(self.v_i);
                    let val = (((self.v_pixels.clone()).get(f64::trunc(self.v_i))) * (0.2));
                    buf.set(key, val)
                });
            }
        }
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
                    (if (self.v_i) < (self.v_numSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_sparks.clone()).get(f64::trunc(self.v_i))) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = ((1.0) + (self.pb.random(0.4)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = f64::trunc(self.v_i);
                        let val = self.pb.random(5.0);
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key)) - ((self.v_friction) * (v_l127_delta)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key))
                        + ((((self.v_sparks.clone()).get(f64::trunc(self.v_i)))
                            * ((self.v_sparks.clone()).get(f64::trunc(self.v_i))))
                            * (v_l127_delta)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_sparkX.clone()).get(f64::trunc(self.v_i))) > (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc((self.v_sparkX.clone()).get(f64::trunc(self.v_i)));
                    let val =
                        ((buf.get(key)) + ((self.v_sparks.clone()).get(f64::trunc(self.v_i))));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l757_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(f64::trunc(v_l757_index));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                0.02,
                ((1.1) - ((self.v_v) * (self.v_v))),
                ((self.v_v) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
