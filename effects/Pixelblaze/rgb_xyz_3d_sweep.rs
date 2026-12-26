// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FgC4c8TcEaQFYjHof
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a9887d991c090ddea9dac61983a9508bf0b09aaa192d6785e07a9d1307463f94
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
    id: "pixelblaze:a9887d991c090ddea9dac61983a9508bf0b09aaa192d6785e07a9d1307463f94",
    name: "RGB-XYZ 3D Sweep",
    source: "Pixelblaze",
    sha256: Some("a9887d991c090ddea9dac61983a9508bf0b09aaa192d6785e07a9d1307463f94"),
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
    v_axis: f64,
    v_fraction: f64,
    v_range: f64,
    v_style: f64,
    v_sweep: f64,
    v_sweepFull: f64,
    v_tNow: f64,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_axis = f64::NAN;
        self.v_fraction = f64::NAN;
        self.v_range = f64::NAN;
        self.v_style = f64::NAN;
        self.v_sweep = f64::NAN;
        self.v_sweepFull = f64::NAN;
        self.v_tNow = f64::NAN;
        self.v_width = f64::NAN;
        self.v_width = 0.2;
        self.v_range = ((1.0) + ((self.v_width) * (2.0)));
        self.v_style = 1.0;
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
            let arg_3: f64 = z;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l1624_delta: f64) -> f64 {
        self.v_tNow = self.pb.time(0.045);
        if pb::truth(
            (if (self.v_tNow) < ((1.0) / (3.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_axis = 0.0;
            self.v_sweep = ((self.v_tNow) * (3.0));
        } else {
            if pb::truth(
                (if (self.v_tNow) < ((2.0) / (3.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_axis = 1.0;
                self.v_sweep = (((self.v_tNow) - ((1.0) / (3.0))) * (3.0));
            } else {
                self.v_axis = 2.0;
                self.v_sweep = (((self.v_tNow) - ((2.0) / (3.0))) * (3.0));
            }
        }
        self.v_sweepFull = (((self.v_sweep) * (self.v_range)) - (self.v_width));
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l2344_index: f64,
        mut v_l2344_x: f64,
        mut v_l2344_y: f64,
        mut v_l2344_z: f64,
    ) -> f64 {
        let mut v_l2344_hue: f64 = f64::NAN;
        let mut v_l2344_plane: f64 = f64::NAN;
        if pb::truth((if (self.v_axis) == (0.0) { 1.0 } else { 0.0 })) {
            v_l2344_plane = v_l2344_x;
            v_l2344_hue = 0.0;
        } else {
            if pb::truth((if (self.v_axis) == (1.0) { 1.0 } else { 0.0 })) {
                v_l2344_plane = v_l2344_y;
                v_l2344_hue = 0.3;
            } else {
                v_l2344_plane = v_l2344_z;
                v_l2344_hue = 0.6;
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l2344_plane) > ((self.v_sweepFull) - (self.v_width)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l2344_plane) < ((self.v_sweepFull) + (self.v_width)) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            if pb::truth((if (self.v_style) == (0.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    self.pb.hsv(v_l2344_hue, 1.0, 1.0);
                    f64::NAN
                });
            } else {
                self.v_fraction = (((v_l2344_plane) - ((self.v_sweepFull) - (self.v_width)))
                    / ((2.0) * (self.v_width)));
                let _ = ({
                    let (__arg0, __arg1, __arg2) =
                        (v_l2344_hue, 1.0, wave(((self.v_fraction) - (0.25))));
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
        } else {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
        }
        f64::NAN
    }
}
