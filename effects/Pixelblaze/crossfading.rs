// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ojKd3TwkYk6C9JLob
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 53c2021549500e3a274f1f2dd4954752e58c6cd8422e104e711437d4b1156143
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
    id: "pixelblaze:53c2021549500e3a274f1f2dd4954752e58c6cd8422e104e711437d4b1156143",
    name: "Crossfading",
    source: "Pixelblaze",
    sha256: Some("53c2021549500e3a274f1f2dd4954752e58c6cd8422e104e711437d4b1156143"),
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
    v_b: f64,
    v_b0: f64,
    v_beforeRenders: Buffer,
    v_f: f64,
    v_g: f64,
    v_g0: f64,
    v_h: f64,
    v_i: f64,
    v_mode: f64,
    v_modeCount: f64,
    v_modeTime: f64,
    v_nextMode: f64,
    v_p: f64,
    v_pctIntoXFade: f64,
    v_q: f64,
    v_r: f64,
    v_r0: f64,
    v_renderers: Buffer,
    v_s: f64,
    v_secondsPerMode: f64,
    v_t: f64,
    v_t1: f64,
    v_t10: f64,
    v_t20: f64,
    v_v: f64,
    v_xFadePct: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_b0 = f64::NAN;
        self.v_f = f64::NAN;
        self.v_g = f64::NAN;
        self.v_g0 = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_modeCount = f64::NAN;
        self.v_modeTime = f64::NAN;
        self.v_nextMode = f64::NAN;
        self.v_p = f64::NAN;
        self.v_pctIntoXFade = f64::NAN;
        self.v_q = f64::NAN;
        self.v_r = f64::NAN;
        self.v_r0 = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondsPerMode = f64::NAN;
        self.v_t = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t10 = f64::NAN;
        self.v_t20 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_xFadePct = f64::NAN;
        self.v_modeCount = 3.0;
        self.v_secondsPerMode = 5.0;
        self.v_xFadePct = 0.4;
        self.v_beforeRenders = Buffer::zeros(self.v_modeCount);
        self.v_renderers = Buffer::zeros(self.v_modeCount);
        let _ = (self.v_beforeRenders.clone()).set(0.0, 0.0);
        let _ = (self.v_renderers.clone()).set(0.0, 0.0);
        let _ = (self.v_beforeRenders.clone()).set(1.0, 1.0);
        let _ = (self.v_renderers.clone()).set(1.0, 1.0);
        let _ = (self.v_beforeRenders.clone()).set(2.0, 2.0);
        let _ = (self.v_renderers.clone()).set(2.0, 2.0);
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
    fn f__hsv(&mut self, mut v_l3232__h: f64, mut v_l3232__s: f64, mut v_l3232__v: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3232__h;
            let arg_1: f64 = v_l3232__s;
            let arg_2: f64 = v_l3232__v;
            self.f_hsv2rgb(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f__hsv24(&mut self, mut v_l3284__h: f64, mut v_l3284__s: f64, mut v_l3284__v: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3284__h;
            let arg_1: f64 = v_l3284__s;
            let arg_2: f64 = v_l3284__v;
            self.f_hsv2rgb(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f__rgb(&mut self, mut v_l3177__r: f64, mut v_l3177__g: f64, mut v_l3177__b: f64) -> f64 {
        self.v_r = v_l3177__r;
        self.v_g = v_l3177__g;
        self.v_b = v_l3177__b;
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1794_delta: f64) -> f64 {
        self.v_modeTime = (({
            let (__arg0,) = ((((self.v_secondsPerMode) * (self.v_modeCount)) / (65.536)),);
            self.pb.time(__arg0)
        }) * (self.v_modeCount));
        self.v_mode = f64::floor(self.v_modeTime);
        self.v_nextMode = (((self.v_mode) + (1.0)) % (self.v_modeCount));
        self.v_pctIntoXFade = max(
            ((((self.v_modeTime) % (1.0)) - ((1.0) - (self.v_xFadePct))) / (self.v_xFadePct)),
            0.0,
        );
        let _ = (match ((self.v_beforeRenders.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l1794_delta;
                    self.f_callback_4379(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l1794_delta;
                    self.f_callback_4639(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l1794_delta;
                    self.f_callback_4878(arg_0)
                })
            }
            _ => f64::NAN,
        });
        if pb::truth(
            (if (self.v_pctIntoXFade) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = (match ((self.v_beforeRenders.clone()).get(self.v_nextMode)) as usize {
                0 => {
                    ({
                        let arg_0: f64 = v_l1794_delta;
                        self.f_callback_4379(arg_0)
                    })
                }
                1 => {
                    ({
                        let arg_0: f64 = v_l1794_delta;
                        self.f_callback_4639(arg_0)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = v_l1794_delta;
                        self.f_callback_4878(arg_0)
                    })
                }
                _ => f64::NAN,
            });
        }
        f64::NAN
    }
    fn f_blend(
        &mut self,
        mut v_l2720_r1: f64,
        mut v_l2720_g1: f64,
        mut v_l2720_b1: f64,
        mut v_l2720_r2: f64,
        mut v_l2720_g2: f64,
        mut v_l2720_b2: f64,
    ) -> f64 {
        self.v_r = (((v_l2720_r1) * ((1.0) - (self.v_pctIntoXFade)))
            + ((v_l2720_r2) * (self.v_pctIntoXFade)));
        self.v_g = (((v_l2720_g1) * ((1.0) - (self.v_pctIntoXFade)))
            + ((v_l2720_g2) * (self.v_pctIntoXFade)));
        self.v_b = (((v_l2720_b1) * ((1.0) - (self.v_pctIntoXFade)))
            + ((v_l2720_b2) * (self.v_pctIntoXFade)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_4379(&mut self, mut v_l4109_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(((5.0) / (65.536)));
        f64::NAN
    }
    fn f_callback_4438(&mut self, mut v_l4162_index: f64) -> f64 {
        self.v_h = ((0.5)
            + ((0.333)
                * (wave(
                    ((1.0)
                        / ((30.0)
                            * ((((v_l4162_index) / (132.0))
                                + ((0.1) * (f64::sin((((self.v_t1) + (0.5)) * (TAU))))))
                                - (0.75)))),
                ))));
        let _ = ({
            let arg_0: f64 = self.v_h;
            let arg_2: f64 = ((0.5) + ((wave((((self.v_t1) / (4.0)) * (TAU)))) / (2.0)));
            self.f__hsv(arg_0, 1.0, arg_2)
        });
        f64::NAN
    }
    fn f_callback_4639(&mut self, mut v_l4351_delta: f64) -> f64 {
        self.v_t10 = self.pb.time(((3.0) / (65.536)));
        f64::NAN
    }
    fn f_callback_4699(&mut self, mut v_l4405_index: f64) -> f64 {
        self.v_h = (((v_l4405_index) / (132.0)) + (self.v_t10));
        self.v_v = (if (((v_l4405_index) / (132.0)) % ((1.0) / (8.0))) >= ((1.0) / (16.0)) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let arg_0: f64 = self.v_h;
            let arg_2: f64 = self.v_v;
            self.f__hsv(arg_0, 1.0, arg_2)
        });
        f64::NAN
    }
    fn f_callback_4878(&mut self, mut v_l4566_delta: f64) -> f64 {
        self.v_t20 = self.pb.time(((3.0) / (65.536)));
        f64::NAN
    }
    fn f_callback_4938(&mut self, mut v_l4620_index: f64) -> f64 {
        self.v_r = ((1.0)
            - (pb::clamp(
                ((f64::abs(((v_l4620_index) - ((pb::triangle(self.v_t20)) * (132.0))))) / (3.0)),
                0.0,
                1.0,
            )));
        let _ = ({
            let arg_0: f64 = self.v_r;
            self.f__rgb(arg_0, 0.0, 0.0)
        });
        f64::NAN
    }
    fn f_hsv2rgb(&mut self, mut v_l3424__h: f64, mut v_l3424__s: f64, mut v_l3424__v: f64) -> f64 {
        if pb::truth((if (v_l3424__h) < (0.0) { 1.0 } else { 0.0 })) {
            v_l3424__h = ((1.0) - (f64::abs(v_l3424__h)));
        }
        self.v_h = ((v_l3424__h) % (1.0));
        self.v_s = pb::clamp(v_l3424__s, 0.0, 1.0);
        self.v_v = pb::clamp(v_l3424__v, 0.0, 1.0);
        self.v_i = f64::floor(((self.v_h) * (6.0)));
        self.v_f = (((self.v_h) * (6.0)) - (self.v_i));
        self.v_p = ((self.v_v) * ((1.0) - (self.v_s)));
        self.v_q = ((self.v_v) * ((1.0) - ((self.v_s) * (self.v_f))));
        self.v_t = ((self.v_v) * ((1.0) - ((self.v_s) * ((1.0) - (self.v_f)))));
        if pb::truth((if (self.v_i) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_r = self.v_v;
            self.v_g = self.v_t;
            self.v_b = self.v_p;
        } else {
            if pb::truth((if (self.v_i) == (1.0) { 1.0 } else { 0.0 })) {
                self.v_r = self.v_q;
                self.v_g = self.v_v;
                self.v_b = self.v_p;
            } else {
                if pb::truth((if (self.v_i) == (2.0) { 1.0 } else { 0.0 })) {
                    self.v_r = self.v_p;
                    self.v_g = self.v_v;
                    self.v_b = self.v_t;
                } else {
                    if pb::truth((if (self.v_i) == (3.0) { 1.0 } else { 0.0 })) {
                        self.v_r = self.v_p;
                        self.v_g = self.v_q;
                        self.v_b = self.v_v;
                    } else {
                        if pb::truth((if (self.v_i) == (4.0) { 1.0 } else { 0.0 })) {
                            self.v_r = self.v_t;
                            self.v_g = self.v_p;
                            self.v_b = self.v_v;
                        } else {
                            if pb::truth((if (self.v_i) == (5.0) { 1.0 } else { 0.0 })) {
                                self.v_r = self.v_v;
                                self.v_g = self.v_p;
                                self.v_b = self.v_q;
                            }
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2214_index: f64) -> f64 {
        let _ = (match ((self.v_renderers.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l2214_index;
                    self.f_callback_4438(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l2214_index;
                    self.f_callback_4699(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l2214_index;
                    self.f_callback_4938(arg_0)
                })
            }
            _ => f64::NAN,
        });
        if pb::truth(
            (if (self.v_pctIntoXFade) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_r0 = self.v_r;
            self.v_g0 = self.v_g;
            self.v_b0 = self.v_b;
            let _ = (match ((self.v_renderers.clone()).get(self.v_nextMode)) as usize {
                0 => {
                    ({
                        let arg_0: f64 = v_l2214_index;
                        self.f_callback_4438(arg_0)
                    })
                }
                1 => {
                    ({
                        let arg_0: f64 = v_l2214_index;
                        self.f_callback_4699(arg_0)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = v_l2214_index;
                        self.f_callback_4938(arg_0)
                    })
                }
                _ => f64::NAN,
            });
            let _ = ({
                let arg_0: f64 = self.v_r0;
                let arg_1: f64 = self.v_g0;
                let arg_2: f64 = self.v_b0;
                let arg_3: f64 = self.v_r;
                let arg_4: f64 = self.v_g;
                let arg_5: f64 = self.v_b;
                self.f_blend(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5)
            });
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
                self.pb.rgb(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
