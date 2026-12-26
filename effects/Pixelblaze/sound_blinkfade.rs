// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/qEKGgN4vJeESmjZsN
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 18afa1cd3b01ea9e5633ed10198534f1e8172a3a7b7aa29562d2227d488e9d28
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
    id: "pixelblaze:18afa1cd3b01ea9e5633ed10198534f1e8172a3a7b7aa29562d2227d488e9d28",
    name: "sound - blinkfade",
    source: "Pixelblaze",
    sha256: Some("18afa1cd3b01ea9e5633ed10198534f1e8172a3a7b7aa29562d2227d488e9d28"),
    audio: true,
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
    v_brightnessFeedback: f64,
    v_energyAverage: f64,
    v_frequencyData: Buffer,
    v_hues: Buffer,
    v_i: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_pic: Buffer,
    v_sensitivity: f64,
    v_targetFill: f64,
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
        self.v_brightnessFeedback = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_i = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_targetFill = f64::NAN;
        self.v_v = f64::NAN;
        self.v_targetFill = 0.2;
        self.v_vals = Buffer::zeros(132.0);
        self.v_hues = Buffer::zeros(132.0);
        self.v_brightnessFeedback = 0.0;
        self.v_pic = self.f_makePIController(0.05, 0.15, 300.0, 0.0, 1000.0);
        self.v_sensitivity = 0.0;
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
        (
            self.v_frequencyData,
            self.v_energyAverage,
            self.v_maxFrequencyMagnitude,
            self.v_maxFrequency,
        ) = patterns::spectrum(ctx);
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
    fn f_beforeRender(&mut self, mut v_l561_delta: f64) -> f64 {
        self.v_sensitivity = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((self.v_targetFill) - ((self.v_brightnessFeedback) / (132.0)));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_brightnessFeedback = 0.0;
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
                    let val = ((buf.get(key))
                        - ((((0.005) * (v_l561_delta)) * (0.1))
                            + (f64::abs(
                                (((self.v_energyAverage) * (self.v_sensitivity)) / (5000.0)),
                            ))));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_vals.clone()).get(self.v_i)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_vals.clone();
                        let key = self.v_i;
                        let val = (((self.v_energyAverage) * (self.v_sensitivity))
                            * (self.pb.random(1.0)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_hues.clone();
                        let key = self.v_i;
                        let val = ((self.pb.time(0.07))
                            + ((pb::triangle(((self.v_maxFrequency) / (1000.0)))) * (0.2)));
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l433_pic: Buffer, mut v_l433_err: f64) -> f64 {
        let _ = ({
            let buf = v_l433_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l433_pic.clone()).get(2.0)) + (v_l433_err)),
                (v_l433_pic.clone()).get(3.0),
                (v_l433_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return ((((v_l433_pic.clone()).get(0.0)) * (v_l433_err))
            + (((v_l433_pic.clone()).get(1.0)) * ((v_l433_pic.clone()).get(2.0))));
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l268_kp: f64,
        mut v_l268_ki: f64,
        mut v_l268_start: f64,
        mut v_l268_min: f64,
        mut v_l268_max: f64,
    ) -> Buffer {
        let mut v_l268_pic: Buffer = Default::default();
        v_l268_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l268_pic.clone();
            let key = 0.0;
            let val = v_l268_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l268_pic.clone();
            let key = 1.0;
            let val = v_l268_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l268_pic.clone();
            let key = 2.0;
            let val = v_l268_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l268_pic.clone();
            let key = 3.0;
            let val = v_l268_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l268_pic.clone();
            let key = 4.0;
            let val = v_l268_max;
            buf.set(key, val)
        });
        return v_l268_pic.clone();
        Default::default()
    }
    fn f_render(&mut self, mut v_l970_index: f64) -> f64 {
        self.v_v = (((self.v_vals.clone()).get(v_l970_index)) * (3.0));
        self.v_v = ((self.v_v) * (self.v_v));
        self.v_brightnessFeedback = ((self.v_brightnessFeedback) + (pb::clamp(self.v_v, 0.0, 1.0)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = ((self.v_hues.clone()).get(v_l970_index), 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
