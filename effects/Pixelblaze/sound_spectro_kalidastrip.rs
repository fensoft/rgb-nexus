// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/TQMWygxoH8bnpZMWf
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ccf233c94337cc34febf3bcaed49ca78c5b399c23322a08fc097552a4c3f6476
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
    id: "pixelblaze:ccf233c94337cc34febf3bcaed49ca78c5b399c23322a08fc097552a4c3f6476",
    name: "sound - spectro kalidastrip",
    source: "Pixelblaze",
    sha256: Some("ccf233c94337cc34febf3bcaed49ca78c5b399c23322a08fc097552a4c3f6476"),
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
    v_averageWindowMs: f64,
    v_averages: Buffer,
    v_brightnessFeedback: f64,
    v_dw: f64,
    v_energyAverage: f64,
    v_frequencyData: Buffer,
    v_i: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_pic: Buffer,
    v_pixels: Buffer,
    v_sensitivity: f64,
    v_speed: f64,
    v_t1: f64,
    v_targetFill: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_averageWindowMs = f64::NAN;
        self.v_brightnessFeedback = f64::NAN;
        self.v_dw = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_i = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_targetFill = f64::NAN;
        self.v_averageWindowMs = 1500.0;
        self.v_speed = 0.03;
        self.v_targetFill = 0.2;
        self.v_brightnessFeedback = 0.0;
        self.v_averages = Buffer::zeros(32.0);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_pic = self.f_makePIController(0.2, 0.15, 30.0, 0.0, 400.0);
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
    fn f_arrayLerp(&mut self, mut v_l924_a: Buffer, mut v_l924_i: f64) -> f64 {
        let mut v_l924_iceil: f64 = f64::NAN;
        let mut v_l924_ifloor: f64 = f64::NAN;
        let mut v_l924_ratio: f64 = f64::NAN;
        v_l924_ifloor = f64::floor(v_l924_i);
        v_l924_iceil = f64::ceil(v_l924_i);
        v_l924_ratio = ((v_l924_i) - (v_l924_ifloor));
        return ((((v_l924_a.clone()).get(v_l924_ifloor)) * ((1.0) - (v_l924_ratio)))
            + (((v_l924_a.clone()).get(v_l924_iceil)) * (v_l924_ratio)));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l556_delta: f64) -> f64 {
        self.v_sensitivity = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((self.v_targetFill) - ((self.v_brightnessFeedback) / (132.0)));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_brightnessFeedback = 0.0;
        self.v_t1 = ({
            let (__arg0,) = (self.v_speed,);
            self.pb.time(__arg0)
        });
        self.v_dw = ((v_l556_delta) / (self.v_averageWindowMs));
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
                if !pb::truth((if (self.v_i) < (32.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_averages.clone();
                    let key = self.v_i;
                    let val = max(
                        0.0001,
                        ((((self.v_averages.clone()).get(self.v_i)) * ((1.0) - (self.v_dw)))
                            + ((((self.v_frequencyData.clone()).get(self.v_i)) * (self.v_dw))
                                * (self.v_sensitivity))),
                    );
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l428_pic: Buffer, mut v_l428_err: f64) -> f64 {
        let _ = ({
            let buf = v_l428_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l428_pic.clone()).get(2.0)) + (v_l428_err)),
                (v_l428_pic.clone()).get(3.0),
                (v_l428_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return ((((v_l428_pic.clone()).get(0.0)) * (v_l428_err))
            + (((v_l428_pic.clone()).get(1.0)) * ((v_l428_pic.clone()).get(2.0))));
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l263_kp: f64,
        mut v_l263_ki: f64,
        mut v_l263_start: f64,
        mut v_l263_min: f64,
        mut v_l263_max: f64,
    ) -> Buffer {
        let mut v_l263_pic: Buffer = Default::default();
        v_l263_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l263_pic.clone();
            let key = 0.0;
            let val = v_l263_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l263_pic.clone();
            let key = 1.0;
            let val = v_l263_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l263_pic.clone();
            let key = 2.0;
            let val = v_l263_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l263_pic.clone();
            let key = 3.0;
            let val = v_l263_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l263_pic.clone();
            let key = 4.0;
            let val = v_l263_max;
            buf.set(key, val)
        });
        return v_l263_pic.clone();
        Default::default()
    }
    fn f_render(&mut self, mut v_l1094_index: f64) -> f64 {
        let mut v_l1094_h: f64 = f64::NAN;
        let mut v_l1094_i: f64 = f64::NAN;
        let mut v_l1094_s: f64 = f64::NAN;
        let mut v_l1094_v: f64 = f64::NAN;
        let mut v_l1094_x: f64 = f64::NAN;
        let mut v_l1094_y: f64 = f64::NAN;
        v_l1094_i =
            ((pb::triangle(((pb::triangle((((v_l1094_index) / (132.0)) * (2.0)))) + (self.v_t1))))
                * (31.0));
        v_l1094_v = ((((({
            let arg_0: Buffer = self.v_frequencyData.clone();
            let arg_1: f64 = v_l1094_i;
            self.f_arrayLerp(arg_0, arg_1)
        }) * (4.0))
            - ({
                let arg_0: Buffer = self.v_averages.clone();
                let arg_1: f64 = v_l1094_i;
                self.f_arrayLerp(arg_0, arg_1)
            }))
            * (self.v_sensitivity))
            * ((({
                let arg_0: Buffer = self.v_averages.clone();
                let arg_1: f64 = v_l1094_i;
                self.f_arrayLerp(arg_0, arg_1)
            }) * (1000.0))
                + (0.5)));
        v_l1094_h = (((v_l1094_i) / (31.0)) + (((v_l1094_index) / (132.0)) / (4.0)));
        v_l1094_v = (if pb::truth((if (v_l1094_v) > (0.0) { 1.0 } else { 0.0 })) {
            ((v_l1094_v) * (v_l1094_v))
        } else {
            0.0
        });
        v_l1094_s = ((2.0) - (v_l1094_v));
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = v_l1094_index;
            let val = ((((self.v_pixels.clone()).get(v_l1094_index)) * (0.75)) + (v_l1094_v));
            buf.set(key, val)
        });
        v_l1094_v = (self.v_pixels.clone()).get(v_l1094_index);
        self.v_brightnessFeedback =
            ((self.v_brightnessFeedback) + (pb::clamp(v_l1094_v, 0.0, 2.0)));
        let _ = ({
            self.pb.hsv(v_l1094_h, v_l1094_s, min(v_l1094_v, 1.0));
            f64::NAN
        });
        f64::NAN
    }
}
