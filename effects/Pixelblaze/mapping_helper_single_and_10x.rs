// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/isSk3S3hPJnT4drmj
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 42cc34470142375792d766c5712c173aa8f971fa960b682038909b20a4f8fc8f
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
    id: "pixelblaze:42cc34470142375792d766c5712c173aa8f971fa960b682038909b20a4f8fc8f",
    name: "Mapping Helper Single and 10x",
    source: "Pixelblaze",
    sha256: Some("dd176cf5b63920b7d4f75b381c8c658ff904ebe0557c206479d99fee47c7a7fa"),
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
    v_blockBase: f64,
    v_cMult: f64,
    v_colour: f64,
    v_livecount: f64,
    v_lt: f64,
    v_pixel: f64,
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
        self.v_blockBase = f64::NAN;
        self.v_cMult = f64::NAN;
        self.v_colour = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_lt = f64::NAN;
        self.v_pixel = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_pixel = 0.0;
        self.v_blockBase = 0.0;
        self.v_colour = 0.0;
        self.v_lt = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l238_delta: f64) -> f64 {
        let mut v_l238_blockChanged: f64 = f64::NAN;
        if pb::truth((if (self.v_pixel) >= (132.0) { 1.0 } else { 0.0 })) {
            self.v_pixel = 0.0;
        }
        v_l238_blockChanged = self.v_blockBase;
        self.v_blockBase = ((f64::floor(((self.v_pixel) / (10.0)))) * (10.0));
        if pb::truth(
            (if (self.v_blockBase) != (v_l238_blockChanged) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let old = self.v_colour;
                self.v_colour += 1.0;
                old
            });
            if pb::truth((if (self.v_colour) > (5.0) { 1.0 } else { 0.0 })) {
                self.v_colour = 1.0;
            }
        }
        if pb::truth(
            (if ((v_l238_delta) + (self.v_lt)) >= (300.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let old = self.v_pixel;
                self.v_pixel += 1.0;
                old
            });
            self.v_lt = 0.0;
        } else {
            self.v_lt = ((self.v_lt) + (v_l238_delta));
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l629_index: f64) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if (v_l629_index) >= (self.v_blockBase) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l629_index) < ((self.v_blockBase) + (10.0)) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_cMult = 0.2;
            if pb::truth((if (self.v_colour) == (1.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (((1.0) * (self.v_cMult)), 0.0, 0.0);
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
            if pb::truth((if (self.v_colour) == (2.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (0.0, ((1.0) * (self.v_cMult)), 0.0);
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
            if pb::truth((if (self.v_colour) == (3.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (0.0, 0.0, ((1.3) * (self.v_cMult)));
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
            if pb::truth((if (self.v_colour) == (4.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) =
                        (((1.0) * (self.v_cMult)), ((0.75) * (self.v_cMult)), 0.0);
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
            if pb::truth((if (self.v_colour) == (5.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) =
                        (((1.0) * (self.v_cMult)), 0.0, ((1.0) * (self.v_cMult)));
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
        }
        if pb::truth(
            (if (v_l629_index) == (self.v_pixel) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(1.0, 1.0, 1.0);
                f64::NAN
            });
        }
        if pb::truth((if (self.v_pixel) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.rgb(0.2, 0.0, 0.3);
                f64::NAN
            });
        }
        f64::NAN
    }
}
