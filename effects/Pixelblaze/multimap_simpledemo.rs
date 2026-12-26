// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/8SBk2ydut9EBoKHi7
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 7557cc0baf61fdcebf1a66f6b04d666d85be6d4b21c238d0211ac26923bc2e69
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
    id: "pixelblaze:7557cc0baf61fdcebf1a66f6b04d666d85be6d4b21c238d0211ac26923bc2e69",
    name: "multimap simpledemo",
    source: "Pixelblaze",
    sha256: Some("7557cc0baf61fdcebf1a66f6b04d666d85be6d4b21c238d0211ac26923bc2e69"),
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
    v_NewIndex: f64,
    v_NewPixelCount: f64,
    v_NewX: f64,
    v_NewY: f64,
    v_centerx: f64,
    v_centery: f64,
    v_isInMap: f64,
    v_mapCount: f64,
    v_maps: Buffer,
    v_matched: f64,
    v_patterns: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_NewIndex = f64::NAN;
        self.v_NewPixelCount = f64::NAN;
        self.v_NewX = f64::NAN;
        self.v_NewY = f64::NAN;
        self.v_centerx = f64::NAN;
        self.v_centery = f64::NAN;
        self.v_isInMap = f64::NAN;
        self.v_mapCount = f64::NAN;
        self.v_matched = f64::NAN;
        self.v_NewIndex = 0.0;
        self.v_NewPixelCount = 0.0;
        self.v_mapCount = 2.0;
        self.v_maps = Buffer::zeros(self.v_mapCount);
        let _ = (self.v_maps.clone()).set(0.0, 0.0);
        let _ = (self.v_maps.clone()).set(1.0, 1.0);
        self.v_patterns = Buffer::zeros(self.v_mapCount);
        let _ = (self.v_patterns.clone()).set(0.0, 0.0);
        let _ = (self.v_patterns.clone()).set(1.0, 1.0);
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_inmap0(&mut self, mut v_l1371_index: f64, mut v_l1371_x: f64, mut v_l1371_y: f64) -> f64 {
        self.v_centerx = ((v_l1371_x) - (0.5));
        self.v_centery = ((v_l1371_y) - (0.5));
        if pb::truth(
            (if (((self.v_centerx) * (self.v_centerx)) + ((self.v_centery) * (self.v_centery)))
                < (0.04)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_isInMap = 1.0;
            self.v_NewX = self.v_centerx;
            self.v_NewY = self.v_centery;
        }
        f64::NAN
    }
    fn f_inmap1(&mut self, mut v_l1599_index: f64, mut v_l1599_x: f64, mut v_l1599_y: f64) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if (v_l1599_x) < (0.5) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (v_l1599_y) < (0.5) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_isInMap = 1.0;
        }
        f64::NAN
    }
    fn f_pulseBlue(
        &mut self,
        mut v_l2035_index: f64,
        mut v_l2035_x: f64,
        mut v_l2035_y: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.6, 1.0, wave(self.pb.time(0.02)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_pulseGreen(
        &mut self,
        mut v_l2099_index: f64,
        mut v_l2099_x: f64,
        mut v_l2099_y: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                0.3,
                1.0,
                wave(self.pb.time((((v_l2099_x) * (v_l2099_y)) + (0.03)))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2643_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2643_index;
            let arg_1: f64 = ((v_l2643_index) / (132.0));
            self.f_render2D(arg_0, arg_1, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2169_index: f64,
        mut v_l2169_x: f64,
        mut v_l2169_y: f64,
    ) -> f64 {
        let mut v_l2169_p: f64 = f64::NAN;
        self.v_matched = 0.0;
        self.v_NewPixelCount = 132.0;
        self.v_NewIndex = v_l2169_index;
        self.v_NewX = v_l2169_x;
        self.v_NewY = v_l2169_y;
        v_l2169_p = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2169_p;
                        v_l2169_p += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2169_p) < (self.v_mapCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_isInMap = 0.0;
                let _ = (match ((self.v_maps.clone()).get(v_l2169_p)) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = v_l2169_index;
                            let arg_1: f64 = v_l2169_x;
                            let arg_2: f64 = v_l2169_y;
                            self.f_inmap0(arg_0, arg_1, arg_2)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = v_l2169_index;
                            let arg_1: f64 = v_l2169_x;
                            let arg_2: f64 = v_l2169_y;
                            self.f_inmap1(arg_0, arg_1, arg_2)
                        })
                    }
                    _ => f64::NAN,
                });
                if pb::truth(self.v_isInMap) {
                    let _ = (match ((self.v_patterns.clone()).get(v_l2169_p)) as usize {
                        0 => {
                            ({
                                let arg_0: f64 = self.v_NewIndex;
                                let arg_1: f64 = self.v_NewX;
                                let arg_2: f64 = self.v_NewY;
                                self.f_pulseBlue(arg_0, arg_1, arg_2)
                            })
                        }
                        1 => {
                            ({
                                let arg_0: f64 = self.v_NewIndex;
                                let arg_1: f64 = self.v_NewX;
                                let arg_2: f64 = self.v_NewY;
                                self.f_pulseGreen(arg_0, arg_1, arg_2)
                            })
                        }
                        _ => f64::NAN,
                    });
                    self.v_matched = 1.0;
                    v_l2169_p = self.v_mapCount;
                }
            }
        }
        if pb::truth((if (self.v_matched) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
        }
        f64::NAN
    }
}
