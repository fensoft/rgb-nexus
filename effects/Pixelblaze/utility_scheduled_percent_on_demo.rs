// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FA9RGndR2ckrJmE8r
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: eec4461433f4f667fe1a5f62d5ccb206a738ca7af7352d4186ae2f871021bbd8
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
    id: "pixelblaze:eec4461433f4f667fe1a5f62d5ccb206a738ca7af7352d4186ae2f871021bbd8",
    name: "Utility: Scheduled Percent-On Demo",
    source: "Pixelblaze",
    sha256: Some("eec4461433f4f667fe1a5f62d5ccb206a738ca7af7352d4186ae2f871021bbd8"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Begin Time", "number", 0, 100, 50),
        Parameter::new("pb1", "End Time", "number", 0, 100, 50),
    ],
    create: || Box::new(Pattern::<Kernel>::new(true)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v__hour: f64,
    v__minute: f64,
    v__second: f64,
    v_bTime: f64,
    v_currentTime: f64,
    v_eTime: f64,
    v_h: f64,
    v_minFraction: f64,
    v_numHoursOff: f64,
    v_numHoursOn: f64,
    v_pOn: f64,
    v_percentOn: f64,
    v_s: f64,
    v_secFraction: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v__hour = f64::NAN;
        self.v__minute = f64::NAN;
        self.v__second = f64::NAN;
        self.v_bTime = f64::NAN;
        self.v_currentTime = f64::NAN;
        self.v_eTime = f64::NAN;
        self.v_h = f64::NAN;
        self.v_minFraction = f64::NAN;
        self.v_numHoursOff = f64::NAN;
        self.v_numHoursOn = f64::NAN;
        self.v_pOn = f64::NAN;
        self.v_percentOn = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secFraction = f64::NAN;
        self.v_v = f64::NAN;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderBeginTime(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderEndTime(arg_0)
        });
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_calcPercentOn(
        &mut self,
        mut v_l608_hr: f64,
        mut v_l608_min: f64,
        mut v_l608_sec: f64,
        mut v_l608_beginTime: f64,
        mut v_l608_numHrsOn: f64,
    ) -> f64 {
        self.v_minFraction = ((v_l608_min) / (60.0));
        self.v_secFraction = ((v_l608_sec) / (3600.0));
        self.v_currentTime = (((v_l608_hr) + (self.v_minFraction)) + (self.v_secFraction));
        self.v_pOn = (((self.v_currentTime) - (v_l608_beginTime)) / (v_l608_numHrsOn));
        return self.v_pOn;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l969_index: f64) -> f64 {
        self.v__hour = self.clock[0];
        self.v__minute = self.clock[1];
        self.v__second = self.clock[2];
        self.v_numHoursOn = ((self.v_eTime) - (self.v_bTime));
        if pb::truth(
            (if (self.v_numHoursOn) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_numHoursOn = ((24.0) + (self.v_numHoursOn));
        }
        self.v_numHoursOff = ((24.0) - (self.v_numHoursOn));
        if pb::truth(
            ({
                let __lhs = (if (self.v__hour) >= (self.v_bTime) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v__hour) < (self.v_eTime) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_percentOn = ({
                let arg_0: f64 = self.v__hour;
                let arg_1: f64 = self.v__minute;
                let arg_2: f64 = self.v__second;
                let arg_3: f64 = self.v_bTime;
                let arg_4: f64 = self.v_numHoursOn;
                self.f_calcPercentOn(arg_0, arg_1, arg_2, arg_3, arg_4)
            });
        } else {
            self.v_percentOn = 0.0;
        }
        self.v_h = self.v_percentOn;
        self.v_s = 1.0;
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderBeginTime(&mut self, mut v_l292_begin: f64) -> f64 {
        self.v_bTime = f64::floor(((24.0) * (v_l292_begin)));
        f64::NAN
    }
    fn f_sliderEndTime(&mut self, mut v_l355_end: f64) -> f64 {
        self.v_eTime = f64::floor(((24.0) * (v_l355_end)));
        f64::NAN
    }
}
