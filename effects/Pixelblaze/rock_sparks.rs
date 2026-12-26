// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/yvWNCFdYT82BFFxom
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 991290e056ed5f1b10cddbbe60b14a2d485970f3e0ed7d31060c1d13ffd7c1a8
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
    id: "pixelblaze:991290e056ed5f1b10cddbbe60b14a2d485970f3e0ed7d31060c1d13ffd7c1a8",
    name: "Rock sparks",
    source: "Pixelblaze",
    sha256: Some("5349393e1e76bf27b151b5b5b812b0b01f86bbd617a8b57ddfd1eabe4f65b788"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Width", "number", 0, 100, 50),
        Parameter::new("pb1", "Focus", "number", 0, 100, 50),
        Parameter::new("pb2", "Drive", "number", 0, 100, 50),
        Parameter::new("pb3", "Speed", "number", 0, 100, 50),
        Parameter::new("pb4", "Vertical Sweep", "number", 0, 100, 50),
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
    v__x: f64,
    v__y: f64,
    v_b: f64,
    v_beforeRenders: Buffer,
    v_blocks: f64,
    v_c: f64,
    v_centerB: f64,
    v_centerG: f64,
    v_centerR: f64,
    v_drive: f64,
    v_dx: f64,
    v_dy: f64,
    v_edgeB: f64,
    v_edgeG: f64,
    v_edgeR: f64,
    v_focus: f64,
    v_g: f64,
    v_h: f64,
    v_horizontalSpacing: f64,
    v_k0: f64,
    v_k1: f64,
    v_livecount: f64,
    v_modeCount: f64,
    v_modeTime: f64,
    v_pctIntoXfFade: f64,
    v_phi: f64,
    v_px: f64,
    v_py: f64,
    v_r: f64,
    v_renderers: Buffer,
    v_rnum: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_secondsPerMode: f64,
    v_skew: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
    v_t20: f64,
    v_thisPixelMode: f64,
    v_timer: f64,
    v_v: f64,
    v_verticalSpacing: f64,
    v_verticalSweep: f64,
    v_width: f64,
    v_x0: f64,
    v_xFadePct: f64,
    v_xOffset: f64,
    v_y0: f64,
    v_yOffset: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v__x = f64::NAN;
        self.v__y = f64::NAN;
        self.v_b = f64::NAN;
        self.v_blocks = f64::NAN;
        self.v_c = f64::NAN;
        self.v_centerB = f64::NAN;
        self.v_centerG = f64::NAN;
        self.v_centerR = f64::NAN;
        self.v_drive = f64::NAN;
        self.v_dx = f64::NAN;
        self.v_dy = f64::NAN;
        self.v_edgeB = f64::NAN;
        self.v_edgeG = f64::NAN;
        self.v_edgeR = f64::NAN;
        self.v_focus = f64::NAN;
        self.v_g = f64::NAN;
        self.v_h = f64::NAN;
        self.v_horizontalSpacing = f64::NAN;
        self.v_k0 = f64::NAN;
        self.v_k1 = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_modeCount = f64::NAN;
        self.v_modeTime = f64::NAN;
        self.v_pctIntoXfFade = f64::NAN;
        self.v_phi = f64::NAN;
        self.v_px = f64::NAN;
        self.v_py = f64::NAN;
        self.v_r = f64::NAN;
        self.v_rnum = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_secondsPerMode = f64::NAN;
        self.v_skew = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t20 = f64::NAN;
        self.v_thisPixelMode = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_verticalSpacing = f64::NAN;
        self.v_verticalSweep = f64::NAN;
        self.v_width = f64::NAN;
        self.v_x0 = f64::NAN;
        self.v_xFadePct = f64::NAN;
        self.v_xOffset = f64::NAN;
        self.v_y0 = f64::NAN;
        self.v_yOffset = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_secondsPerMode = 3.0;
        self.v_xFadePct = 0.33;
        self.v_modeCount = 3.0;
        self.v_beforeRenders = Buffer::zeros(self.v_modeCount);
        self.v_renderers = Buffer::zeros(self.v_modeCount);
        let _ = (self.v_beforeRenders.clone()).set(0.0, 0.0);
        let _ = (self.v_renderers.clone()).set(0.0, 0.0);
        self.v_width = ((PI) / (2.0));
        self.v_horizontalSpacing = 3.0;
        self.v_verticalSpacing = 2.3;
        self.v_verticalSweep = 5.0;
        self.v_focus = 0.18;
        self.v_speed = 80.0;
        self.v_drive = 1.2;
        self.v_centerR = 0.0;
        self.v_centerG = 0.7;
        self.v_centerB = 0.12;
        self.v_edgeR = 0.34;
        self.v_edgeG = 0.0;
        self.v_edgeB = 0.98;
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = (self.v_beforeRenders.clone()).set(1.0, 1.0);
        self.v_r = 0.0;
        self.v_g = 0.0;
        self.v_b = 0.0;
        self.v_v = 0.0;
        self.v_px = 0.0;
        self.v_py = 0.0;
        self.v_dx = 0.0;
        self.v_dy = 0.0;
        self.v_c = 0.0;
        self.v_k0 = 0.0;
        self.v_k1 = 0.0;
        let _ = (self.v_renderers.clone()).set(1.0, 1.0);
        let _ = (self.v_beforeRenders.clone()).set(2.0, 2.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderFocus(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderDrive(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderVerticalSweep(arg_0)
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l483_delta: f64) -> f64 {
        let mut v_l483_m: f64 = f64::NAN;
        if pb::truth(
            ({
                let __lhs = (if (self.clock[0]) < (21.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (self.clock[0]) >= (23.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
        } else {
        }
        self.v_modeTime = (({
            let (__arg0,) = ((((self.v_secondsPerMode) * (self.v_modeCount)) / (65.536)),);
            self.pb.time(__arg0)
        }) * (self.v_modeCount));
        self.v_pctIntoXfFade = max(
            ((((self.v_modeTime) % (2.0)) - ((1.0) - (self.v_xFadePct))) / (self.v_xFadePct)),
            0.0,
        );
        v_l483_m = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l483_m;
                        v_l483_m += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l483_m) < (self.v_modeCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = (match ((self.v_beforeRenders.clone()).get(f64::trunc(v_l483_m))) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = v_l483_delta;
                            self.f_callback_1597(arg_0)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = v_l483_delta;
                            self.f_callback_3895(arg_0)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 = v_l483_delta;
                            self.f_callback_5260(arg_0)
                        })
                    }
                    _ => f64::NAN,
                });
            }
        }
        f64::NAN
    }
    fn f_callback_1597(&mut self, mut v_l1532_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_callback_1633(
        &mut self,
        mut v_l1562_index: f64,
        mut v_l1562_x: f64,
        mut v_l1562_y: f64,
    ) -> f64 {
        self.v_rnum = ((self.pb.time(0.06)) * (4.0));
        if pb::truth((if (self.v_rnum) <= (1.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                (if (self.pb.random(1.0)) > (0.3) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_h = ((1.0) - (self.pb.random(0.011)));
            } else {
                self.v_h = ((0.0) + (self.pb.random(0.015)));
            }
        } else {
            if pb::truth((if (self.v_rnum) <= (2.0) { 1.0 } else { 0.0 })) {
                self.v_h = (((0.35) - (self.pb.random(0.03))) - (0.015));
                if pb::truth((if (self.v_h) > (0.65) { 1.0 } else { 0.0 })) {
                    self.v_h = ((self.v_h) % (0.65));
                }
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_rnum) > (2.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_rnum) <= (3.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_s = 1.0;
        } else {
            self.v_s = (if (self.pb.random(100.0)) < (85.0) {
                1.0
            } else {
                0.0
            });
        }
        self.v_v = (if (self.pb.random(1.0)) > (0.91) {
            1.0
        } else {
            0.0
        });
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_3895(&mut self, mut v_l3668_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.1)) * (self.v_speed));
        self.v_t2 = ((0.4) * ((-(0.5)) + (wave(self.pb.time(0.08)))));
        self.v_xOffset = ((self.v_t1) * (0.5));
        self.v_yOffset = ((self.v_t1) * (0.2));
        f64::NAN
    }
    fn f_callback_4105(
        &mut self,
        mut v_l3872_index: f64,
        mut v_l3872_x: f64,
        mut v_l3872_y: f64,
    ) -> f64 {
        let mut v_l3872_i: f64 = f64::NAN;
        self.v_r = 0.0;
        self.v_g = 0.0;
        self.v_b = 0.0;
        self.v_py = ((v_l3872_y) + (self.v_t2));
        v_l3872_i = (-(1.0));
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3872_i;
                        v_l3872_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l3872_i) <= (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_px =
                    (((self.v_t2) + (v_l3872_x)) + ((v_l3872_i) / (self.v_horizontalSpacing)));
                self.v_v = ((v_l3872_i) * (self.v_verticalSpacing));
                self.v_dy = f64::sin(((self.v_yOffset) + (self.v_v)));
                if pb::truth(
                    (if ((self.v_py) * (self.v_dy)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_dx = f64::sin(((self.v_xOffset) + (self.v_v)));
                    self.v_c = (((((self.v_px) / (self.v_py)) * (self.v_dy))
                        * (self.v_verticalSweep))
                        + (self.v_dx));
                    if pb::truth(
                        (if (f64::abs(self.v_c)) >= (2.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        continue;
                    }
                    self.v_k0 = min(
                        ((self.v_focus) / (f64::abs(f64::sin(self.v_c)))),
                        self.v_drive,
                    );
                    self.v_k1 = min(
                        ((self.v_focus) / (f64::abs(f64::sin(((self.v_c) - (self.v_width)))))),
                        self.v_drive,
                    );
                    if pb::truth((if (self.v_k0) > (self.v_k1) { 1.0 } else { 0.0 })) {
                        self.v_k0 = ((self.v_k0) * (self.v_k0));
                        self.v_r = ((self.v_r) + ((self.v_k0) * (self.v_centerR)));
                        self.v_g = ((self.v_g) + ((self.v_k0) * (self.v_centerG)));
                        self.v_b = ((self.v_b) + ((self.v_k0) * (self.v_centerB)));
                    } else {
                        self.v_k1 = ((self.v_k1) * (self.v_k1));
                        self.v_r = ((self.v_r) + ((self.v_k1) * (self.v_edgeR)));
                        self.v_g = ((self.v_g) + ((self.v_k1) * (self.v_edgeG)));
                        self.v_b = ((self.v_b) + ((self.v_k1) * (self.v_edgeB)));
                    }
                }
            }
        }
        self.v_r = pb::clamp(0.0, 1.0, self.v_r);
        self.v_g = pb::clamp(0.0, 1.0, self.v_g);
        self.v_b = pb::clamp(0.0, 1.0, self.v_b);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_5260(&mut self, mut v_l4967_delta: f64) -> f64 {
        let _ = (self.v_renderers.clone()).set(2.0, 2.0);
        f64::NAN
    }
    fn f_callback_5300(
        &mut self,
        mut v_l5001_index: f64,
        mut v_l5001_x: f64,
        mut v_l5001_y: f64,
    ) -> f64 {
        self.v_phi = ((TAU) * (self.pb.time(((5.0) / (65.536)))));
        self.v_x0 = 0.5;
        self.v_y0 = 0.5;
        v_l5001_x = ((v_l5001_x) - (self.v_x0));
        v_l5001_y = ((v_l5001_y) - (self.v_y0));
        self.v__x = ((((v_l5001_x) * (f64::cos(self.v_phi)))
            - ((v_l5001_y) * (f64::sin(self.v_phi))))
            + ((3.0) * (self.v_x0)));
        self.v__y = ((((v_l5001_y) * (f64::cos(self.v_phi)))
            + ((v_l5001_x) * (f64::sin(self.v_phi))))
            + ((2.0) * (self.v_y0)));
        self.v_t20 = self.pb.time(((3.0) / (65.536)));
        self.v_blocks = ((0.5) + ((3.0) * (wave(self.v_t20))));
        self.v_h = (((((self.v__x) + (self.v__y)) + (self.v_t20)) - (1.0)) / (5.0));
        if pb::truth((if (self.v_h) > (0.65) { 1.0 } else { 0.0 })) {
            self.v_h = ((self.v_h) % (0.65));
        }
        self.v_v = (if ((((1.0) + (f64::floor(((1.0) + ((self.v__x) * (self.v_blocks))))))
            + (f64::floor(((1.0) + ((self.v__y) * (self.v_blocks))))))
            % (2.0))
            < (1.0)
        {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l454_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l966_i: f64, mut v_l966_x: f64, mut v_l966_y: f64) -> f64 {
        self.v_skew = (if (self.pb.random(2.0)) < (wave((((self.v_pctIntoXfFade) - (0.5)) / (2.0))))
        {
            1.0
        } else {
            0.0
        });
        self.v_thisPixelMode =
            f64::floor((((self.v_modeTime) + (self.v_skew)) % (self.v_modeCount)));
        let _ = (match ((self.v_renderers.clone()).get(f64::trunc(self.v_thisPixelMode))) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l966_i;
                    let arg_1: f64 = v_l966_x;
                    let arg_2: f64 = v_l966_y;
                    self.f_callback_1633(arg_0, arg_1, arg_2)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l966_i;
                    let arg_1: f64 = v_l966_x;
                    let arg_2: f64 = v_l966_y;
                    self.f_callback_4105(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l966_i;
                    let arg_1: f64 = v_l966_x;
                    let arg_2: f64 = v_l966_y;
                    self.f_callback_5300(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_rgbPickerCenter(
        &mut self,
        mut v_l3080_r: f64,
        mut v_l3080_g: f64,
        mut v_l3080_b: f64,
    ) -> f64 {
        self.v_centerR = v_l3080_r;
        self.v_centerG = v_l3080_g;
        self.v_centerB = v_l3080_b;
        f64::NAN
    }
    fn f_rgbPickerEdge(
        &mut self,
        mut v_l3158_r: f64,
        mut v_l3158_g: f64,
        mut v_l3158_b: f64,
    ) -> f64 {
        self.v_edgeR = v_l3158_r;
        self.v_edgeG = v_l3158_g;
        self.v_edgeB = v_l3158_b;
        f64::NAN
    }
    fn f_sliderDrive(&mut self, mut v_l3450_v: f64) -> f64 {
        self.v_drive = ((1.0) + (((10.0) * (v_l3450_v)) * (v_l3450_v)));
        f64::NAN
    }
    fn f_sliderFocus(&mut self, mut v_l3385_v: f64) -> f64 {
        self.v_focus = ((0.00015) + (v_l3385_v));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l3502_v: f64) -> f64 {
        self.v_speed = ((50.0) + ((100.0) * (v_l3502_v)));
        f64::NAN
    }
    fn f_sliderVerticalSweep(&mut self, mut v_l3586_v: f64) -> f64 {
        self.v_verticalSweep = ((1.0) + ((5.0) * (v_l3586_v)));
        f64::NAN
    }
    fn f_sliderWidth(&mut self, mut v_l3278_v: f64) -> f64 {
        self.v_width = ((0.00015) + (((v_l3278_v) * (PI)) / (2.0)));
        f64::NAN
    }
}
