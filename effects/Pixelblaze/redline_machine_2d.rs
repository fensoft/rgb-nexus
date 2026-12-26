// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/pxbNETgntKZhzRnL7
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 9a5e1b65e9e34333860aff4ed506ab24174e0ff3ee07cc04ebb0f7019b6562f8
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
    id: "pixelblaze:9a5e1b65e9e34333860aff4ed506ab24174e0ff3ee07cc04ebb0f7019b6562f8",
    name: "Redline Machine 2D",
    source: "Pixelblaze",
    sha256: Some("9a5e1b65e9e34333860aff4ed506ab24174e0ff3ee07cc04ebb0f7019b6562f8"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Intensity", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Cyan", "number", 0, 100, 50),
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
    v_accentLevel: f64,
    v_accentPhase: f64,
    v_beat: f64,
    v_cyanAmount: f64,
    v_energy: f64,
    v_intensity: f64,
    v_mode: f64,
    v_palette: f64,
    v_phrase: f64,
    v_phraseTime: f64,
    v_score: f64,
    v_scoreSpeed: f64,
    v_step: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_accentLevel = f64::NAN;
        self.v_accentPhase = f64::NAN;
        self.v_beat = f64::NAN;
        self.v_cyanAmount = f64::NAN;
        self.v_energy = f64::NAN;
        self.v_intensity = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_palette = f64::NAN;
        self.v_phrase = f64::NAN;
        self.v_phraseTime = f64::NAN;
        self.v_score = f64::NAN;
        self.v_scoreSpeed = f64::NAN;
        self.v_step = f64::NAN;
        self.v_intensity = 1.0;
        self.v_scoreSpeed = 1.0;
        self.v_cyanAmount = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderIntensity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderCyan(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1401_delta: f64) -> f64 {
        self.v_score = ({
            let (__arg0,) = (((0.91552734) / (self.v_scoreSpeed)),);
            self.pb.time(__arg0)
        });
        self.v_beat = ({
            let (__arg0,) = (((0.00715256) / (self.v_scoreSpeed)),);
            self.pb.time(__arg0)
        });
        self.v_phraseTime = pb::frac(((self.v_score) * (8.0)));
        self.v_phrase = f64::floor(((self.v_score) * (8.0)));
        self.v_step = f64::floor(((self.v_phraseTime) * (4.0)));
        if pb::truth((if (self.v_phrase) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_energy = 0.3;
            self.v_mode = 0.0;
            self.v_palette = 0.0;
        } else {
            if pb::truth((if (self.v_phrase) == (1.0) { 1.0 } else { 0.0 })) {
                self.v_energy = 0.48;
                self.v_mode = 1.0;
                self.v_palette = 0.0;
            } else {
                if pb::truth((if (self.v_phrase) == (2.0) { 1.0 } else { 0.0 })) {
                    self.v_energy = 0.62;
                    self.v_mode = 2.0;
                    self.v_palette = 0.0;
                } else {
                    if pb::truth((if (self.v_phrase) == (3.0) { 1.0 } else { 0.0 })) {
                        self.v_energy = 0.78;
                        self.v_mode = 3.0;
                        self.v_palette = 0.0;
                    } else {
                        if pb::truth((if (self.v_phrase) == (4.0) { 1.0 } else { 0.0 })) {
                            self.v_energy = 0.25;
                            self.v_mode = 0.0;
                            self.v_palette = 0.5;
                        } else {
                            if pb::truth((if (self.v_phrase) == (5.0) { 1.0 } else { 0.0 })) {
                                self.v_energy = 0.7;
                                self.v_mode = 1.0;
                                self.v_palette = 0.5;
                            } else {
                                if pb::truth((if (self.v_phrase) == (6.0) { 1.0 } else { 0.0 })) {
                                    self.v_energy = 0.86;
                                    self.v_mode = 2.0;
                                    self.v_palette = 1.0;
                                } else {
                                    self.v_energy = 1.0;
                                    self.v_mode = 3.0;
                                    self.v_palette = 1.0;
                                }
                            }
                        }
                    }
                }
            }
        }
        self.v_energy = min(1.0, ((self.v_energy) * (self.v_intensity)));
        self.v_accentPhase = pb::frac(((self.v_score) * (11.0)));
        self.v_accentLevel = (if pb::truth((if (self.v_palette) == (0.5) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            max(
                0.0,
                ((1.0) - ((f64::abs(((self.v_accentPhase) - (0.5)))) * (12.0))),
            )
        });
        f64::NAN
    }
    fn f_blockField(&mut self, mut v_l2380_x: f64, mut v_l2380_y: f64) -> f64 {
        let mut v_l2380_band: f64 = f64::NAN;
        let mut v_l2380_blockX: f64 = f64::NAN;
        let mut v_l2380_blockY: f64 = f64::NAN;
        let mut v_l2380_box: f64 = f64::NAN;
        let mut v_l2380_checker: f64 = f64::NAN;
        let mut v_l2380_density: f64 = f64::NAN;
        let mut v_l2380_foldedX: f64 = f64::NAN;
        let mut v_l2380_foldedY: f64 = f64::NAN;
        let mut v_l2380_rail: f64 = f64::NAN;
        v_l2380_density = ((4.0) + (f64::floor(((self.v_energy) * (10.0)))));
        v_l2380_blockX = f64::floor(((v_l2380_x) * (v_l2380_density)));
        v_l2380_blockY =
            f64::floor(((v_l2380_y) * ((3.0) + (f64::floor(((self.v_energy) * (7.0)))))));
        v_l2380_checker = ((((v_l2380_blockX) + (v_l2380_blockY)) + (self.v_step)) % (2.0));
        v_l2380_foldedX = ((f64::abs(((v_l2380_x) - (0.5)))) * (2.0));
        v_l2380_foldedY = ((f64::abs(((v_l2380_y) - (0.5)))) * (2.0));
        v_l2380_band = ((1.0)
            - (min(
                1.0,
                ((f64::abs(
                    ((pb::frac(
                        (((v_l2380_x) * ((2.0) + (self.v_step)))
                            - ((self.v_phraseTime) * ((1.0) + ((self.v_energy) * (3.0))))),
                    )) - (0.5)),
                )) * ((5.0) + ((v_l2380_density) * (0.45)))),
            )));
        v_l2380_rail = ((1.0)
            - (min(
                1.0,
                ((f64::abs(
                    ((pb::frac(
                        (((v_l2380_y) * ((4.0) + ((self.v_step) * (2.0))))
                            + ((self.v_phraseTime) * (2.0))),
                    )) - (0.5)),
                )) * ((7.0) + ((self.v_energy) * (3.0)))),
            )));
        v_l2380_box = max(
            v_l2380_foldedX,
            ((v_l2380_foldedY) * ((1.4) + (self.v_energy))),
        );
        if pb::truth((if (self.v_mode) == (0.0) { 1.0 } else { 0.0 })) {
            return max(
                ((v_l2380_band) * ((0.35) + ((v_l2380_checker) * (0.65)))),
                ((v_l2380_rail) * (0.55)),
            );
        }
        if pb::truth((if (self.v_mode) == (1.0) { 1.0 } else { 0.0 })) {
            return max(
                ((v_l2380_checker)
                    * (if pb::truth((if (v_l2380_box) > (0.28) { 1.0 } else { 0.0 })) {
                        0.88
                    } else {
                        0.12
                    })),
                v_l2380_band,
            );
        }
        if pb::truth((if (self.v_mode) == (2.0) { 1.0 } else { 0.0 })) {
            return max(
                ((v_l2380_rail) * ((1.0) - (v_l2380_foldedX))),
                ((v_l2380_band)
                    * (if pb::truth((if (v_l2380_box) > (0.52) { 1.0 } else { 0.0 })) {
                        1.0
                    } else {
                        0.18
                    })),
            );
        }
        return max(
            ((v_l2380_checker)
                * (if pb::truth((if (v_l2380_box) > (0.18) { 1.0 } else { 0.0 })) {
                    1.0
                } else {
                    0.0
                })),
            max(v_l2380_band, v_l2380_rail),
        );
        f64::NAN
    }
    fn f_cyanOrnamentField(&mut self, mut v_l4628_x: f64, mut v_l4628_y: f64) -> f64 {
        let mut v_l4628_curve: f64 = f64::NAN;
        let mut v_l4628_dash: f64 = f64::NAN;
        let mut v_l4628_fold: f64 = f64::NAN;
        let mut v_l4628_shape: f64 = f64::NAN;
        let mut v_l4628_shoot: f64 = f64::NAN;
        v_l4628_fold = ((f64::abs(((v_l4628_x) - (0.5)))) * (2.0));
        v_l4628_curve = ((1.0)
            - (min(
                1.0,
                ((f64::abs(
                    ((v_l4628_y) - ((0.16) + (((v_l4628_fold) * (v_l4628_fold)) * (0.62)))),
                )) * (22.0)),
            )));
        v_l4628_shoot = ((1.0)
            - (min(
                1.0,
                ((f64::abs(((v_l4628_x) - ((0.18) + (((v_l4628_y) * (v_l4628_y)) * (0.64))))))
                    * (24.0)),
            )));
        v_l4628_dash = (if pb::truth(
            (if (pb::frac(
                ((((v_l4628_x) * (9.0)) + ((v_l4628_y) * (7.0))) + ((self.v_accentPhase) * (2.0))),
            )) < (0.38)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.0
        });
        v_l4628_shape = ((max(v_l4628_curve, ((v_l4628_shoot) * (0.72)))) * (v_l4628_dash));
        return (if pb::truth((if (v_l4628_shape) > (0.32) { 1.0 } else { 0.0 })) {
            v_l4628_shape
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_glyphField(&mut self, mut v_l3914_x: f64, mut v_l3914_y: f64) -> f64 {
        let mut v_l3914_cell: f64 = f64::NAN;
        let mut v_l3914_glyph: f64 = f64::NAN;
        let mut v_l3914_gx: f64 = f64::NAN;
        let mut v_l3914_thick: f64 = f64::NAN;
        v_l3914_cell = f64::floor(((v_l3914_x) * (3.0)));
        v_l3914_gx = pb::frac(((v_l3914_x) * (3.0)));
        v_l3914_thick = ((0.09) + ((self.v_energy) * (0.055)));
        v_l3914_glyph = 0.0;
        if pb::truth((if (v_l3914_cell) == (0.0) { 1.0 } else { 0.0 })) {
            v_l3914_glyph = max(
                ({
                    let arg_0: f64 = v_l3914_gx;
                    let arg_2: f64 = ((0.12) + (v_l3914_thick));
                    self.f_inside(arg_0, 0.12, arg_2)
                }),
                max(
                    (({
                        let arg_0: f64 = v_l3914_y;
                        let arg_2: f64 = ((0.12) + (v_l3914_thick));
                        self.f_inside(arg_0, 0.12, arg_2)
                    }) * ({
                        let arg_0: f64 = v_l3914_gx;
                        self.f_inside(arg_0, 0.12, 0.82)
                    })),
                    max(
                        (({
                            let arg_0: f64 = v_l3914_y;
                            let arg_2: f64 = ((0.46) + (v_l3914_thick));
                            self.f_inside(arg_0, 0.46, arg_2)
                        }) * ({
                            let arg_0: f64 = v_l3914_gx;
                            self.f_inside(arg_0, 0.12, 0.76)
                        })),
                        (({
                            let arg_0: f64 = v_l3914_gx;
                            let arg_2: f64 = ((0.72) + (v_l3914_thick));
                            self.f_inside(arg_0, 0.72, arg_2)
                        }) * ({
                            let arg_0: f64 = v_l3914_y;
                            self.f_inside(arg_0, 0.12, 0.52)
                        })),
                    ),
                ),
            );
        } else {
            if pb::truth((if (v_l3914_cell) == (1.0) { 1.0 } else { 0.0 })) {
                v_l3914_glyph = min(
                    1.0,
                    (({
                        let arg_0: f64 = f64::abs(((v_l3914_gx) - (v_l3914_y)));
                        let arg_2: f64 = v_l3914_thick;
                        self.f_inside(arg_0, 0.0, arg_2)
                    }) + ({
                        let arg_0: f64 = f64::abs((((v_l3914_gx) + (v_l3914_y)) - (1.0)));
                        let arg_2: f64 = v_l3914_thick;
                        self.f_inside(arg_0, 0.0, arg_2)
                    })),
                );
            } else {
                v_l3914_glyph = max(
                    ({
                        let arg_0: f64 = v_l3914_gx;
                        let arg_2: f64 = ((0.12) + (v_l3914_thick));
                        self.f_inside(arg_0, 0.12, arg_2)
                    }),
                    (({
                        let arg_0: f64 = v_l3914_y;
                        let arg_2: f64 = ((0.78) + (v_l3914_thick));
                        self.f_inside(arg_0, 0.78, arg_2)
                    }) * ({
                        let arg_0: f64 = v_l3914_gx;
                        self.f_inside(arg_0, 0.12, 0.86)
                    })),
                );
            }
        }
        return v_l3914_glyph;
        f64::NAN
    }
    fn f_inside(&mut self, mut v_l2312_v: f64, mut v_l2312_lo: f64, mut v_l2312_hi: f64) -> f64 {
        return (if pb::truth(
            ({
                let __lhs = (if (v_l2312_v) >= (v_l2312_lo) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l2312_v) <= (v_l2312_hi) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l5437_index: f64,
        mut v_l5437_x: f64,
        mut v_l5437_y: f64,
    ) -> f64 {
        let mut v_l5437_cyan: f64 = f64::NAN;
        let mut v_l5437_dx: f64 = f64::NAN;
        let mut v_l5437_dy: f64 = f64::NAN;
        let mut v_l5437_finalPunctuation: f64 = f64::NAN;
        let mut v_l5437_hero: f64 = f64::NAN;
        let mut v_l5437_hitWidth: f64 = f64::NAN;
        let mut v_l5437_hot: f64 = f64::NAN;
        let mut v_l5437_lx: f64 = f64::NAN;
        let mut v_l5437_ly: f64 = f64::NAN;
        let mut v_l5437_ornament: f64 = f64::NAN;
        let mut v_l5437_r: f64 = f64::NAN;
        let mut v_l5437_red: f64 = f64::NAN;
        let mut v_l5437_surfaceGlow: f64 = f64::NAN;
        let mut v_l5437_theta: f64 = f64::NAN;
        let mut v_l5437_value: f64 = f64::NAN;
        let mut v_l5437_white: f64 = f64::NAN;
        v_l5437_hero = ({
            let __lhs = (if (v_l5437_y) >= (0.25) { 1.0 } else { 0.0 });
            if pb::truth(__lhs) {
                (if (v_l5437_y) < (0.75) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        });
        v_l5437_finalPunctuation = ({
            let __lhs = (if (self.v_phrase) == (7.0) { 1.0 } else { 0.0 });
            if pb::truth(__lhs) {
                (if (self.v_phraseTime) > (0.72) {
                    1.0
                } else {
                    0.0
                })
            } else {
                __lhs
            }
        });
        if pb::truth(v_l5437_hero) {
            v_l5437_lx = v_l5437_x;
            v_l5437_ly = (((v_l5437_y) - (0.25)) * (2.0));
            v_l5437_value = (if pb::truth(
                ({
                    let __lhs = (if (self.v_phrase) == (4.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        v_l5437_finalPunctuation
                    } else {
                        __lhs
                    }
                }),
            ) {
                ({
                    let arg_0: f64 = v_l5437_lx;
                    let arg_1: f64 = v_l5437_ly;
                    self.f_glyphField(arg_0, arg_1)
                })
            } else {
                ({
                    let arg_0: f64 = v_l5437_lx;
                    let arg_1: f64 = v_l5437_ly;
                    self.f_blockField(arg_0, arg_1)
                })
            });
        } else {
            v_l5437_dx = ((v_l5437_x)
                - (if pb::truth((if (v_l5437_x) < (0.5) { 1.0 } else { 0.0 })) {
                    0.25
                } else {
                    0.75
                }));
            v_l5437_dy = ((v_l5437_y)
                - (if pb::truth((if (v_l5437_y) < (0.25) { 1.0 } else { 0.0 })) {
                    0.125
                } else {
                    0.875
                }));
            v_l5437_lx = (((v_l5437_dx) + (0.25)) * (2.0));
            v_l5437_ly = (((v_l5437_dy) + (0.125)) * (4.0));
            if pb::truth(
                ({
                    let __lhs = (if (self.v_phrase) == (3.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        ({
                            let __lhs = (if (self.v_phrase) == (7.0) { 1.0 } else { 0.0 });
                            if pb::truth(__lhs) {
                                (if !pb::truth(v_l5437_finalPunctuation) {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                v_l5437_value = ({
                    let arg_0: f64 = v_l5437_lx;
                    let arg_1: f64 = v_l5437_ly;
                    self.f_blockField(arg_0, arg_1)
                });
            } else {
                v_l5437_r =
                    ((f64::sqrt((((v_l5437_dx) * (v_l5437_dx)) + ((v_l5437_dy) * (v_l5437_dy)))))
                        * (3.5777));
                v_l5437_theta = (((atan2(v_l5437_dy, v_l5437_dx)) / (TAU)) + (0.5));
                v_l5437_value = ({
                    let arg_0: f64 = v_l5437_theta;
                    let arg_1: f64 = v_l5437_r;
                    self.f_targetField(arg_0, arg_1)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = v_l5437_finalPunctuation;
                if pb::truth(__lhs) {
                    (if (self.v_beat) < (0.22) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l5437_value = ((1.0) - (v_l5437_value));
        }
        v_l5437_hitWidth = ((0.06) + ((self.v_energy) * (0.08)));
        v_l5437_white = (if pb::truth(
            ({
                let __lhs = (if (self.v_beat) < (v_l5437_hitWidth) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l5437_value) > (0.5) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            0.62
        } else {
            0.0
        });
        if pb::truth(
            ({
                let __lhs = (if (self.v_phrase) == (3.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (self.v_phrase) == (7.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l5437_white = max(
                v_l5437_white,
                (if pb::truth(
                    (if (self.v_beat) < ((v_l5437_hitWidth) * (0.55)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    ((v_l5437_value) * (0.62))
                } else {
                    0.0
                }),
            );
        }
        v_l5437_surfaceGlow = ((0.025) + ((self.v_energy) * (0.035)));
        v_l5437_hot = (((v_l5437_surfaceGlow)
            + ((v_l5437_value) * ((1.0) - (v_l5437_surfaceGlow))))
            * ((0.58) + ((self.v_energy) * (0.42))));
        v_l5437_cyan = (if pb::truth((if (self.v_palette) == (0.5) { 1.0 } else { 0.0 })) {
            ((v_l5437_hot) * (self.v_cyanAmount))
        } else {
            0.0
        });
        v_l5437_red = (if pb::truth((if (self.v_palette) == (0.5) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            v_l5437_hot
        });
        if pb::truth(
            ({
                let __lhs = (if (self.v_accentLevel) > (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_cyanAmount) > (0.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l5437_ornament = (((({
                let arg_0: f64 = v_l5437_lx;
                let arg_1: f64 = v_l5437_ly;
                self.f_cyanOrnamentField(arg_0, arg_1)
            }) * (self.v_accentLevel))
                * (self.v_cyanAmount))
                * (0.95));
            v_l5437_red = ((v_l5437_red) * ((1.0) - (v_l5437_ornament)));
            v_l5437_cyan = max(v_l5437_cyan, v_l5437_ornament);
        }
        let _ = ({
            self.pb.rgb(
                max(v_l5437_red, v_l5437_white),
                max(v_l5437_cyan, v_l5437_white),
                max(v_l5437_cyan, v_l5437_white),
            );
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderCyan(&mut self, mut v_l1263_v: f64) -> f64 {
        self.v_cyanAmount = v_l1263_v;
        f64::NAN
    }
    fn f_sliderIntensity(&mut self, mut v_l1154_v: f64) -> f64 {
        self.v_intensity = ((0.35) + ((v_l1154_v) * (0.65)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1214_v: f64) -> f64 {
        self.v_scoreSpeed = ((0.5) + (v_l1214_v));
        f64::NAN
    }
    fn f_targetField(&mut self, mut v_l3195_x: f64, mut v_l3195_y: f64) -> f64 {
        let mut v_l3195_core: f64 = f64::NAN;
        let mut v_l3195_ring: f64 = f64::NAN;
        let mut v_l3195_ringCount: f64 = f64::NAN;
        let mut v_l3195_shutter: f64 = f64::NAN;
        let mut v_l3195_spoke: f64 = f64::NAN;
        let mut v_l3195_spokeCount: f64 = f64::NAN;
        v_l3195_ringCount = ((4.0) + (f64::floor(((self.v_energy) * (12.0)))));
        v_l3195_spokeCount = ((6.0) + (f64::floor(((self.v_energy) * (14.0)))));
        v_l3195_ring = ((1.0)
            - (min(
                1.0,
                ((f64::abs(
                    ((pb::frac(
                        (((v_l3195_y) * (v_l3195_ringCount))
                            - ((self.v_phraseTime) * ((1.0) + ((self.v_energy) * (4.0))))),
                    )) - (0.5)),
                )) * ((5.0) + ((v_l3195_ringCount) * (0.5)))),
            )));
        v_l3195_spoke = ((1.0)
            - (min(
                1.0,
                ((f64::abs(
                    ((pb::frac(
                        (((v_l3195_x) * (v_l3195_spokeCount)) + ((self.v_step) * (0.125))),
                    )) - (0.5)),
                )) * ((5.0) + ((v_l3195_spokeCount) * (0.5)))),
            )));
        v_l3195_shutter = (if pb::truth(
            (if (pb::frac(
                (((v_l3195_x) * (4.0))
                    + ((self.v_phraseTime) * ((2.0) + ((self.v_energy) * (4.0))))),
            )) < ((0.12) + ((self.v_energy) * (0.16)))
            {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.0
        });
        v_l3195_core = (if pb::truth(
            (if (v_l3195_y) < ((0.08) + ((self.v_energy) * (0.08))) {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.0
        });
        if pb::truth((if (self.v_mode) == (0.0) { 1.0 } else { 0.0 })) {
            return max(v_l3195_ring, v_l3195_core);
        }
        if pb::truth((if (self.v_mode) == (1.0) { 1.0 } else { 0.0 })) {
            return max(
                ((v_l3195_ring) * ((0.25) + ((v_l3195_spoke) * (0.75)))),
                (((v_l3195_shutter) * ((1.0) - (v_l3195_y))) * (0.8)),
            );
        }
        if pb::truth((if (self.v_mode) == (2.0) { 1.0 } else { 0.0 })) {
            return max(
                ((v_l3195_spoke)
                    * (if pb::truth((if (v_l3195_y) > (0.24) { 1.0 } else { 0.0 })) {
                        1.0
                    } else {
                        0.18
                    })),
                ((v_l3195_ring) * (0.5)),
            );
        }
        return max(
            max(v_l3195_ring, v_l3195_spoke),
            max(v_l3195_core, ((v_l3195_shutter) * (0.85))),
        );
        f64::NAN
    }
}
