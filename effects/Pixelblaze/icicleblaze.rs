// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/eAwwugh6A5jTRC7zp
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b2dbce2ada4680b3a29922b6417e00caaa27962c54f4d830fc61b9e0feec875c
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
    id: "pixelblaze:b2dbce2ada4680b3a29922b6417e00caaa27962c54f4d830fc61b9e0feec875c",
    name: "Icicleblaze",
    source: "Pixelblaze",
    sha256: Some("b2dbce2ada4680b3a29922b6417e00caaa27962c54f4d830fc61b9e0feec875c"),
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
    v_chanceOfSparkle: f64,
    v_chanceOfWaveTail: f64,
    v_colorMode: f64,
    v_colorModeLimit: f64,
    v_colorModes: Buffer,
    v_colorParam1: f64,
    v_colorParam2: f64,
    v_duration: f64,
    v_enableSparkle: f64,
    v_enableWaveTail: f64,
    v_h: f64,
    v_inIcicle: f64,
    v_lastT1: f64,
    v_lenPct: f64,
    v_msBetweenIcicles: f64,
    v_nominalDuration: f64,
    v_nominalLenPct: f64,
    v_numColorModes: f64,
    v_pctTowardsTail: f64,
    v_pos: f64,
    v_s: f64,
    v_secBetweenIcicles: f64,
    v_t1: f64,
    v_t1Offset: f64,
    v_v: f64,
    v_waitedMs: f64,
    v_waiting: f64,
    v_waveTail: f64,
    v_waveTailPeriod: f64,
    v_waveTailPeriods: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_chanceOfSparkle = f64::NAN;
        self.v_chanceOfWaveTail = f64::NAN;
        self.v_colorMode = f64::NAN;
        self.v_colorModeLimit = f64::NAN;
        self.v_colorParam1 = f64::NAN;
        self.v_colorParam2 = f64::NAN;
        self.v_duration = f64::NAN;
        self.v_enableSparkle = f64::NAN;
        self.v_enableWaveTail = f64::NAN;
        self.v_h = f64::NAN;
        self.v_inIcicle = f64::NAN;
        self.v_lastT1 = f64::NAN;
        self.v_lenPct = f64::NAN;
        self.v_msBetweenIcicles = f64::NAN;
        self.v_nominalDuration = f64::NAN;
        self.v_nominalLenPct = f64::NAN;
        self.v_numColorModes = f64::NAN;
        self.v_pctTowardsTail = f64::NAN;
        self.v_pos = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secBetweenIcicles = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t1Offset = f64::NAN;
        self.v_v = f64::NAN;
        self.v_waitedMs = f64::NAN;
        self.v_waiting = f64::NAN;
        self.v_waveTail = f64::NAN;
        self.v_waveTailPeriod = f64::NAN;
        self.v_nominalDuration = 3.0;
        self.v_nominalLenPct = 0.2;
        self.v_chanceOfSparkle = 0.2;
        self.v_chanceOfWaveTail = 0.7;
        self.v_secBetweenIcicles = 5.0;
        self.v_colorModeLimit = 6.0;
        self.v_waveTailPeriod = 0.0;
        self.v_duration = self.v_nominalDuration;
        self.v_lenPct = self.v_nominalLenPct;
        self.v_t1Offset = 0.0;
        self.v_lastT1 = 0.0;
        self.v_waiting = 0.0;
        self.v_colorMode = 0.0;
        self.v_numColorModes = 6.0;
        self.v_waveTailPeriods = Buffer::zeros(4.0);
        let _ = (self.v_waveTailPeriods.clone()).set(0.0, 0.0);
        let _ = (self.v_waveTailPeriods.clone()).set(1.0, 30.0);
        let _ = (self.v_waveTailPeriods.clone()).set(2.0, 25.0);
        let _ = (self.v_waveTailPeriods.clone()).set(3.0, 200.0);
        self.v_colorModes = Buffer::zeros(self.v_numColorModes);
        let _ = (self.v_colorModes.clone()).set(0.0, 0.0);
        let _ = (self.v_colorModes.clone()).set(1.0, 1.0);
        let _ = (self.v_colorModes.clone()).set(2.0, 2.0);
        let _ = (self.v_colorModes.clone()).set(3.0, 3.0);
        let _ = (self.v_colorModes.clone()).set(4.0, 4.0);
        let _ = (self.v_colorModes.clone()).set(5.0, 5.0);
        let _ = self.f_newIcicle();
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
    fn f_beforeRender(&mut self, mut v_l1633_delta: f64) -> f64 {
        if pb::truth((if !pb::truth(self.v_waiting) { 1.0 } else { 0.0 })) {
            self.v_t1 = (((({
                let (__arg0,) = (((self.v_duration) / (65.535)),);
                self.pb.time(__arg0)
            }) - (self.v_t1Offset))
                + (1.0))
                % (1.0));
            if pb::truth(
                (if (self.v_t1) < (self.v_lastT1) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_msBetweenIcicles = ({
                    let (__arg0,) = (((self.v_secBetweenIcicles) * (1000.0)),);
                    self.pb.random(__arg0)
                });
                self.v_waitedMs = 0.0;
                self.v_t1 = 0.0;
                self.v_waiting = 1.0;
            }
            self.v_lastT1 = self.v_t1;
        } else {
            self.v_waitedMs = ((self.v_waitedMs) + (v_l1633_delta));
            if pb::truth(
                (if (self.v_waitedMs) > (self.v_msBetweenIcicles) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_waiting = 0.0;
                let _ = self.f_newIcicle();
            }
        }
        f64::NAN
    }
    fn f_callback_4722(
        &mut self,
        mut v_l4644_i: f64,
        mut v_l4644_y: f64,
        mut v_l4644_pos: f64,
    ) -> f64 {
        self.v_h = 0.0;
        self.v_s = 0.0;
        f64::NAN
    }
    fn f_callback_4800(
        &mut self,
        mut v_l4704_i: f64,
        mut v_l4704_y: f64,
        mut v_l4704_pos: f64,
    ) -> f64 {
        self.v_h = 0.0;
        self.v_s = 0.0;
        self.v_v = ((max(((1.0) - ((2.0) * (v_l4704_y))), 0.1)) * ((1.0) - (v_l4704_y)));
        f64::NAN
    }
    fn f_callback_4934(
        &mut self,
        mut v_l4808_i: f64,
        mut v_l4808_y: f64,
        mut v_l4808_pos: f64,
    ) -> f64 {
        self.v_h = ((0.05) + ((self.v_colorParam1) * (0.06)));
        self.v_s = 0.8;
        self.v_v = self.v_colorParam2;
        f64::NAN
    }
    fn f_callback_5052(
        &mut self,
        mut v_l4908_i: f64,
        mut v_l4908_y: f64,
        mut v_l4908_pos: f64,
    ) -> f64 {
        self.v_h = ((0.63) + ((0.08) * (self.v_colorParam1)));
        self.v_s = 1.0;
        self.v_v = ((0.1) + ((self.v_colorParam2) * (0.2)));
        f64::NAN
    }
    fn f_callback_5175(
        &mut self,
        mut v_l5013_i: f64,
        mut v_l5013_y: f64,
        mut v_l5013_pos: f64,
    ) -> f64 {
        self.v_h = ((0.5) + ((self.v_colorParam1) * (v_l5013_pos)));
        self.v_s = ((v_l5013_i) % (2.0));
        self.v_v = ((0.1) + ((0.9) * ((v_l5013_i) % (2.0))));
        f64::NAN
    }
    fn f_callback_5400(
        &mut self,
        mut v_l5202_i: f64,
        mut v_l5202_y: f64,
        mut v_l5202_pos: f64,
    ) -> f64 {
        self.v_h = ((0.66) + ((f64::floor(((self.v_colorParam1) * (5.0)))) * (0.166)));
        self.v_s = ((v_l5202_i) % (2.0));
        self.v_v = (({
            let (__x, __y): (f64, f64) = (((1.0) - (v_l5202_y)), 3.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) - (((v_l5202_i) % (2.0)) * (0.1)));
        f64::NAN
    }
    fn f_newIcicle(&mut self) -> f64 {
        self.v_duration = ((self.v_nominalDuration)
            + ({
                let (__arg0,) = (self.v_nominalDuration,);
                self.pb.random(__arg0)
            }));
        self.v_t1Offset = ({
            let (__arg0,) = (((self.v_duration) / (65.535)),);
            self.pb.time(__arg0)
        });
        self.v_t1 = (((({
            let (__arg0,) = (((self.v_duration) / (65.535)),);
            self.pb.time(__arg0)
        }) - (self.v_t1Offset))
            + (1.0))
            % (1.0));
        self.v_lenPct = ((self.v_nominalLenPct)
            + ({
                let (__arg0,) = (self.v_nominalLenPct,);
                self.pb.random(__arg0)
            }));
        self.v_enableSparkle = (if (self.pb.random(1.0)) < (self.v_chanceOfSparkle) {
            1.0
        } else {
            0.0
        });
        self.v_enableWaveTail = (if (self.pb.random(1.0)) < (self.v_chanceOfWaveTail) {
            1.0
        } else {
            0.0
        });
        if pb::truth(self.v_enableWaveTail) {
            let _ = self.f_setWaveLook();
        }
        self.v_colorParam1 = self.pb.random(1.0);
        self.v_colorParam2 = self.pb.random(1.0);
        self.v_colorMode = f64::floor(
            ({
                let (__arg0,) = (self.v_colorModeLimit,);
                self.pb.random(__arg0)
            }),
        );
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2154_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2154_index;
            let arg_1: f64 = ((v_l2154_index) / (132.0));
            let arg_2: f64 = ((v_l2154_index) / (132.0));
            self.f_render2D(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2236_index: f64,
        mut v_l2236_x: f64,
        mut v_l2236_y: f64,
    ) -> f64 {
        self.v_v = 1.0;
        self.v_pos = (((v_l2236_y) + (self.v_lenPct)) - ((self.v_t1) * ((1.0) + (self.v_lenPct))));
        let _ = (match ((self.v_colorModes.clone()).get(self.v_colorMode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l2236_index;
                    let arg_1: f64 = v_l2236_y;
                    let arg_2: f64 = self.v_pos;
                    self.f_callback_4722(arg_0, arg_1, arg_2)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l2236_index;
                    let arg_1: f64 = v_l2236_y;
                    let arg_2: f64 = self.v_pos;
                    self.f_callback_4800(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l2236_index;
                    let arg_1: f64 = v_l2236_y;
                    let arg_2: f64 = self.v_pos;
                    self.f_callback_4934(arg_0, arg_1, arg_2)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l2236_index;
                    let arg_1: f64 = v_l2236_y;
                    let arg_2: f64 = self.v_pos;
                    self.f_callback_5052(arg_0, arg_1, arg_2)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l2236_index;
                    let arg_1: f64 = v_l2236_y;
                    let arg_2: f64 = self.v_pos;
                    self.f_callback_5175(arg_0, arg_1, arg_2)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l2236_index;
                    let arg_1: f64 = v_l2236_y;
                    let arg_2: f64 = self.v_pos;
                    self.f_callback_5400(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        });
        self.v_inIcicle = ({
            let __lhs = (if (self.v_pos) > (0.0) { 1.0 } else { 0.0 });
            if pb::truth(__lhs) {
                (if (self.v_pos) < (self.v_lenPct) {
                    1.0
                } else {
                    0.0
                })
            } else {
                __lhs
            }
        });
        if pb::truth(self.v_inIcicle) {
            if pb::truth(self.v_enableWaveTail) {
                self.v_waveTail = ((2.0)
                    * (wave((((v_l2236_y) * (30.0)) - ((self.v_t1) * (self.v_waveTailPeriod))))));
                self.v_pctTowardsTail = (((self.v_lenPct) - (self.v_pos)) / (self.v_lenPct));
                self.v_v = ((self.v_v)
                    * (pb::clamp(
                        0.0,
                        1.0,
                        (((1.0) - (self.v_pctTowardsTail))
                            - (((self.v_pctTowardsTail) * (self.v_pctTowardsTail))
                                * (self.v_waveTail))),
                    )));
                if pb::truth((if (self.v_v) < (0.0) { 1.0 } else { 0.0 })) {
                    self.v_v = 0.0;
                }
            }
            if pb::truth(self.v_enableSparkle) {
                self.v_v = ((self.v_v)
                    * ({
                        let (__x, __y): (f64, f64) = (
                            ({
                                let (__arg0,) = (((self.v_pos) / (self.v_lenPct)),);
                                self.pb.random(__arg0)
                            }),
                            ((2.0) / (3.0)),
                        );
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    }));
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, ((self.v_v) * (self.v_inIcicle)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_setWaveLook(&mut self) -> f64 {
        self.v_waveTailPeriod =
            (self.v_waveTailPeriods.clone()).get(f64::floor(self.pb.random(4.0)));
        f64::NAN
    }
}
