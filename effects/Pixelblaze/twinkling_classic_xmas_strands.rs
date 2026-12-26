// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/HmcfJWiJTtXFYhrsF
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 15a03bcea2bd285f1262a67dfe6a4986da0e6492b740976431f02b506eef02af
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
    id: "pixelblaze:15a03bcea2bd285f1262a67dfe6a4986da0e6492b740976431f02b506eef02af",
    name: "Twinkling Classic Xmas Strands",
    source: "Pixelblaze",
    sha256: Some("15a03bcea2bd285f1262a67dfe6a4986da0e6492b740976431f02b506eef02af"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Cycle Time", "number", 0, 100, 50),
        Parameter::new("pb1", "Twinkles", "number", 0, 100, 50),
        Parameter::new("pb2", "Auto Fade Palettes", "number", 0, 100, 50),
        Parameter::new("pb3", "Manual Palette Select", "number", 0, 100, 50),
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
    v_autoFadePalettes: f64,
    v_color: f64,
    v_colorCount: f64,
    v_elapsedTime: f64,
    v_h: f64,
    v_i: f64,
    v_lifetime: f64,
    v_palPct: f64,
    v_palette: f64,
    v_paletteCount: f64,
    v_palettes: Volume,
    v_pixels: Buffer,
    v_randoms: Buffer,
    v_runPct: f64,
    v_s: f64,
    v_seed: f64,
    v_t1: f64,
    v_totalBalls: f64,
    v_twinkler: f64,
    v_twinkliness: f64,
    v_urnBallsOfColor: Buffer,
    v_v: f64,
    v_xs: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_autoFadePalettes = f64::NAN;
        self.v_color = f64::NAN;
        self.v_colorCount = f64::NAN;
        self.v_elapsedTime = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lifetime = f64::NAN;
        self.v_palPct = f64::NAN;
        self.v_palette = f64::NAN;
        self.v_paletteCount = f64::NAN;
        self.v_runPct = f64::NAN;
        self.v_s = f64::NAN;
        self.v_seed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_totalBalls = f64::NAN;
        self.v_twinkler = f64::NAN;
        self.v_twinkliness = f64::NAN;
        self.v_v = f64::NAN;
        self.v_xs = f64::NAN;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_colorCount = 5.0;
        self.v_paletteCount = 3.0;
        self.v_palettes = Volume::zeros(self.v_paletteCount);
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_i) < (self.v_paletteCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_palettes.clone();
                    let key = self.v_i;
                    let val = Grid::zeros(self.v_colorCount);
                    buf.set(key, val)
                });
                let _ = ({
                    self.v_color = 0.0;
                    self.v_color
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_color;
                                self.v_color += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_color) < (self.v_colorCount) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = (self.v_palettes.clone()).row(self.v_i);
                            let key = self.v_color;
                            let val = Buffer::zeros(3.0);
                            buf.set(key, val)
                        });
                        let _ = (((self.v_palettes.clone()).row(self.v_i)).row(self.v_color))
                            .set(1.0, 1.0);
                        let _ = (((self.v_palettes.clone()).row(self.v_i)).row(self.v_color))
                            .set(2.0, 1.0);
                    }
                }
            }
        }
        0.0;
        self.v_twinkliness = 1.0;
        self.v_autoFadePalettes = 1.0;
        0.0;
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.0);
            self.f_setHSV(0.0, 0.0, arg_2, 1.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.33);
            self.f_setHSV(0.0, 1.0, arg_2, 1.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.03);
            self.f_setHSV(0.0, 2.0, arg_2, 1.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.66);
            self.f_setHSV(0.0, 3.0, arg_2, 1.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.95);
            self.f_setHSV(0.0, 4.0, arg_2, 1.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.999);
            self.f_setHSV(1.0, 0.0, arg_2, 0.7, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.33);
            self.f_setHSV(1.0, 1.0, arg_2, 0.21, 0.2)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.03);
            self.f_setHSV(1.0, 2.0, arg_2, 0.7, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.5);
            self.f_setHSV(1.0, 3.0, arg_2, 0.3, 0.3)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.85);
            self.f_setHSV(1.0, 4.0, arg_2, 0.9, 0.8)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.0);
            self.f_setHSV(2.0, 0.0, arg_2, 0.2, 0.4)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.33);
            self.f_setHSV(2.0, 1.0, arg_2, 1.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.8);
            self.f_setHSV(2.0, 2.0, arg_2, 0.0, 0.6)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.66);
            self.f_setHSV(2.0, 3.0, arg_2, 1.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = self.f_fromH(0.74);
            self.f_setHSV(2.0, 4.0, arg_2, 1.0, 1.0)
        });
        self.v_urnBallsOfColor = Buffer::zeros(self.v_colorCount);
        self.v_seed = self.pb.random(65535.0);
        self.v_xs = self.v_seed;
        self.v_randoms = Buffer::zeros(132.0);
        0.0;
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_randoms.clone();
                    let key = self.v_i;
                    let val = self.f_prf();
                    buf.set(key, val)
                });
            }
        }
        let _ = self.f_setup();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderCycleTime(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderTwinkles(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderAutoFadePalettes(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderManualPaletteSelect(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3443_delta: f64) -> f64 {
        self.v_elapsedTime = ((self.v_elapsedTime) + ((v_l3443_delta) / (1000.0)));
        if pb::truth(
            (if (self.v_elapsedTime) > (self.v_lifetime) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_elapsedTime = 0.0;
        }
        self.v_runPct = ((self.v_elapsedTime) / (self.v_lifetime));
        self.v_t1 = self.pb.time(((1.0) / (65.536)));
        if pb::truth(self.v_autoFadePalettes) {
            let _ = ({
                let arg_0: f64 = self.v_runPct;
                self.f_setPal(arg_0)
            });
        }
        f64::NAN
    }
    fn f_fixH(&mut self, mut v_l4637_pH: f64) -> f64 {
        v_l4637_pH = (((v_l4637_pH) % (1.0)) + (if (v_l4637_pH) < (0.0) { 1.0 } else { 0.0 }));
        return wave((((v_l4637_pH) - (0.5)) / (2.0)));
        f64::NAN
    }
    fn f_fromH(&mut self, mut v_l4764__h: f64) -> f64 {
        v_l4764__h = (((v_l4764__h) % (1.0)) + (if (v_l4764__h) < (0.0) { 1.0 } else { 0.0 }));
        if pb::truth((if (v_l4764__h) == (0.0) { 1.0 } else { 0.0 })) {
            return 0.0;
        } else {
            return (((f64::asin((((2.0) * (v_l4764__h)) - (1.0)))) / (PI)) + (0.5));
        }
        f64::NAN
    }
    fn f_hDistance(&mut self, mut v_l4368_y1: f64, mut v_l4368_y2: f64) -> f64 {
        let mut v_l4368_distance: f64 = f64::NAN;
        v_l4368_distance = ((v_l4368_y2) - (v_l4368_y1));
        if pb::truth(
            (if (f64::abs(v_l4368_distance)) < (0.5) {
                1.0
            } else {
                0.0
            }),
        ) {
            return v_l4368_distance;
        }
        if pb::truth(
            (if (v_l4368_y2) > (v_l4368_y1) {
                1.0
            } else {
                0.0
            }),
        ) {
            return ((v_l4368_distance) - (1.0));
        }
        return ((v_l4368_distance) + (1.0));
        f64::NAN
    }
    fn f_initBalanced(&mut self) -> f64 {
        let mut v_l5314_replacementTail: f64 = f64::NAN;
        self.v_totalBalls = (((self.v_colorCount) * (1.0)) + (0.0));
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_i) < (self.v_totalBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_urnBallsOfColor.clone();
                    let key = ((self.v_i) % (self.v_colorCount));
                    let old = buf.get(key);
                    let new = buf.set(key, old + 1.0);
                    old
                });
            }
        }
        v_l5314_replacementTail = ((self.v_colorCount) - (1.0));
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = 0.0;
            let val = ({
                let arg_0: f64 = (-(1.0));
                self.f_pickAColor(arg_0)
            });
            buf.set(key, val)
        });
        let _ = ({
            self.v_i = 1.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if (self.v_i) >= (v_l5314_replacementTail) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_urnBallsOfColor.clone();
                        let key =
                            (self.v_pixels.clone()).get(((self.v_i) - (v_l5314_replacementTail)));
                        let old = buf.get(key);
                        let new = buf.set(key, old + 1.0);
                        old
                    });
                    let _ = ({
                        let old = self.v_totalBalls;
                        self.v_totalBalls += 1.0;
                        old
                    });
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = ({
                        let arg_0: f64 = (self.v_pixels.clone()).get(((self.v_i) - (1.0)));
                        self.f_pickAColor(arg_0)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_pickAColor(&mut self, mut v_l6215_exclude: f64) -> f64 {
        let mut v_l6215_ballsProcessed: f64 = f64::NAN;
        let mut v_l6215_excludedCount: f64 = f64::NAN;
        let mut v_l6215_i: f64 = f64::NAN;
        let mut v_l6215_pickedColor: f64 = f64::NAN;
        v_l6215_ballsProcessed = 0.0;
        v_l6215_excludedCount = (if pb::truth((if (v_l6215_exclude) < (0.0) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            (self.v_urnBallsOfColor.clone()).get(v_l6215_exclude)
        });
        v_l6215_pickedColor = f64::floor(
            ({
                let (__arg0,) = (((self.v_totalBalls) - (v_l6215_excludedCount)),);
                self.pb.random(__arg0)
            }),
        );
        let _ = ({
            v_l6215_i = 0.0;
            v_l6215_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6215_i;
                        v_l6215_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6215_i) < (self.v_colorCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    ({
                        let __lhs = (if (v_l6215_i) == (v_l6215_exclude) {
                            1.0
                        } else {
                            0.0
                        });
                        if !pb::truth(__lhs) {
                            (if ((self.v_urnBallsOfColor.clone()).get(v_l6215_i)) == (0.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    continue;
                }
                v_l6215_ballsProcessed =
                    ((v_l6215_ballsProcessed) + ((self.v_urnBallsOfColor.clone()).get(v_l6215_i)));
                if pb::truth(
                    (if (v_l6215_pickedColor) < (v_l6215_ballsProcessed) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
            }
        }
        let _ = ({
            let buf = self.v_urnBallsOfColor.clone();
            let key = v_l6215_i;
            let old = buf.get(key);
            let new = buf.set(key, old - 1.0);
            old
        });
        let _ = ({
            let old = self.v_totalBalls;
            self.v_totalBalls -= 1.0;
            old
        });
        return v_l6215_i;
        f64::NAN
    }
    fn f_prf(&mut self) -> f64 {
        f64::abs((((self.f_xorshift()) / (100.0)) % (1.0)))
    }
    fn f_render(&mut self, mut v_l3653_index: f64) -> f64 {
        let mut v_l3653_color: Buffer = Default::default();
        let mut v_l3653_nextColor: Buffer = Default::default();
        v_l3653_color = ((self.v_palettes.clone()).row(self.v_palette))
            .row((self.v_pixels.clone()).get(v_l3653_index));
        v_l3653_nextColor = ((self.v_palettes.clone())
            .row((((self.v_palette) + (1.0)) % (self.v_paletteCount))))
        .row((self.v_pixels.clone()).get(v_l3653_index));
        self.v_h = (((v_l3653_color.clone()).get(0.0))
            + ((self.v_palPct)
                * ({
                    let arg_0: f64 = (v_l3653_color.clone()).get(0.0);
                    let arg_1: f64 = (v_l3653_nextColor.clone()).get(0.0);
                    self.f_hDistance(arg_0, arg_1)
                })));
        self.v_h = (((self.v_h) % (1.0)) + (if (self.v_h) < (0.0) { 1.0 } else { 0.0 }));
        self.v_s = ((((1.0) - (self.v_palPct)) * ((v_l3653_color.clone()).get(1.0)))
            + ((self.v_palPct) * ((v_l3653_nextColor.clone()).get(1.0))));
        self.v_v = ((((1.0) - (self.v_palPct)) * ((v_l3653_color.clone()).get(2.0)))
            + ((self.v_palPct) * ((v_l3653_nextColor.clone()).get(2.0))));
        self.v_twinkler = ({
            let arg_1: f64 = ((132.0) * ((1.0) - ((0.9) * (self.v_twinkliness))));
            let arg_2: f64 = (self.v_randoms.clone()).get(v_l3653_index);
            self.f_twinkle(1.0, arg_1, arg_2, 1.0)
        });
        self.v_twinkler = ((self.v_twinkler)
            * (if (self.pb.random(1000.0)) > ((5.0) * (self.v_twinkliness)) {
                1.0
            } else {
                0.0
            }));
        if pb::truth(
            (if (self.v_twinkliness) > (0.99) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_twinkler = ((self.v_twinkler) % (1.0));
        }
        if pb::truth(
            (if (self.v_twinkliness) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_twinkler = 0.25;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = self.v_h;
                    self.f_fixH(arg_0)
                }),
                f64::sqrt(self.v_s),
                (((self.v_v) * (self.v_v)) * (self.v_twinkler)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_setHSV(
        &mut self,
        mut v_l1604_pal: f64,
        mut v_l1604_color: f64,
        mut v_l1604__h: f64,
        mut v_l1604__s: f64,
        mut v_l1604__v: f64,
    ) -> f64 {
        let _ = ({
            let buf = ((self.v_palettes.clone()).row(v_l1604_pal)).row(v_l1604_color);
            let key = 0.0;
            let val = v_l1604__h;
            buf.set(key, val)
        });
        let _ = ({
            let buf = ((self.v_palettes.clone()).row(v_l1604_pal)).row(v_l1604_color);
            let key = 1.0;
            let val = v_l1604__s;
            buf.set(key, val)
        });
        let _ = ({
            let buf = ((self.v_palettes.clone()).row(v_l1604_pal)).row(v_l1604_color);
            let key = 2.0;
            let val = v_l1604__v;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_setPal(&mut self, mut v_l2309__v: f64) -> f64 {
        self.v_palette = min(
            f64::floor(((v_l2309__v) * (self.v_paletteCount))),
            ((self.v_paletteCount) - (1.0)),
        );
        self.v_palPct = (((self.v_paletteCount) * (v_l2309__v)) % (1.0));
        f64::NAN
    }
    fn f_setup(&mut self) -> f64 {
        let _ = self.f_initBalanced();
        self.v_autoFadePalettes = 1.0;
        self.v_twinkliness = 0.5;
        self.v_lifetime = 15.0;
        f64::NAN
    }
    fn f_sliderAutoFadePalettes(&mut self, mut v_l1970__v: f64) -> f64 {
        self.v_autoFadePalettes = (if (v_l1970__v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderCycleTime(&mut self, mut v_l1808__v: f64) -> f64 {
        self.v_lifetime = ((5.5) + ((v_l1808__v) * (30.0)));
        f64::NAN
    }
    fn f_sliderManualPaletteSelect(&mut self, mut v_l2415__v: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = ((v_l2415__v) % (1.0));
            self.f_setPal(arg_0)
        });
        f64::NAN
    }
    fn f_sliderTwinkles(&mut self, mut v_l1891__v: f64) -> f64 {
        self.v_twinkliness = v_l1891__v;
        f64::NAN
    }
    fn f_twinkle(
        &mut self,
        mut v_l7575_tD: f64,
        mut v_l7575_period: f64,
        mut v_l7575_offset: f64,
        mut v_l7575_peak: f64,
    ) -> f64 {
        let mut v_l7575_t: f64 = f64::NAN;
        let mut v_l7575_v: f64 = f64::NAN;
        v_l7575_t = ((v_l7575_period)
            * (((self.pb.time(((v_l7575_period) / (65.536)))) + (v_l7575_offset)) % (1.0)));
        if pb::truth((if (v_l7575_t) < (v_l7575_tD) { 1.0 } else { 0.0 })) {
            v_l7575_v =
                ((f64::abs(f64::sin(((((v_l7575_t) / (v_l7575_tD)) + (0.5)) * (PI))))) + (1.0));
            return ((((v_l7575_peak) + (1.5)) * (((1.0) / (v_l7575_v)) - (0.5))) + (0.25));
        } else {
            return 0.25;
        }
        f64::NAN
    }
    fn f_xorshift(&mut self) -> f64 {
        self.v_xs = f64::from(
            pb::int(self.v_xs)
                ^ pb::int(f64::from(
                    pb::int(self.v_xs).wrapping_shl(pb::int(7.0) as u32),
                )),
        );
        self.v_xs = f64::from(
            pb::int(self.v_xs)
                ^ pb::int(f64::from(
                    pb::int(self.v_xs).wrapping_shr(pb::int(9.0) as u32),
                )),
        );
        self.v_xs = f64::from(
            pb::int(self.v_xs)
                ^ pb::int(f64::from(
                    pb::int(self.v_xs).wrapping_shl(pb::int(8.0) as u32),
                )),
        );
        return self.v_xs;
        f64::NAN
    }
}
