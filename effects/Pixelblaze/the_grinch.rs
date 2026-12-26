// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/f33kvC94M7yLBDtvc
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d001bcfbcc86b7c4886a3bdb28485d58e79e2a55bccb34fded90b8a81b214f37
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
    id: "pixelblaze:d001bcfbcc86b7c4886a3bdb28485d58e79e2a55bccb34fded90b8a81b214f37",
    name: "The Grinch",
    source: "Pixelblaze",
    sha256: Some("d001bcfbcc86b7c4886a3bdb28485d58e79e2a55bccb34fded90b8a81b214f37"),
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
    v_blueHue: f64,
    v_brightness: f64,
    v_chaserLength: f64,
    v_chaserPosition: f64,
    v_greenHue: f64,
    v_movementAccumulator: f64,
    v_movementRate: f64,
    v_redHue: f64,
    v_saturation: f64,
    v_spaceLength: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_blueHue = f64::NAN;
        self.v_brightness = f64::NAN;
        self.v_chaserLength = f64::NAN;
        self.v_chaserPosition = f64::NAN;
        self.v_greenHue = f64::NAN;
        self.v_movementAccumulator = f64::NAN;
        self.v_movementRate = f64::NAN;
        self.v_redHue = f64::NAN;
        self.v_saturation = f64::NAN;
        self.v_spaceLength = f64::NAN;
        self.v_redHue = 0.0;
        self.v_greenHue = 0.33;
        self.v_blueHue = 0.66;
        self.v_saturation = 1.0;
        self.v_brightness = 1.0;
        self.v_chaserPosition = 0.0;
        self.v_chaserLength = 4.0;
        self.v_spaceLength = 4.0;
        self.v_movementRate = 0.1;
        self.v_movementAccumulator = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l822_delta: f64) -> f64 {
        self.v_movementAccumulator = ((self.v_movementAccumulator) + (v_l822_delta));
        if pb::truth(
            (if (self.v_movementAccumulator) > ((1000.0) * (self.v_movementRate)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_chaserPosition = ((self.v_chaserPosition) + (1.0));
            if pb::truth(
                (if (self.v_chaserPosition) >= (132.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_chaserPosition = 0.0;
            }
            self.v_movementAccumulator = 0.0;
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1279_index: f64) -> f64 {
        let mut v_l1279_greenPos: f64 = f64::NAN;
        let mut v_l1279_greenStart: f64 = f64::NAN;
        let mut v_l1279_i: f64 = f64::NAN;
        let mut v_l1279_redPos: f64 = f64::NAN;
        let mut v_l1279_redStart: f64 = f64::NAN;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_blueHue, self.v_saturation, self.v_brightness);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        v_l1279_redStart = self.v_chaserPosition;
        v_l1279_greenStart =
            ((((self.v_chaserPosition) + (self.v_chaserLength)) + (self.v_spaceLength)) % (132.0));
        v_l1279_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1279_i;
                        v_l1279_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1279_i) < (self.v_chaserLength) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l1279_redPos = (((v_l1279_redStart) + (v_l1279_i)) % (132.0));
                v_l1279_greenPos = (((v_l1279_greenStart) + (v_l1279_i)) % (132.0));
                if pb::truth(
                    (if (v_l1279_index) == (v_l1279_redPos) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) =
                            (self.v_redHue, self.v_saturation, self.v_brightness);
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                }
                if pb::truth(
                    (if (v_l1279_index) == (v_l1279_greenPos) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) =
                            (self.v_greenHue, self.v_saturation, self.v_brightness);
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                }
            }
        }
        f64::NAN
    }
}
