// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/gyf6DBnqCp2v83LDi
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd
// Source: https://github.com/zranger1/PixelblazePatterns/blob/6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd/1D/cellularautomata1D.js
// Source SHA-256: eefa375e30507efc0db3874eb2e05a694e1b8b4864da2079ba49a90eba4e4480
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
    id: "pixelblaze:eefa375e30507efc0db3874eb2e05a694e1b8b4864da2079ba49a90eba4e4480",
    name: "Cellular Automata 1D",
    source: "Pixelblaze",
    sha256: Some("eefa375e30507efc0db3874eb2e05a694e1b8b4864da2079ba49a90eba4e4480"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Starting Cells", "number", 0, 100, 50),
        Parameter::new("pb1", "Rule", "number", 0, 100, 50),
        Parameter::new("pb2", "Lifetime", "number", 0, 100, 50),
        Parameter::new("pb3", "Color Mode", "number", 0, 100, 50),
        Parameter::new("pb4", "Palette Width", "number", 0, 100, 50),
        Parameter::new("pb5", "Palette Offset", "number", 0, 100, 50),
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
    v_colorMode: f64,
    v_currState: Buffer,
    v_elapsedTime: f64,
    v_g0: Buffer,
    v_g1: Buffer,
    v_hues: Buffer,
    v_life: f64,
    v_lifetime: f64,
    v_nGens: f64,
    v_nextState: Buffer,
    v_palOffset: f64,
    v_palWidth: f64,
    v_rule: f64,
    v_speed: f64,
    v_startingCells: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_colorMode = f64::NAN;
        self.v_elapsedTime = f64::NAN;
        self.v_life = f64::NAN;
        self.v_lifetime = f64::NAN;
        self.v_nGens = f64::NAN;
        self.v_palOffset = f64::NAN;
        self.v_palWidth = f64::NAN;
        self.v_rule = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_startingCells = f64::NAN;
        self.v_x = f64::NAN;
        self.v_g0 = Buffer::zeros(132.0);
        self.v_g1 = Buffer::zeros(132.0);
        self.v_hues = Buffer::zeros(132.0);
        self.v_currState = self.v_g0.clone();
        self.v_nextState = self.v_g1.clone();
        self.v_rule = 22.0;
        self.v_palWidth = 1.0;
        self.v_palOffset = 0.0;
        self.v_lifetime = 15000.0;
        self.v_startingCells = 1.0;
        self.v_speed = 100.0;
        self.v_nGens = 0.0;
        self.v_life = 0.0;
        self.v_elapsedTime = 1.0;
        self.v_colorMode = 0.0;
        let _ = ({
            let arg_0: f64 = self.v_startingCells;
            self.f_initialize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderStartingCells(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRule(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderLifetime(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderColorMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderPaletteWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderPaletteOffset(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3914_delta: f64) -> f64 {
        self.v_elapsedTime = ((self.v_elapsedTime) + (v_l3914_delta));
        if pb::truth(
            (if (self.v_elapsedTime) >= (self.v_speed) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_life = ((self.v_life) + (self.v_elapsedTime));
            self.v_elapsedTime = 0.0;
            let _ = self.f_calcNextGen();
            if pb::truth(
                ({
                    let __lhs = self.v_lifetime;
                    if pb::truth(__lhs) {
                        (if (self.v_life) > (self.v_lifetime) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_life = 0.0;
                let _ = ({
                    let arg_0: f64 = self.v_startingCells;
                    self.f_initialize(arg_0)
                });
            }
        }
        f64::NAN
    }
    fn f_calcNextGen(&mut self) -> f64 {
        let mut v_l3003_a: Buffer = Default::default();
        let mut v_l3003_curr: f64 = f64::NAN;
        let mut v_l3003_i: f64 = f64::NAN;
        let mut v_l3003_left: f64 = f64::NAN;
        let mut v_l3003_right: f64 = f64::NAN;
        let mut v_l3003_state: f64 = f64::NAN;
        self.v_nGens = 0.0;
        v_l3003_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3003_i;
                        v_l3003_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l3003_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l3003_left = f64::from(
                    pb::int((self.v_currState.clone()).get(
                        (if pb::truth((if (v_l3003_i) > (0.0) { 1.0 } else { 0.0 })) {
                            ((v_l3003_i) - (1.0))
                        } else {
                            ((132.0) - (1.0))
                        }),
                    ))
                    .wrapping_shl(pb::int(2.0) as u32),
                );
                v_l3003_curr = f64::from(
                    pb::int((self.v_currState.clone()).get(v_l3003_i))
                        .wrapping_shl(pb::int(1.0) as u32),
                );
                v_l3003_right = (self.v_currState.clone()).get((((v_l3003_i) + (1.0)) % (132.0)));
                let _ = ({
                    let buf = self.v_nextState.clone();
                    let key = v_l3003_i;
                    let val = (if (f64::from(
                        pb::int(self.v_rule)
                            & pb::int(f64::from(pb::int(1.0).wrapping_shl(pb::int(f64::from(
                                pb::int(f64::from(pb::int(v_l3003_left) | pb::int(v_l3003_curr)))
                                    | pb::int(v_l3003_right),
                            ))
                                as u32))),
                    )) != (0.0)
                    {
                        1.0
                    } else {
                        0.0
                    });
                    buf.set(key, val)
                });
                if pb::truth(self.v_colorMode) {
                    let _ = ({
                        let buf = self.v_hues.clone();
                        let key = v_l3003_i;
                        let val = ((f64::from(
                            pb::int(f64::from(pb::int(v_l3003_left) | pb::int(v_l3003_curr)))
                                | pb::int(v_l3003_right),
                        )) / (7.0));
                        buf.set(key, val)
                    });
                    self.v_nGens = 1.0;
                } else {
                    let _ = ({
                        let buf = self.v_hues.clone();
                        let key = v_l3003_i;
                        let val = (((self.v_nextState.clone()).get(v_l3003_i))
                            * (((self.v_hues.clone()).get(v_l3003_i)) + (1.0)));
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if ((self.v_hues.clone()).get(v_l3003_i)) > (self.v_nGens) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_nGens = (self.v_hues.clone()).get(v_l3003_i);
                    }
                }
            }
        }
        v_l3003_a = self.v_currState.clone();
        self.v_currState = self.v_nextState.clone();
        self.v_nextState = v_l3003_a.clone();
        f64::NAN
    }
    fn f_initialize(&mut self, mut v_l2159_n: f64) -> f64 {
        let mut v_l2159_i: f64 = f64::NAN;
        self.v_currState = self.v_g0.clone();
        self.v_nextState = self.v_g1.clone();
        v_l2159_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2159_i;
                        v_l2159_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2159_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_currState.clone();
                    let key = v_l2159_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_hues.clone();
                    let key = v_l2159_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth((if (v_l2159_n) == (1.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_currState.clone();
                let key = ((132.0) / (2.0));
                let val = 1.0;
                buf.set(key, val)
            });
            return f64::NAN;
        }
        let _ = ({
            v_l2159_i = 0.0;
            v_l2159_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2159_i;
                        v_l2159_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2159_i) < (v_l2159_n) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_currState.clone();
                    let key = f64::floor(((132.0) * (self.pb.random(1.0))));
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l4208_index: f64) -> f64 {
        self.v_x = (((self.v_hues.clone()).get(v_l4208_index)) / (self.v_nGens));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_palOffset) + ((self.v_x) * (self.v_palWidth))),
                1.0,
                ((self.v_x) * (self.v_x)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderColorMode(&mut self, mut v_l1924_v: f64) -> f64 {
        self.v_colorMode = f64::ceil(v_l1924_v);
        f64::NAN
    }
    fn f_sliderLifetime(&mut self, mut v_l1844_v: f64) -> f64 {
        self.v_lifetime = f64::floor(((30000.0) * (v_l1844_v)));
        f64::NAN
    }
    fn f_sliderPaletteOffset(&mut self, mut v_l2032_v: f64) -> f64 {
        self.v_palOffset = v_l2032_v;
        f64::NAN
    }
    fn f_sliderPaletteWidth(&mut self, mut v_l1980_v: f64) -> f64 {
        self.v_palWidth = v_l1980_v;
        f64::NAN
    }
    fn f_sliderRule(&mut self, mut v_l1791_v: f64) -> f64 {
        self.v_rule = f64::floor(((v_l1791_v) * (255.0)));
        f64::NAN
    }
    fn f_sliderStartingCells(&mut self, mut v_l1637_v: f64) -> f64 {
        self.v_startingCells = ((1.0) + (f64::floor(((v_l1637_v) * ((132.0) / (2.0))))));
        self.v_life = ((self.v_lifetime) + (1.0));
        f64::NAN
    }
}
