// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/mRZyfhf2YgGYP54wq
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 03aab6f83cde2ce7a6908240893653db3a66f4ad023af745e902c2312d5446e4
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
    id: "pixelblaze:03aab6f83cde2ce7a6908240893653db3a66f4ad023af745e902c2312d5446e4",
    name: "twinkle",
    source: "Pixelblaze",
    sha256: Some("2e68525a0ba2d29a649c30cc8dd2ceefee60cf0c8e554acd9ea95d361e89e5bb"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Hue High", "number", 0, 100, 50),
        Parameter::new("pb1", "Hue Lo", "number", 0, 100, 50),
        Parameter::new("pb2", "Saturation", "number", 0, 100, 50),
        Parameter::new("pb3", "On Rate", "number", 0, 100, 50),
        Parameter::new("pb4", "Decay Speed", "number", 0, 100, 50),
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
    v_asize: f64,
    v_decay: f64,
    v_highval: f64,
    v_hues: Buffer,
    v_intens: Buffer,
    v_loval: f64,
    v_pos: f64,
    v_rateval: f64,
    v_satval: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_asize = f64::NAN;
        self.v_decay = f64::NAN;
        self.v_highval = f64::NAN;
        self.v_loval = f64::NAN;
        self.v_pos = f64::NAN;
        self.v_rateval = f64::NAN;
        self.v_satval = f64::NAN;
        self.v_x = f64::NAN;
        self.v_asize = 250.0;
        self.v_hues = Buffer::zeros(self.v_asize);
        self.v_intens = Buffer::zeros(self.v_asize);
        self.v_highval = 1.0;
        self.v_loval = 0.0;
        self.v_satval = 1.0;
        self.v_decay = 0.5;
        self.v_rateval = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderHueHigh(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderHueLo(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSaturation(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderOnRate(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderDecaySpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l391_delta: f64) -> f64 {
        let _ = ({
            self.v_x = 0.0;
            self.v_x
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_x;
                        self.v_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_x) < (self.v_asize) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_intens.clone();
                    let key = self.v_x;
                    let val = ((buf.get(key)) - (((self.v_decay) / (10.0)) + (0.007)));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_x = 0.0;
            self.v_x
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_x;
                        self.v_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_x) < (self.v_rateval) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_pos = f64::floor(
                    ({
                        let (__arg0,) = (self.v_asize,);
                        self.pb.random(__arg0)
                    }),
                );
                let _ = ({
                    let buf = self.v_intens.clone();
                    let key = self.v_pos;
                    let val = 1.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_hues.clone();
                    let key = self.v_pos;
                    let val = (({
                        let (__arg0,) = (max(((self.v_highval) - (self.v_loval)), 0.0),);
                        self.pb.random(__arg0)
                    }) + (self.v_loval));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l629_index: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_hues.clone()).get(((v_l629_index) % (self.v_asize))),
                self.v_satval,
                (self.v_intens.clone()).get(((v_l629_index) % (self.v_asize))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderDecaySpeed(&mut self, mut v_l339_v: f64) -> f64 {
        self.v_decay = v_l339_v;
        f64::NAN
    }
    fn f_sliderHueHigh(&mut self, mut v_l121_v: f64) -> f64 {
        self.v_highval = v_l121_v;
        f64::NAN
    }
    fn f_sliderHueLo(&mut self, mut v_l172_v: f64) -> f64 {
        self.v_loval = v_l172_v;
        f64::NAN
    }
    fn f_sliderOnRate(&mut self, mut v_l278_v: f64) -> f64 {
        self.v_rateval = ((f64::floor(((v_l278_v) * (5.0)))) + (1.0));
        f64::NAN
    }
    fn f_sliderSaturation(&mut self, mut v_l219_v: f64) -> f64 {
        self.v_satval = (((v_l219_v) / (2.0)) + (0.5));
        f64::NAN
    }
}
