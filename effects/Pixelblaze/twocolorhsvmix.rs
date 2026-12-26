// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Ebr4WzbHRTaTibx2j
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Drew Macrae
// Source SHA-256: 4e2777c6edb2ef5e618ad0caee862ccec132c153d1bb755758a7fca619494e42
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
    id: "pixelblaze:4e2777c6edb2ef5e618ad0caee862ccec132c153d1bb755758a7fca619494e42",
    name: "TwoColorHSVMix",
    source: "Pixelblaze",
    sha256: Some("8a80e275e1e865e01492a2c26a538985eb39bedd729eebaf40449efba547fc71"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Period", "number", 0, 100, 50),
        Parameter::new("pb1", "Envelope", "number", 0, 100, 50),
        Parameter::new("pb2", "Primary hue", "number", 0, 100, 50),
        Parameter::new("pb3", "Secondary hue", "number", 0, 100, 50),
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
    v_e: f64,
    v_env: f64,
    v_h1: f64,
    v_h2: f64,
    v_livecount: f64,
    v_rate: f64,
    v_s1: f64,
    v_s2: f64,
    v_secondcolor: f64,
    v_smix: f64,
    v_t1: f64,
    v_timer: f64,
    v_v1: f64,
    v_v2: f64,
    v_vmix: f64,
    v_weight: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_e = f64::NAN;
        self.v_env = f64::NAN;
        self.v_h1 = f64::NAN;
        self.v_h2 = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_rate = f64::NAN;
        self.v_s1 = f64::NAN;
        self.v_s2 = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_smix = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v1 = f64::NAN;
        self.v_v2 = f64::NAN;
        self.v_vmix = f64::NAN;
        self.v_weight = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_rate = std::f64::consts::E;
        self.v_e = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderPeriod(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderEnvelope(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_hsvPickerPrimaryColor(arg_0, 1.0, 1.0)
        });
        let _ = ({
            let arg_0: f64 = ((((controls[3]) / (100.0)) + (0.5)) % (1.0));
            self.f_hsvPickerSecondaryColor(arg_0, 1.0, 1.0)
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
    fn f_beforeRender(&mut self, mut v_l1220_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = (self.v_rate,);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_emix(&mut self, mut v_l866_x: f64, mut v_l866_y: f64, mut v_l866_w: f64) -> f64 {
        if self.depth >= 16 || self.fuel == 0 {
            return f64::NAN;
        }
        self.fuel -= 1;
        self.depth += 1;
        let value = (|| {
            if pb::truth((if (v_l866_x) > (v_l866_y) { 1.0 } else { 0.0 })) {
                return ({
                    let arg_0: f64 = v_l866_y;
                    let arg_1: f64 = v_l866_x;
                    let arg_2: f64 = ((1.0) - (v_l866_w));
                    self.f_emix(arg_0, arg_1, arg_2)
                });
            }
            return (((((v_l866_x) + (1.0)) * ((1.0) - (v_l866_w))) + ((v_l866_y) * (v_l866_w)))
                % (1.0));
            f64::NAN
        })();
        self.depth -= 1;
        value
    }
    fn f_hmix(&mut self, mut v_l1053_x: f64, mut v_l1053_y: f64, mut v_l1053_w: f64) -> f64 {
        if pb::truth(
            (if (f64::abs(((v_l1053_x) - (v_l1053_y)))) > (0.5) {
                1.0
            } else {
                0.0
            }),
        ) {
            return ({
                let arg_0: f64 = v_l1053_x;
                let arg_1: f64 = v_l1053_y;
                let arg_2: f64 = v_l1053_w;
                self.f_emix(arg_0, arg_1, arg_2)
            });
        }
        return pb::mix(v_l1053_x, v_l1053_y, v_l1053_w);
        f64::NAN
    }
    fn f_hsvPickerPrimaryColor(
        &mut self,
        mut v_l497_h: f64,
        mut v_l497_s: f64,
        mut v_l497_v: f64,
    ) -> f64 {
        self.v_h1 = v_l497_h;
        self.v_s1 = v_l497_s;
        self.v_v1 = v_l497_v;
        f64::NAN
    }
    fn f_hsvPickerSecondaryColor(
        &mut self,
        mut v_l567_h: f64,
        mut v_l567_s: f64,
        mut v_l567_v: f64,
    ) -> f64 {
        self.v_h2 = v_l567_h;
        self.v_s2 = v_l567_s;
        self.v_v2 = v_l567_v;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1362_index: f64) -> f64 {
        self.v_weight = wave(((((v_l1362_index) / (132.0)) + (self.v_t1)) % (1.0)));
        self.v_env = ({
            let (__x, __y): (f64, f64) = (
                f64::sin(((((v_l1362_index) + (1.0)) / ((132.0) + (1.0))) * (PI))),
                self.v_e,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        self.v_vmix = pb::mix(self.v_v1, self.v_v2, self.v_weight);
        self.v_smix = pb::mix(self.v_s1, self.v_s2, self.v_weight);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = self.v_h1;
                    let arg_1: f64 = self.v_h2;
                    let arg_2: f64 = self.v_weight;
                    self.f_hmix(arg_0, arg_1, arg_2)
                }),
                self.v_smix,
                ((self.v_env) * (self.v_vmix)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderEnvelope(&mut self, mut v_l1323_v: f64) -> f64 {
        self.v_e = v_l1323_v;
        f64::NAN
    }
    fn f_sliderPeriod(&mut self, mut v_l1164_v: f64) -> f64 {
        self.v_rate = ({
            let (__x, __y): (f64, f64) = (std::f64::consts::E, (((v_l1164_v) - (0.5)) * (10.0)));
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        f64::NAN
    }
}
