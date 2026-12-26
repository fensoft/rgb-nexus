// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/jGD8D4fYSJuhyfThm
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 22538721aee6c99ed6e862ddae1711f9259deeb51edc5e1feb537ec60aa445a8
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
    id: "pixelblaze:22538721aee6c99ed6e862ddae1711f9259deeb51edc5e1feb537ec60aa445a8",
    name: "Meteor Shower",
    source: "Pixelblaze",
    sha256: Some("22538721aee6c99ed6e862ddae1711f9259deeb51edc5e1feb537ec60aa445a8"),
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
    v_delay: f64,
    v_h: f64,
    v_lastpixi: f64,
    v_pixels_hue: Buffer,
    v_pixels_sat: Buffer,
    v_pixels_val: Buffer,
    v_pixi: f64,
    v_realidx: f64,
    v_s: f64,
    v_t1: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_delay = f64::NAN;
        self.v_h = f64::NAN;
        self.v_lastpixi = f64::NAN;
        self.v_pixi = f64::NAN;
        self.v_realidx = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_pixels_sat = Buffer::zeros(132.0);
        self.v_pixels_hue = Buffer::zeros(132.0);
        self.v_pixels_val = Buffer::zeros(132.0);
        self.v_pixi = 0.0;
        self.v_delay = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l149_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.4);
        self.v_delay = ((self.v_delay) + (v_l149_delta));
        if pb::truth((if (self.v_delay) < (20.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        self.v_delay = 0.0;
        self.v_lastpixi = self.v_pixi;
        self.v_pixi = (((self.v_pixi) + (1.0)) % (132.0));
        if pb::truth(
            ({
                let __lhs = (if ((self.v_pixels_val.clone()).get(self.v_lastpixi)) < (0.015) {
                    1.0
                } else {
                    0.0
                });
                if !pb::truth(__lhs) {
                    (if (self.pb.random(15.0)) < (1.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let buf = self.v_pixels_val.clone();
                let key = self.v_pixi;
                let val = 1.0;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_pixels_hue.clone();
                let key = self.v_pixi;
                let val = (((((self.v_pixels_hue.clone()).get(self.v_lastpixi)) % (1.0))
                    + (self.v_t1))
                    / (2.0));
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_pixels_sat.clone();
                let key = self.v_pixi;
                let val = 0.5;
                buf.set(key, val)
            });
        } else {
            let _ = ({
                let buf = self.v_pixels_val.clone();
                let key = self.v_pixi;
                let val = (((self.v_pixels_val.clone()).get(self.v_lastpixi)) * (0.9));
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_pixels_hue.clone();
                let key = self.v_pixi;
                let val = (((self.v_pixels_hue.clone()).get(self.v_lastpixi)) - (0.01));
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_pixels_sat.clone();
                let key = self.v_pixi;
                let val = (((self.v_pixels_sat.clone()).get(self.v_lastpixi)) * (1.3));
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l788_index: f64) -> f64 {
        self.v_realidx = (((v_l788_index) + (self.v_pixi)) % (132.0));
        self.v_h = (self.v_pixels_hue.clone()).get(self.v_realidx);
        self.v_s = (self.v_pixels_sat.clone()).get(self.v_realidx);
        self.v_v = (self.v_pixels_val.clone()).get(self.v_realidx);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
