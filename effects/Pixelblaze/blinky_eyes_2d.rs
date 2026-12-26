// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/PZgrLCEZcrup57cuB
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: c8e7cd0746254e5d522a72de08f7462d8d6da0bfab309f1b593c7630514ee15c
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
    id: "pixelblaze:c8e7cd0746254e5d522a72de08f7462d8d6da0bfab309f1b593c7630514ee15c",
    name: "Blinky Eyes 2D",
    source: "Pixelblaze",
    sha256: Some("c8e7cd0746254e5d522a72de08f7462d8d6da0bfab309f1b593c7630514ee15c"),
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
    v_Amax: f64,
    v_B: f64,
    v_Bmax: f64,
    v_Riris: f64,
    v_blink: f64,
    v_blinkInterval: f64,
    v_blinkLength: f64,
    v_blinkPhase: f64,
    v_dIris: f64,
    v_dscale: f64,
    v_lineThreshold: f64,
    v_midIris: f64,
    v_move: f64,
    v_moveDir: f64,
    v_moveInterval: f64,
    v_moveLength: f64,
    v_movePhase: f64,
    v_neyes: f64,
    v_v: f64,
    v_val: f64,
    v_x: f64,
    v_y: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_Amax = f64::NAN;
        self.v_B = f64::NAN;
        self.v_Bmax = f64::NAN;
        self.v_Riris = f64::NAN;
        self.v_blink = f64::NAN;
        self.v_blinkInterval = f64::NAN;
        self.v_blinkLength = f64::NAN;
        self.v_blinkPhase = f64::NAN;
        self.v_dIris = f64::NAN;
        self.v_dscale = f64::NAN;
        self.v_lineThreshold = f64::NAN;
        self.v_midIris = f64::NAN;
        self.v_move = f64::NAN;
        self.v_moveDir = f64::NAN;
        self.v_moveInterval = f64::NAN;
        self.v_moveLength = f64::NAN;
        self.v_movePhase = f64::NAN;
        self.v_neyes = f64::NAN;
        self.v_v = f64::NAN;
        self.v_val = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_neyes = 2.0;
        self.v_Amax = 0.5;
        self.v_Bmax = 0.2;
        self.v_Riris = 0.12;
        self.v_lineThreshold = 0.07;
        self.v_blink = 0.0;
        self.v_blinkPhase = 0.0;
        self.v_blinkInterval = 2.0;
        self.v_blinkLength = 0.5;
        self.v_move = 0.0;
        self.v_movePhase = 0.0;
        self.v_moveDir = 1.0;
        self.v_moveInterval = 1.1;
        self.v_moveLength = 0.3;
        self.v_midIris = 0.0;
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l2039_delta: f64) -> f64 {
        self.v_movePhase = ((self.v_movePhase) + ((v_l2039_delta) / (1000.0)));
        if pb::truth(self.v_move) {
            if pb::truth(
                (if (self.v_movePhase) > (self.v_moveLength) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_movePhase = 0.0;
                self.v_move = 0.0;
                self.v_moveInterval = ((0.2) + (self.pb.random(0.7)));
            }
            self.v_midIris = (((self.v_moveDir) * ((wave(self.v_movePhase)) - (0.5))) / (2.0));
        } else {
            if pb::truth(
                (if (self.v_movePhase) > (self.v_moveInterval) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_movePhase = 0.0;
                self.v_moveDir = (if pb::truth(
                    (if (self.pb.random(1.0)) > (0.5) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    1.0
                } else {
                    (-(1.0))
                });
                self.v_move = 1.0;
            }
            self.v_midIris = 0.0;
        }
        self.v_blinkPhase = ((self.v_blinkPhase) + ((v_l2039_delta) / (1000.0)));
        if pb::truth(self.v_blink) {
            if pb::truth(
                (if (self.v_blinkPhase) > (self.v_blinkLength) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_blinkPhase = 0.0;
                self.v_blink = 0.0;
                self.v_blinkInterval = ((1.0) + (self.pb.random(1.0)));
            } else {
                self.v_B = pb::clamp(
                    ((self.v_B)
                        * (wave(((0.5) + ((self.v_blinkPhase) / ((2.0) * (self.v_blinkLength))))))),
                    0.05,
                    self.v_Bmax,
                );
            }
        } else {
            self.v_B = self.v_Bmax;
            if pb::truth(
                (if (self.v_blinkPhase) > (self.v_blinkInterval) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_blinkPhase = 0.0;
                self.v_blink = 1.0;
            }
        }
        f64::NAN
    }
    fn f_ellipseY(&mut self, mut v_l1972_x: f64, mut v_l1972_a: f64, mut v_l1972_b: f64) -> f64 {
        return ((v_l1972_b)
            * (f64::sqrt(((1.0) - (((v_l1972_x) * (v_l1972_x)) / ((v_l1972_a) * (v_l1972_a)))))));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3318_index: f64,
        mut v_l3318_x0: f64,
        mut v_l3318_y0: f64,
    ) -> f64 {
        self.v_x = (((v_l3318_x0) - (0.5)) * (self.v_neyes));
        if pb::truth((if (self.v_neyes) > (1.0) { 1.0 } else { 0.0 })) {
            self.v_x = ((self.v_x)
                + (if pb::truth((if (self.v_x) > (0.0) { 1.0 } else { 0.0 })) {
                    (-(0.5))
                } else {
                    0.5
                }));
        }
        self.v_y = ((v_l3318_y0) - (0.5));
        self.v_dIris = hypot((((self.v_midIris) - (self.v_x)) / (self.v_neyes)), self.v_y);
        self.v_dscale = hypot(((self.v_x) / (self.v_Amax)), ((self.v_y) / (self.v_B)));
        self.v_v = 0.0;
        if pb::truth(
            ({
                let __lhs = (if !pb::truth(self.v_blink) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_dIris) < (self.v_Riris) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_v = ((self.v_dIris) / (self.v_Riris));
            let _ = ({
                let (__arg0, __arg1, __arg2) = (0.6, 1.0, ((self.v_v) * (self.v_v)));
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            self.v_v = (if pb::truth((if (self.v_dscale) < (1.0) { 1.0 } else { 0.0 })) {
                max(
                    ((self.v_dscale) - (self.v_lineThreshold)),
                    self.v_lineThreshold,
                )
            } else {
                0.0
            });
            self.v_val = (((self.v_v) * (self.v_v)) * (self.v_v));
            self.v_val = ((self.v_val) * (self.v_val));
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_val, self.v_val, self.v_val);
                self.pb.rgb(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
