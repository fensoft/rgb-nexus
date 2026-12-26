// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/jp7dq47XpcYq2JztT
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 92ef59cf45a37ffbe0a86d415b50dd9bd1b05e6b
// Source: https://github.com/zranger1/PixelblazePatterns/blob/92ef59cf45a37ffbe0a86d415b50dd9bd1b05e6b/2D_and_3D/palette-blending-demo.js
// Source SHA-256: a360ddf81d79d07ea31b9500bd3857184e340de94b642691a04c027bfea0cca7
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
    id: "pixelblaze:a360ddf81d79d07ea31b9500bd3857184e340de94b642691a04c027bfea0cca7",
    name: "Fast Palette Blending",
    source: "Pixelblaze",
    sha256: Some("00d6f575e6255a6031f3e9ff495bd78dcccbf803bdbf855c46ba5485f8a50c6c"),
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
    v_PALETTE_HOLD_TIME: f64,
    v_PALETTE_SIZE: f64,
    v_PALETTE_TRANSITION_TIME: f64,
    v_black_Blue_Magenta_White_gp: Buffer,
    v_blendValue: f64,
    v_currentIndex: f64,
    v_currentPalette: Buffer,
    v_es_landscape_33_gp: Buffer,
    v_heatmap_gp: Buffer,
    v_i: f64,
    v_inTransition: f64,
    v_livecount: f64,
    v_nextIndex: f64,
    v_palettes: Grid,
    v_pct: f64,
    v_pixel1: Buffer,
    v_pixel2: Buffer,
    v_runTime: f64,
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
        self.v_PALETTE_HOLD_TIME = f64::NAN;
        self.v_PALETTE_SIZE = f64::NAN;
        self.v_PALETTE_TRANSITION_TIME = f64::NAN;
        self.v_blendValue = f64::NAN;
        self.v_currentIndex = f64::NAN;
        self.v_i = f64::NAN;
        self.v_inTransition = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_nextIndex = f64::NAN;
        self.v_pct = f64::NAN;
        self.v_runTime = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_black_Blue_Magenta_White_gp = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 42.0, 0.0, 0.0, 45.0, 84.0, 0.0, 0.0, 255.0, 127.0, 42.0, 0.0,
            255.0, 170.0, 255.0, 0.0, 255.0, 212.0, 255.0, 55.0, 255.0, 255.0, 255.0, 255.0, 255.0,
        ]);
        let _ = ({
            let items = self.v_black_Blue_Magenta_White_gp.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l607_v = items.get(ix as f64);
                let mut v_l607_i = ix as f64;
                let mut v_l607_a = items.clone();
                let next = ((v_l607_v) / (255.0));
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_es_landscape_33_gp = Buffer::from_vec(vec![
            0.0, 1.0, 5.0, 0.0, 19.0, 32.0, 23.0, 1.0, 38.0, 161.0, 55.0, 1.0, 63.0, 229.0, 144.0,
            1.0, 66.0, 39.0, 142.0, 74.0, 255.0, 1.0, 4.0, 1.0,
        ]);
        let _ = ({
            let items = self.v_es_landscape_33_gp.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l856_v = items.get(ix as f64);
                let mut v_l856_i = ix as f64;
                let mut v_l856_a = items.clone();
                let next = ((v_l856_v) / (255.0));
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_heatmap_gp = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 128.0, 255.0, 0.0, 0.0, 224.0, 255.0, 255.0, 0.0, 255.0, 255.0,
            255.0, 255.0,
        ]);
        let _ = ({
            let items = self.v_heatmap_gp.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l1057_v = items.get(ix as f64);
                let mut v_l1057_i = ix as f64;
                let mut v_l1057_a = items.clone();
                let next = ((v_l1057_v) / (255.0));
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_palettes = Grid::from_vec(vec![
            self.v_black_Blue_Magenta_White_gp.clone(),
            self.v_es_landscape_33_gp.clone(),
            self.v_heatmap_gp.clone(),
        ]);
        self.v_PALETTE_HOLD_TIME = 5.0;
        self.v_PALETTE_TRANSITION_TIME = 2.0;
        self.v_currentIndex = 0.0;
        self.v_nextIndex = (((self.v_currentIndex) + (1.0)) % ((self.v_palettes.clone()).length()));
        self.v_pixel1 = Buffer::zeros(3.0);
        self.v_pixel2 = Buffer::zeros(3.0);
        self.v_PALETTE_SIZE = 16.0;
        self.v_currentPalette = Buffer::zeros(((4.0) * (self.v_PALETTE_SIZE)));
        self.v_inTransition = 0.0;
        self.v_blendValue = 0.0;
        self.v_runTime = 0.0;
        let _ = ({
            self.palette = Some(self.v_currentPalette.clone());
            f64::NAN
        });
        let _ = ({
            let arg_0: Buffer = (self.v_palettes.clone()).row(self.v_currentIndex);
            let arg_1: Buffer = (self.v_palettes.clone()).row(self.v_nextIndex);
            let arg_2: f64 = self.v_blendValue;
            self.f_buildBlendedPalette(arg_0, arg_1, arg_2)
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
    fn f_beforeRender(&mut self, mut v_l3742_delta: f64) -> f64 {
        self.v_runTime = (((self.v_runTime) + ((v_l3742_delta) / (1000.0))) % (3600.0));
        if pb::truth(self.v_inTransition) {
            if pb::truth(
                (if (self.v_runTime) >= (self.v_PALETTE_TRANSITION_TIME) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_runTime = 0.0;
                self.v_inTransition = 0.0;
                self.v_blendValue = 0.0;
                self.v_currentIndex =
                    (((self.v_currentIndex) + (1.0)) % ((self.v_palettes.clone()).length()));
                self.v_nextIndex =
                    (((self.v_nextIndex) + (1.0)) % ((self.v_palettes.clone()).length()));
            } else {
                self.v_blendValue = ((self.v_runTime) / (self.v_PALETTE_TRANSITION_TIME));
            }
            let _ = ({
                let arg_0: Buffer = (self.v_palettes.clone()).row(self.v_currentIndex);
                let arg_1: Buffer = (self.v_palettes.clone()).row(self.v_nextIndex);
                let arg_2: f64 = self.v_blendValue;
                self.f_buildBlendedPalette(arg_0, arg_1, arg_2)
            });
        } else {
            if pb::truth(
                (if (self.v_runTime) >= (self.v_PALETTE_HOLD_TIME) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_runTime = 0.0;
                self.v_inTransition = 1.0;
            }
        }
        f64::NAN
    }
    fn f_buildBlendedPalette(
        &mut self,
        mut v_l3256_pal1: Buffer,
        mut v_l3256_pal2: Buffer,
        mut v_l3256_blend: f64,
    ) -> f64 {
        let mut v_l3256_entry: f64 = f64::NAN;
        let mut v_l3256_i: f64 = f64::NAN;
        let mut v_l3256_v: f64 = f64::NAN;
        v_l3256_entry = 0.0;
        v_l3256_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3256_i;
                        v_l3256_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3256_i) < (self.v_PALETTE_SIZE) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3256_v = ((v_l3256_i) / (self.v_PALETTE_SIZE));
                let _ = ({
                    let arg_0: f64 = v_l3256_v;
                    let arg_1: Buffer = self.v_pixel1.clone();
                    let arg_2: Buffer = v_l3256_pal1.clone();
                    self.f_paint2(arg_0, arg_1, arg_2)
                });
                let _ = ({
                    let arg_0: f64 = v_l3256_v;
                    let arg_1: Buffer = self.v_pixel2.clone();
                    let arg_2: Buffer = v_l3256_pal2.clone();
                    self.f_paint2(arg_0, arg_1, arg_2)
                });
                let _ = ({
                    let buf = self.v_currentPalette.clone();
                    let key = ({
                        let old = v_l3256_entry;
                        v_l3256_entry += 1.0;
                        old
                    });
                    let val = v_l3256_v;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_currentPalette.clone();
                    let key = ({
                        let old = v_l3256_entry;
                        v_l3256_entry += 1.0;
                        old
                    });
                    let val = pb::mix(
                        (self.v_pixel1.clone()).get(0.0),
                        (self.v_pixel2.clone()).get(0.0),
                        v_l3256_blend,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_currentPalette.clone();
                    let key = ({
                        let old = v_l3256_entry;
                        v_l3256_entry += 1.0;
                        old
                    });
                    let val = pb::mix(
                        (self.v_pixel1.clone()).get(1.0),
                        (self.v_pixel2.clone()).get(1.0),
                        v_l3256_blend,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_currentPalette.clone();
                    let key = ({
                        let old = v_l3256_entry;
                        v_l3256_entry += 1.0;
                        old
                    });
                    let val = pb::mix(
                        (self.v_pixel1.clone()).get(2.0),
                        (self.v_pixel2.clone()).get(2.0),
                        v_l3256_blend,
                    );
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_paint2(
        &mut self,
        mut v_l2034_v: f64,
        mut v_l2034_rgbArray: Buffer,
        mut v_l2034_pal: Buffer,
    ) -> f64 {
        let mut v_l2034_k: f64 = f64::NAN;
        let mut v_l2034_l: f64 = f64::NAN;
        let mut v_l2034_rows: f64 = f64::NAN;
        let mut v_l2034_u: f64 = f64::NAN;
        v_l2034_rows = (((v_l2034_pal.clone()).length()) / (4.0));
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
                    (if (self.v_i) < (v_l2034_rows) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2034_k = (v_l2034_pal.clone()).get(((self.v_i) * (4.0)));
                if pb::truth((if (v_l2034_k) >= (v_l2034_v) { 1.0 } else { 0.0 })) {
                    break;
                }
            }
        }
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if (self.v_i) == (0.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        (if (self.v_i) >= (v_l2034_rows) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if !pb::truth(__lhs) {
                    (if (v_l2034_k) == (v_l2034_v) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_i = ((4.0) * (min(((v_l2034_rows) - (1.0)), self.v_i)));
            let _ = ({
                let buf = v_l2034_rgbArray.clone();
                let key = 0.0;
                let val = (v_l2034_pal.clone()).get(((self.v_i) + (1.0)));
                buf.set(key, val)
            });
            let _ = ({
                let buf = v_l2034_rgbArray.clone();
                let key = 1.0;
                let val = (v_l2034_pal.clone()).get(((self.v_i) + (2.0)));
                buf.set(key, val)
            });
            let _ = ({
                let buf = v_l2034_rgbArray.clone();
                let key = 2.0;
                let val = (v_l2034_pal.clone()).get(((self.v_i) + (3.0)));
                buf.set(key, val)
            });
        } else {
            self.v_i = ((4.0) * ((self.v_i) - (1.0)));
            v_l2034_l = (v_l2034_pal.clone()).get(self.v_i);
            v_l2034_u = (v_l2034_pal.clone()).get(((self.v_i) + (4.0)));
            self.v_pct = ((1.0) - (((v_l2034_u) - (v_l2034_v)) / ((v_l2034_u) - (v_l2034_l))));
            let _ = ({
                let buf = v_l2034_rgbArray.clone();
                let key = 0.0;
                let val = pb::mix(
                    (v_l2034_pal.clone()).get(((self.v_i) + (1.0))),
                    (v_l2034_pal.clone()).get(((self.v_i) + (5.0))),
                    self.v_pct,
                );
                buf.set(key, val)
            });
            let _ = ({
                let buf = v_l2034_rgbArray.clone();
                let key = 1.0;
                let val = pb::mix(
                    (v_l2034_pal.clone()).get(((self.v_i) + (2.0))),
                    (v_l2034_pal.clone()).get(((self.v_i) + (6.0))),
                    self.v_pct,
                );
                buf.set(key, val)
            });
            let _ = ({
                let buf = v_l2034_rgbArray.clone();
                let key = 2.0;
                let val = pb::mix(
                    (v_l2034_pal.clone()).get(((self.v_i) + (3.0))),
                    (v_l2034_pal.clone()).get(((self.v_i) + (7.0))),
                    self.v_pct,
                );
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_paletteMix(
        &mut self,
        mut v_l2870_pal1: Buffer,
        mut v_l2870_pal2: Buffer,
        mut v_l2870_colorPct: f64,
        mut v_l2870_palettePct: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2870_colorPct;
            let arg_1: Buffer = self.v_pixel1.clone();
            let arg_2: Buffer = v_l2870_pal1.clone();
            self.f_paint2(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let arg_0: f64 = v_l2870_colorPct;
            let arg_1: Buffer = self.v_pixel2.clone();
            let arg_2: Buffer = v_l2870_pal2.clone();
            self.f_paint2(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                pb::mix(
                    (self.v_pixel1.clone()).get(0.0),
                    (self.v_pixel2.clone()).get(0.0),
                    v_l2870_palettePct,
                ),
                pb::mix(
                    (self.v_pixel1.clone()).get(1.0),
                    (self.v_pixel2.clone()).get(1.0),
                    v_l2870_palettePct,
                ),
                pb::mix(
                    (self.v_pixel1.clone()).get(2.0),
                    (self.v_pixel2.clone()).get(2.0),
                    v_l2870_palettePct,
                ),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l5005_index: f64) -> f64 {
        self.v_pct = pb::frac(((wave(self.pb.time(0.1))) + ((v_l5005_index) / (132.0))));
        let _ = ({
            let (__arg0,) = (self.v_pct,);
            self.pb.paint(__arg0, 1.0);
            f64::NAN
        });
        f64::NAN
    }
}
