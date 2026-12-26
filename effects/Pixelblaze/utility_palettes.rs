// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/X7BZzv8EbcxHHKZ3m
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 64642dfcf84f6b4cba85260c9aa296536f052f960cafa7775455848969faf94a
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
    id: "pixelblaze:64642dfcf84f6b4cba85260c9aa296536f052f960cafa7775455848969faf94a",
    name: "Utility: Palettes",
    source: "Pixelblaze",
    sha256: Some("64642dfcf84f6b4cba85260c9aa296536f052f960cafa7775455848969faf94a"),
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
    v__h: f64,
    v_dY: f64,
    v_distance: f64,
    v_firstPosition: f64,
    v_firstY: f64,
    v_h: f64,
    v_h0: Buffer,
    v_h12: Buffer,
    v_h2: Buffer,
    v_h3: Buffer,
    v_h8: Buffer,
    v_h9: Buffer,
    v_hsv_palette10: Grid,
    v_hsv_palette11: Grid,
    v_hsv_palette13: Grid,
    v_hsv_palette14: Grid,
    v_hsv_palette3: Grid,
    v_hsv_palette8: Grid,
    v_i: f64,
    v_inputPosition: f64,
    v_l4668_arr: Grid,
    v_l4769_arr: Buffer,
    v_lastPosition: f64,
    v_lastY: f64,
    v_mode: f64,
    v_modes: Buffer,
    v_nextPosition: f64,
    v_numModes: f64,
    v_p5: Buffer,
    v_p7: Buffer,
    v_paletteSize: f64,
    v_pct: f64,
    v_s: f64,
    v_s12: Buffer,
    v_s3: Buffer,
    v_s7: Buffer,
    v_s8: Buffer,
    v_s9: Buffer,
    v_sectionPct: f64,
    v_sectionPositionDistance: f64,
    v_t1: f64,
    v_thisPosition: f64,
    v_thisY: f64,
    v_v: f64,
    v_v12: Buffer,
    v_v3: Buffer,
    v_v5: Buffer,
    v_v6: Buffer,
    v_v7: Buffer,
    v_v8: Buffer,
    v_w1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v__h = f64::NAN;
        self.v_dY = f64::NAN;
        self.v_distance = f64::NAN;
        self.v_firstPosition = f64::NAN;
        self.v_firstY = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_inputPosition = f64::NAN;
        self.v_lastPosition = f64::NAN;
        self.v_lastY = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_nextPosition = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_paletteSize = f64::NAN;
        self.v_pct = f64::NAN;
        self.v_s = f64::NAN;
        self.v_sectionPct = f64::NAN;
        self.v_sectionPositionDistance = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_thisPosition = f64::NAN;
        self.v_thisY = f64::NAN;
        self.v_v = f64::NAN;
        self.v_w1 = f64::NAN;
        self.v_numModes = 15.0;
        self.v_modes = Buffer::zeros(self.v_numModes);
        self.v_paletteSize = 8.0;
        self.v_h0 = self.f_set8(0.0, 1.001, 50.05, 444.444, 555.555, 600.6, 900.9, 999.999);
        let _ = (self.v_modes.clone()).set(0.0, 0.0);
        let _ = (self.v_modes.clone()).set(1.0, 1.0);
        self.v_h2 = self.f_set8(0.0, 111.015, 222.08, 333.3, 444.44, 555.65, 666.7, 888.985);
        let _ = (self.v_modes.clone()).set(2.0, 2.0);
        self.v_h3 = self.f_set8(0.66, 167.95, 333.85, 500.61, 725.61, 750.5, 800.5, 825.61);
        self.v_s3 = self.f_set8(
            0.999, 167.999, 333.8, 500.999, 725.999, 750.999, 800.999, 825.999,
        );
        self.v_v3 = self.f_set8(0.2, 167.299, 333.299, 500.1, 725.1, 750.3, 800.3, 825.1);
        let _ = (self.v_modes.clone()).set(3.0, 3.0);
        self.v_hsv_palette3 = ({
            let arg_0: Buffer = self.v_h3.clone();
            let arg_1: Buffer = self.v_s3.clone();
            let arg_2: Buffer = self.v_v3.clone();
            self.f_set3(arg_0, arg_1, arg_2)
        });
        let _ = (self.v_modes.clone()).set(4.0, 4.0);
        self.v_p5 = self.f_set8(0.0, 0.0, 0.0, 500.1, 555.0, 600.1, 666.0, 999.05);
        self.v_v5 = self.f_set8(0.9, 100.9, 200.9, 300.1, 400.1, 500.01, 700.006, 999.0);
        let _ = (self.v_modes.clone()).set(5.0, 5.0);
        self.v_v6 = self.f_set8(0.0, 150.999, 151.0, 200.0, 201.999, 350.0, 900.999, 951.0);
        let _ = (self.v_modes.clone()).set(6.0, 6.0);
        self.v_p7 = self.f_set8(0.0, 0.0, 0.0, 0.0, 0.0, 250.5, 500.75, 750.25);
        self.v_s7 = self.f_set8(
            0.999, 0.999, 200.999, 250.0, 300.999, 700.999, 750.0, 800.999,
        );
        self.v_v7 = self.f_set8(0.0, 0.0, 0.0, 50.999, 450.999, 500.0, 550.999, 950.999);
        let _ = (self.v_modes.clone()).set(7.0, 7.0);
        self.v_h8 = self.f_set8(0.0, 0.0, 0.0, 0.0, 400.04, 600.0, 800.07, 999.0);
        self.v_s8 = self.f_set8(0.0, 0.0, 0.0, 0.9999, 300.98, 500.9999, 800.94, 999.999);
        self.v_v8 = self.f_set8(0.0, 0.0, 0.0, 200.05, 400.0, 800.015, 900.05, 999.0);
        self.v_hsv_palette8 = ({
            let arg_0: Buffer = self.v_h8.clone();
            let arg_1: Buffer = self.v_s8.clone();
            let arg_2: Buffer = self.v_v8.clone();
            self.f_set3(arg_0, arg_1, arg_2)
        });
        let _ = (self.v_modes.clone()).set(8.0, 8.0);
        self.v_h9 = self.f_set8(0.0, 0.0, 0.0, 0.94, 250.0133, 500.01, 750.0133, 999.94);
        self.v_s9 = self.f_set8(0.0, 0.0, 0.0, 0.9, 250.95, 500.9999, 750.95, 999.9);
        let _ = (self.v_modes.clone()).set(9.0, 9.0);
        self.v_hsv_palette10 = ({
            let arg_0: Buffer =
                self.f_set8(0.77, 143.83, 286.89, 429.95, 571.0, 714.02, 857.05, 999.06);
            let arg_1: Buffer = self.f_set8(
                0.999, 143.999, 286.999, 429.999, 571.97, 714.999, 857.98, 999.97,
            );
            let arg_2: Buffer =
                self.f_set8(0.0, 143.005, 286.01, 429.01, 571.1, 714.5, 857.5, 999.95);
            self.f_set3(arg_0, arg_1, arg_2)
        });
        let _ = (self.v_modes.clone()).set(10.0, 10.0);
        self.v_hsv_palette11 = ({
            let arg_0: Buffer = self.f_set8(0.0, 0.0, 0.0, 0.0, 0.0, 0.99, 500.94, 999.78);
            let arg_1: Buffer = self.f_set8(0.0, 0.0, 0.0, 0.0, 0.999, 300.9, 500.999, 999.97);
            let arg_2: Buffer = self.f_set8(0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 500.005, 999.1);
            self.f_set3(arg_0, arg_1, arg_2)
        });
        let _ = (self.v_modes.clone()).set(11.0, 11.0);
        self.v_h12 = self.f_set8(0.39, 250.33, 251.45, 500.3, 501.33, 725.25, 726.3, 999.45);
        self.v_s12 = self.f_set8(0.5, 250.9, 251.999, 500.9, 501.9, 725.98, 726.95, 999.98);
        self.v_v12 = self.f_set8(0.003, 250.2, 251.5, 500.0, 501.04, 725.2, 726.005, 999.03);
        let _ = (self.v_modes.clone()).set(12.0, 12.0);
        self.v_hsv_palette13 = ({
            let arg_0: Buffer =
                self.f_set8(0.4, 125.3, 350.4, 351.95, 500.88, 625.99, 750.85, 990.94);
            let arg_1: Buffer = self.f_set8(62.6, 187.0, 312.9, 437.8, 562.9, 677.9, 812.7, 937.9);
            let arg_2: Buffer =
                self.f_set8(62.1, 187.45, 312.2, 350.1, 562.9, 677.25, 912.7, 995.05);
            self.f_set3(arg_0, arg_1, arg_2)
        });
        let _ = (self.v_modes.clone()).set(13.0, 13.0);
        self.v_hsv_palette14 = ({
            let arg_0: Buffer =
                self.f_set8(0.0, 35.03, 400.04, 410.55, 900.67, 999.67, 999.67, 999.67);
            let arg_1: Buffer = self.f_set8(0.8, 50.9, 400.3, 410.8, 500.8, 501.7, 725.7, 999.999);
            let arg_2: Buffer = self.f_set8(0.0, 35.3, 50.99, 500.5, 600.2, 999.0, 999.0, 999.0);
            self.f_set3(arg_0, arg_1, arg_2)
        });
        let _ = (self.v_modes.clone()).set(14.0, 14.0);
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
    fn f_beforeRender(&mut self, mut v_l9539_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(((10.0) / (65.535)));
        self.v_mode = f64::floor(
            ((self.v_numModes)
                * ({
                    let (__arg0,) = (((self.v_numModes) / (65.535)),);
                    self.pb.time(__arg0)
                })),
        );
        f64::NAN
    }
    fn f_callback_10019(&mut self, mut v_l9497_h: f64, mut v_l9497_pct: f64) -> f64 {
        ({
            let arg_0: f64 = v_l9497_h;
            let arg_1: Grid = self.v_hsv_palette14.clone();
            self.f_grade(arg_0, arg_1)
        })
    }
    fn f_callback_5542(&mut self, mut v_l5320_h: f64, mut v_l5320_pct: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l5320_h;
                    let arg_1: Buffer = self.v_h0.clone();
                    self.f_posterize(arg_0, arg_1)
                }),
                1.0,
                1.0,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_5611(&mut self, mut v_l5371_h: f64, mut v_l5371_pct: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l5371_h;
                    let arg_1: Buffer = self.v_h0.clone();
                    self.f_hFn(arg_0, arg_1)
                }),
                1.0,
                1.0,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_5812(&mut self, mut v_l5554_h: f64, mut v_l5554_pct: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l5554_h;
                    let arg_1: Buffer = self.v_h2.clone();
                    self.f_hFn(arg_0, arg_1)
                }),
                1.0,
                1.0,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_6111(&mut self, mut v_l5835_h: f64, mut v_l5835_pct: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l5835_h;
                    let arg_1: Buffer = self.v_h3.clone();
                    self.f_posterize(arg_0, arg_1)
                }),
                ({
                    let arg_0: f64 = v_l5835_h;
                    let arg_1: Buffer = self.v_s3.clone();
                    self.f_posterize(arg_0, arg_1)
                }),
                ({
                    let arg_0: f64 = v_l5835_h;
                    let arg_1: Buffer = self.v_v3.clone();
                    self.f_posterize(arg_0, arg_1)
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_6254(&mut self, mut v_l5948_h: f64, mut v_l5948_pct: f64) -> f64 {
        ({
            let arg_0: f64 = v_l5948_h;
            let arg_1: Grid = self.v_hsv_palette3.clone();
            self.f_grade(arg_0, arg_1)
        })
    }
    fn f_callback_6516(&mut self, mut v_l6192_h: f64, mut v_l6192_pct: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l6192_h;
                    let arg_1: Buffer = self.v_p5.clone();
                    self.f_hFn(arg_0, arg_1)
                }),
                1.0,
                ({
                    let arg_0: f64 = v_l6192_pct;
                    let arg_1: Buffer = self.v_v5.clone();
                    self.f_unitFn(arg_0, arg_1)
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_6861(&mut self, mut v_l6513_h: f64, mut v_l6513_pct: f64) -> f64 {
        self.v_v = ({
            let arg_0: f64 = v_l6513_h;
            let arg_1: Buffer = self.v_v6.clone();
            self.f_unitFn(arg_0, arg_1)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.05, 0.5, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_7361(&mut self, mut v_l6995_h: f64, mut v_l6995_pct: f64) -> f64 {
        self.v__h = ({
            let arg_0: f64 = v_l6995_h;
            let arg_1: Buffer = self.v_p7.clone();
            self.f_posterize(arg_0, arg_1)
        });
        self.v_s = ({
            let arg_0: f64 = v_l6995_h;
            let arg_1: Buffer = self.v_s7.clone();
            self.f_unitFn(arg_0, arg_1)
        });
        self.v_v = ({
            let arg_0: f64 = v_l6995_h;
            let arg_1: Buffer = self.v_v7.clone();
            self.f_unitFn(arg_0, arg_1)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v__h,
                ((self.v_s) * (self.v_s)),
                ((self.v_v) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_8000(&mut self, mut v_l7604_h: f64, mut v_l7604_pct: f64) -> f64 {
        ({
            let arg_0: f64 = v_l7604_h;
            let arg_1: Grid = self.v_hsv_palette8.clone();
            self.f_grade(arg_0, arg_1)
        })
    }
    fn f_callback_8273(&mut self, mut v_l7859_h: f64, mut v_l7859_pct: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l7859_h;
                    let arg_1: Buffer = self.v_h9.clone();
                    self.f_hFn(arg_0, arg_1)
                }),
                ({
                    let arg_0: f64 = v_l7859_h;
                    let arg_1: Buffer = self.v_s9.clone();
                    self.f_unitFn(arg_0, arg_1)
                }),
                1.0,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_8657(&mut self, mut v_l8219_h: f64, mut v_l8219_pct: f64) -> f64 {
        ({
            let arg_0: f64 = v_l8219_h;
            let arg_1: Grid = self.v_hsv_palette10.clone();
            self.f_grade(arg_0, arg_1)
        })
    }
    fn f_callback_8950(&mut self, mut v_l8494_h: f64, mut v_l8494_pct: f64) -> f64 {
        ({
            let arg_0: f64 = v_l8494_h;
            let arg_1: Grid = self.v_hsv_palette11.clone();
            self.f_grade(arg_0, arg_1)
        })
    }
    fn f_callback_9295(&mut self, mut v_l8821_h: f64, mut v_l8821_pct: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l8821_h;
                    let arg_1: Buffer = self.v_h12.clone();
                    self.f_hFn(arg_0, arg_1)
                }),
                ({
                    let arg_0: f64 = (((v_l8821_h) * (2.0)) % (1.0));
                    let arg_1: Buffer = self.v_s12.clone();
                    self.f_unitFn(arg_0, arg_1)
                }),
                ({
                    let arg_0: f64 = ((1.0) - (v_l8821_h));
                    let arg_1: Buffer = self.v_v12.clone();
                    self.f_unitFn(arg_0, arg_1)
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_9699(&mut self, mut v_l9195_h: f64, mut v_l9195_pct: f64) -> f64 {
        ({
            let arg_0: f64 = v_l9195_h;
            let arg_1: Grid = self.v_hsv_palette13.clone();
            self.f_grade(arg_0, arg_1)
        })
    }
    fn f_grade(&mut self, mut v_l10514_input: f64, mut v_l10514_hsv_palette: Grid) -> f64 {
        self.v_h = ({
            let arg_0: f64 = v_l10514_input;
            let arg_1: Buffer = (v_l10514_hsv_palette.clone()).row(0.0);
            self.f_hFn(arg_0, arg_1)
        });
        self.v_s = ({
            let arg_0: f64 = v_l10514_input;
            let arg_1: Buffer = (v_l10514_hsv_palette.clone()).row(1.0);
            self.f_unitFn(arg_0, arg_1)
        });
        self.v_v = ({
            let arg_0: f64 = v_l10514_input;
            let arg_1: Buffer = (v_l10514_hsv_palette.clone()).row(2.0);
            self.f_unitFn(arg_0, arg_1)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_hFn(&mut self, mut v_l10239_h: f64, mut v_l10239_palette: Buffer) -> f64 {
        return ({
            let arg_0: f64 = v_l10239_h;
            let arg_1: Buffer = v_l10239_palette.clone();
            self.f_remap(arg_0, arg_1, 1.0)
        });
        f64::NAN
    }
    fn f_posterize(&mut self, mut v_l9971_h: f64, mut v_l9971_palette: Buffer) -> f64 {
        return ({
            let arg_0: f64 = v_l9971_h;
            let arg_1: Buffer = v_l9971_palette.clone();
            self.f_remap(arg_0, arg_1, 0.0)
        });
        f64::NAN
    }
    fn f_remap(
        &mut self,
        mut v_l11235_x: f64,
        mut v_l11235_palette: Buffer,
        mut v_l11235_mode: f64,
    ) -> f64 {
        v_l11235_x = (((v_l11235_x) + (255.0)) % (1.0));
        self.v_w1 = (v_l11235_palette.clone()).get(0.0);
        self.v_firstPosition = f64::floor((v_l11235_palette.clone()).get(0.0));
        self.v_firstY = (((v_l11235_palette.clone()).get(0.0)) % (1.0));
        self.v_lastPosition =
            f64::floor((v_l11235_palette.clone()).get(((self.v_paletteSize) - (1.0))));
        self.v_lastY = (((v_l11235_palette.clone()).get(((self.v_paletteSize) - (1.0)))) % (1.0));
        self.v_inputPosition = ((v_l11235_x) * (999.0));
        if pb::truth(
            ({
                let __lhs = (if (self.v_inputPosition) < (self.v_firstPosition) {
                    1.0
                } else {
                    0.0
                });
                if !pb::truth(__lhs) {
                    (if (self.v_inputPosition) > (self.v_lastPosition) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            if pb::truth((if (v_l11235_mode) == (0.0) { 1.0 } else { 0.0 })) {
                return self.v_lastY;
            }
            self.v_sectionPositionDistance =
                ((999.0) - ((self.v_lastPosition) - (self.v_firstPosition)));
            self.v_dY = ({
                let arg_0: f64 = self.v_lastY;
                let arg_1: f64 = self.v_firstY;
                let arg_2: f64 = v_l11235_mode;
                self.f_yDistance(arg_0, arg_1, arg_2)
            });
            self.v_sectionPct = ((((((1000.0) + (self.v_inputPosition)) - (self.v_lastPosition))
                % (1000.0))
                / (self.v_sectionPositionDistance))
                % (1.0));
            return (((self.v_lastY) + ((self.v_sectionPct) * (self.v_dY))) % (1.0));
        }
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
                    (if (self.v_i) < ((self.v_paletteSize) - (1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_thisPosition = f64::floor((v_l11235_palette.clone()).get(self.v_i));
                self.v_nextPosition =
                    f64::floor((v_l11235_palette.clone()).get(((self.v_i) + (1.0))));
                if pb::truth(
                    ({
                        let __lhs = (if (self.v_thisPosition) <= (self.v_inputPosition) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (self.v_inputPosition) <= (self.v_nextPosition) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    self.v_thisY = (((v_l11235_palette.clone()).get(self.v_i)) % (1.0));
                    if pb::truth((if (v_l11235_mode) == (0.0) { 1.0 } else { 0.0 })) {
                        return self.v_thisY;
                    }
                    self.v_sectionPositionDistance =
                        ((self.v_nextPosition) - (self.v_thisPosition));
                    self.v_dY = ({
                        let arg_0: f64 = self.v_thisY;
                        let arg_1: f64 =
                            (((v_l11235_palette.clone()).get(((self.v_i) + (1.0)))) % (1.0));
                        let arg_2: f64 = v_l11235_mode;
                        self.f_yDistance(arg_0, arg_1, arg_2)
                    });
                    self.v_sectionPct = (((self.v_inputPosition) - (self.v_thisPosition))
                        / (self.v_sectionPositionDistance));
                    return (((self.v_thisY) + ((self.v_sectionPct) * (self.v_dY))) % (1.0));
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l9746_index: f64) -> f64 {
        self.v_pct = ((v_l9746_index) / (132.0));
        self.v_h = ((((1.0) + (self.v_pct)) - (self.v_t1)) % (1.0));
        let _ = (match ((self.v_modes.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_5542(arg_0, arg_1)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_5611(arg_0, arg_1)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_5812(arg_0, arg_1)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_6111(arg_0, arg_1)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_6254(arg_0, arg_1)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_6516(arg_0, arg_1)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_6861(arg_0, arg_1)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_7361(arg_0, arg_1)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_8000(arg_0, arg_1)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_8273(arg_0, arg_1)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_8657(arg_0, arg_1)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_8950(arg_0, arg_1)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_9295(arg_0, arg_1)
                })
            }
            13 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_9699(arg_0, arg_1)
                })
            }
            14 => {
                ({
                    let arg_0: f64 = self.v_h;
                    let arg_1: f64 = self.v_pct;
                    self.f_callback_10019(arg_0, arg_1)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_set3(
        &mut self,
        mut v_l4668_x0: Buffer,
        mut v_l4668_x1: Buffer,
        mut v_l4668_x2: Buffer,
    ) -> Grid {
        self.v_l4668_arr = Grid::zeros(3.0);
        let _ = ({
            let buf = self.v_l4668_arr.clone();
            let key = 0.0;
            let val = v_l4668_x0.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4668_arr.clone();
            let key = 1.0;
            let val = v_l4668_x1.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4668_arr.clone();
            let key = 2.0;
            let val = v_l4668_x2.clone();
            buf.set(key, val)
        });
        return self.v_l4668_arr.clone();
        Default::default()
    }
    fn f_set8(
        &mut self,
        mut v_l4769_x0: f64,
        mut v_l4769_x1: f64,
        mut v_l4769_x2: f64,
        mut v_l4769_x3: f64,
        mut v_l4769_x4: f64,
        mut v_l4769_x5: f64,
        mut v_l4769_x6: f64,
        mut v_l4769_x7: f64,
    ) -> Buffer {
        self.v_l4769_arr = Buffer::zeros(8.0);
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 0.0;
            let val = v_l4769_x0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 1.0;
            let val = v_l4769_x1;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 2.0;
            let val = v_l4769_x2;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 3.0;
            let val = v_l4769_x3;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 4.0;
            let val = v_l4769_x4;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 5.0;
            let val = v_l4769_x5;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 6.0;
            let val = v_l4769_x6;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_l4769_arr.clone();
            let key = 7.0;
            let val = v_l4769_x7;
            buf.set(key, val)
        });
        return self.v_l4769_arr.clone();
        Default::default()
    }
    fn f_unitFn(&mut self, mut v_l10374_x: f64, mut v_l10374_palette: Buffer) -> f64 {
        return ({
            let arg_0: f64 = v_l10374_x;
            let arg_1: Buffer = v_l10374_palette.clone();
            self.f_remap(arg_0, arg_1, 2.0)
        });
        f64::NAN
    }
    fn f_yDistance(
        &mut self,
        mut v_l12922_y1: f64,
        mut v_l12922_y2: f64,
        mut v_l12922_mode: f64,
    ) -> f64 {
        self.v_distance = ((v_l12922_y2) - (v_l12922_y1));
        if pb::truth(
            ({
                let __lhs = (if (v_l12922_mode) == (2.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (f64::abs(self.v_distance)) < (0.5) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            return self.v_distance;
        }
        if pb::truth(
            (if (v_l12922_y2) > (v_l12922_y1) {
                1.0
            } else {
                0.0
            }),
        ) {
            return ((self.v_distance) - (1.0));
        }
        return ((self.v_distance) + (1.0));
        f64::NAN
    }
}
