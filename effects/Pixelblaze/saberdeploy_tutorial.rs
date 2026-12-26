// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/nMZ7wMnmveDbFnsdc
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Jeff
// Source SHA-256: 2bbb95044541beb5a8b75e6c81e446f76e0216ee46bd1f5a449215d785609d47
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
    id: "pixelblaze:2bbb95044541beb5a8b75e6c81e446f76e0216ee46bd1f5a449215d785609d47",
    name: "SaberDeploy Tutorial",
    source: "Pixelblaze",
    sha256: Some("73813a23424124e642116472d16dc88b3ea5e4a2ecbb453a64a6e815d2e775cc"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Deploy (above 0)", "number", 0, 100, 50),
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
    v_buttonPushed: f64,
    v_direction: f64,
    v_fracLit: f64,
    v_lastButtonState: f64,
    v_livecount: f64,
    v_moving: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_buttonPushed = f64::NAN;
        self.v_direction = f64::NAN;
        self.v_fracLit = f64::NAN;
        self.v_lastButtonState = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_moving = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_moving = 0.0;
        self.v_direction = (-(1.0));
        self.v_fracLit = 0.0;
        self.v_lastButtonState = 0.0;
        self.v_buttonPushed = 0.0;
        self.v_speed = 0.01;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = (if (controls[1]) > (0.0) { 1.0 } else { 0.0 });
            self.f_toggleDeployOrRetract(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1380_delta: f64) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if (self.v_lastButtonState) == (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    self.v_buttonPushed
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_direction = ((self.v_direction) * (-(1.0)));
            self.v_moving = 1.0;
        }
        self.v_lastButtonState = self.v_buttonPushed;
        if pb::truth(self.v_moving) {
            self.v_fracLit = ((self.v_fracLit) + ((self.v_direction) * (self.v_speed)));
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_fracLit) > (1.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (self.v_fracLit) < (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_moving = 0.0;
            self.v_fracLit = pb::clamp(self.v_fracLit, 0.0, 1.0);
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2355_index: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                0.0,
                1.0,
                (if (v_l2355_index) < ((self.v_fracLit) * (132.0)) {
                    1.0
                } else {
                    0.0
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1290__v: f64) -> f64 {
        self.v_speed = ((0.001) + ((v_l1290__v) / (100.0)));
        f64::NAN
    }
    fn f_toggleDeployOrRetract(&mut self, mut v_l881_pushed: f64) -> f64 {
        self.v_buttonPushed = v_l881_pushed;
        f64::NAN
    }
}
