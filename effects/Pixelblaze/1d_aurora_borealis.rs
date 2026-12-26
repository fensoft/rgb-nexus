// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FyTq6qcpz7SbRLjHY
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 2e079794abfae5849e44d90ba9ab46f3dff981456d13fd52735472a493fc31fe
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
    id: "pixelblaze:2e079794abfae5849e44d90ba9ab46f3dff981456d13fd52735472a493fc31fe",
    name: "1D Aurora Borealis",
    source: "Pixelblaze",
    sha256: Some("1d4180fa5611dd7f22ef38c989d2f43e4eafa1db574f41904bacb4ee83185faf"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Width", "number", 0, 100, 50),
        Parameter::new("pb2", "Palette", "number", 0, 100, 50),
        Parameter::new("pb3", "Num Waves", "number", 0, 100, 50),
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
    v_STRUCTURE_SIZE: f64,
    v__age: f64,
    v__basealpha: f64,
    v__basecolor: f64,
    v__center: f64,
    v__direction: f64,
    v__speed: f64,
    v__ttl: f64,
    v__width: f64,
    v_colorPalettes: Grid,
    v_i: f64,
    v_livecount: f64,
    v_maxWaves: f64,
    v_mixedB: f64,
    v_mixedG: f64,
    v_mixedR: f64,
    v_numWaves: f64,
    v_paletteWeights: Grid,
    v_passDelta: f64,
    v_position: f64,
    v_randomWeight: f64,
    v_secondcolor: f64,
    v_speedFactor: f64,
    v_sumOfWeights: f64,
    v_timer: f64,
    v_waves: Grid,
    v_whichPalette: f64,
    v_widthFactor: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_STRUCTURE_SIZE = f64::NAN;
        self.v__age = f64::NAN;
        self.v__basealpha = f64::NAN;
        self.v__basecolor = f64::NAN;
        self.v__center = f64::NAN;
        self.v__direction = f64::NAN;
        self.v__speed = f64::NAN;
        self.v__ttl = f64::NAN;
        self.v__width = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxWaves = f64::NAN;
        self.v_mixedB = f64::NAN;
        self.v_mixedG = f64::NAN;
        self.v_mixedR = f64::NAN;
        self.v_numWaves = f64::NAN;
        self.v_passDelta = f64::NAN;
        self.v_position = f64::NAN;
        self.v_randomWeight = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speedFactor = f64::NAN;
        self.v_sumOfWeights = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_whichPalette = f64::NAN;
        self.v_widthFactor = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_colorPalettes = Grid::from_vec(vec![
            Buffer::from_vec(vec![17.0, 177.0, 13.0]),
            Buffer::from_vec(vec![148.0, 242.0, 5.0]),
            Buffer::from_vec(vec![25.0, 173.0, 121.0]),
            Buffer::from_vec(vec![250.0, 77.0, 127.0]),
            Buffer::from_vec(vec![171.0, 101.0, 221.0]),
        ]);
        self.v_paletteWeights = Grid::from_vec(vec![
            Buffer::from_vec(vec![20.0, 20.0, 20.0, 20.0, 20.0]),
            Buffer::from_vec(vec![11.0, 11.0, 12.0, 33.0, 33.0]),
            Buffer::from_vec(vec![6.0, 6.0, 6.0, 2.0, 1.0]),
        ]);
        self.v_speedFactor = 3.0;
        self.v_widthFactor = 0.3;
        self.v_whichPalette = 2.0;
        self.v_numWaves = min(6.0, self.v_maxWaves);
        self.v__age = 0.0;
        self.v__ttl = 1.0;
        self.v__basecolor = 2.0;
        self.v__basealpha = 3.0;
        self.v__width = 4.0;
        self.v__center = 5.0;
        self.v__direction = 6.0;
        self.v__speed = 7.0;
        self.v_STRUCTURE_SIZE = 8.0;
        self.v_maxWaves = 10.0;
        self.v_waves = Grid::zeros(self.v_maxWaves);
        let _ = ({
            let items = self.v_waves.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l2568_v = items.row(ix as f64);
                let mut v_l2568_i = ix as f64;
                let mut v_l2568_a = items.clone();
                let _ = (|| -> Buffer {
                    let _ = ({
                        let buf = v_l2568_a.clone();
                        let key = v_l2568_i;
                        let val = Buffer::zeros(self.v_STRUCTURE_SIZE);
                        buf.set(key, val)
                    });
                    Default::default()
                })();
            }
            f64::NAN
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderPalette(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderNumWaves(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l2727_delta: f64) -> f64 {
        let mut v_l2918_dead: f64 = f64::NAN;
        self.v_passDelta = v_l2727_delta;
        let _ = ({
            let items = self.v_waves.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l2918_v = items.row(ix as f64);
                let mut v_l2918_i = ix as f64;
                let mut v_l2918_a = items.clone();
                let _ = (|| -> Buffer {
                    if pb::truth(
                        (if (v_l2918_i) > (self.v_numWaves) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        return Default::default();
                    }
                    if pb::truth(
                        (if (self.pb.random(1.0)) < (0.03) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__direction;
                            let val = ((buf.get(key)) * (-(1.0)));
                            buf.set(key, val)
                        });
                    }
                    let _ = ({
                        let buf = v_l2918_v.clone();
                        let key = self.v__center;
                        let val = ((buf.get(key))
                            + (((v_l2918_v.clone()).get(self.v__speed))
                                * ((v_l2918_v.clone()).get(self.v__direction))));
                        buf.set(key, val)
                    });
                    v_l2918_dead = 0.0;
                    let _ = ({
                        let buf = v_l2918_v.clone();
                        let key = self.v__age;
                        let val = ((buf.get(key)) + (self.v_passDelta));
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if ((v_l2918_v.clone()).get(self.v__age))
                            > ((v_l2918_v.clone()).get(self.v__ttl))
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l2918_dead = 1.0;
                    }
                    if pb::truth(
                        (if (((v_l2918_v.clone()).get(self.v__center))
                            + ((v_l2918_v.clone()).get(self.v__width)))
                            < (0.0)
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l2918_dead = 1.0;
                    }
                    if pb::truth(
                        (if (((v_l2918_v.clone()).get(self.v__center))
                            - ((v_l2918_v.clone()).get(self.v__width)))
                            > (1.0)
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l2918_dead = 1.0;
                    }
                    if pb::truth(v_l2918_dead) {
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__age;
                            let val = 0.0;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__ttl;
                            let val = self.f_randomBetween(15000.0, 30000.0);
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__basecolor;
                            let val = ({
                                let arg_0: f64 = self.v_whichPalette;
                                self.f_getRandomColorIndex(arg_0)
                            });
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__basealpha;
                            let val = self.f_randomBetween(0.5, 1.0);
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__width;
                            let val = ({
                                let arg_1: f64 = self.v_widthFactor;
                                self.f_randomBetween(0.1, arg_1)
                            });
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__center;
                            let val = self.pb.random(1.0);
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__direction;
                            let val = (if pb::truth(
                                (if (self.pb.random(1.0)) >= (0.5) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                1.0
                            } else {
                                (-(1.0))
                            });
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = v_l2918_v.clone();
                            let key = self.v__speed;
                            let val = (((self.v_speedFactor) * (self.f_randomBetween(0.1, 0.3)))
                                * (0.001));
                            buf.set(key, val)
                        });
                    }
                    Default::default()
                })();
            }
            f64::NAN
        });
        f64::NAN
    }
    fn f_getRandomColorIndex(&mut self, mut v_l1128_whichPreset: f64) -> f64 {
        self.v_sumOfWeights = ((self.v_paletteWeights.clone()).row(v_l1128_whichPreset)).sum();
        self.v_randomWeight = ({
            let (__arg0,) = (self.v_sumOfWeights,);
            self.pb.random(__arg0)
        });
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
                    (if (self.v_i)
                        < (((self.v_paletteWeights.clone()).row(v_l1128_whichPreset)).length())
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if (self.v_randomWeight)
                        < (((self.v_paletteWeights.clone()).row(v_l1128_whichPreset)).get(self.v_i))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    return self.v_i;
                }
                self.v_randomWeight = ((self.v_randomWeight)
                    - (((self.v_paletteWeights.clone()).row(v_l1128_whichPreset)).get(self.v_i)));
            }
        }
        return 0.0;
        f64::NAN
    }
    fn f_randomBetween(&mut self, mut v_l1631_low: f64, mut v_l1631_high: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l1631_low;
            let arg_1: f64 = v_l1631_high;
            let arg_2: f64 = self.pb.random(1.0);
            self.f_scaleBetween(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l4073_index: f64) -> f64 {
        let mut v_l4294_ageFactor: f64 = f64::NAN;
        let mut v_l4294_offset: f64 = f64::NAN;
        let mut v_l4294_offsetFactor: f64 = f64::NAN;
        let mut v_l4294_thisA: f64 = f64::NAN;
        let mut v_l4294_thisB: f64 = f64::NAN;
        let mut v_l4294_thisG: f64 = f64::NAN;
        let mut v_l4294_thisR: f64 = f64::NAN;
        self.v_position = ((v_l4073_index) / (132.0));
        self.v_mixedR = 0.0;
        self.v_mixedG = 0.0;
        self.v_mixedB = 0.0;
        let _ = ({
            let items = self.v_waves.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l4294_v = items.row(ix as f64);
                let mut v_l4294_i = ix as f64;
                let mut v_l4294_a = items.clone();
                let _ = (|| -> Buffer {
                    if pb::truth(
                        (if (v_l4294_i) > (self.v_numWaves) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        return Default::default();
                    }
                    v_l4294_offset =
                        f64::abs(((self.v_position) - ((v_l4294_v.clone()).get(self.v__center))));
                    if pb::truth(
                        (if (v_l4294_offset) > ((v_l4294_v.clone()).get(self.v__width)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        return Default::default();
                    }
                    v_l4294_ageFactor = pb::triangle(f64::sqrt(
                        (((v_l4294_v.clone()).get(self.v__age))
                            / ((v_l4294_v.clone()).get(self.v__ttl))),
                    ));
                    v_l4294_offsetFactor = ((1.0)
                        - (f64::sqrt(
                            ((v_l4294_offset) / ((v_l4294_v.clone()).get(self.v__width))),
                        )));
                    v_l4294_thisR = ((((self.v_colorPalettes.clone())
                        .row((v_l4294_v.clone()).get(self.v__basecolor)))
                    .get(0.0))
                        / (255.0));
                    v_l4294_thisG = ((((self.v_colorPalettes.clone())
                        .row((v_l4294_v.clone()).get(self.v__basecolor)))
                    .get(1.0))
                        / (255.0));
                    v_l4294_thisB = ((((self.v_colorPalettes.clone())
                        .row((v_l4294_v.clone()).get(self.v__basecolor)))
                    .get(2.0))
                        / (255.0));
                    v_l4294_thisA = (((v_l4294_offsetFactor) * (v_l4294_ageFactor))
                        * ((v_l4294_v.clone()).get(self.v__basealpha)));
                    self.v_mixedR = (((v_l4294_thisR) * (v_l4294_thisA))
                        + ((self.v_mixedR) * ((1.0) - (v_l4294_thisA))));
                    self.v_mixedG = (((v_l4294_thisG) * (v_l4294_thisA))
                        + ((self.v_mixedG) * ((1.0) - (v_l4294_thisA))));
                    self.v_mixedB = (((v_l4294_thisB) * (v_l4294_thisA))
                        + ((self.v_mixedB) * ((1.0) - (v_l4294_thisA))));
                    Default::default()
                })();
            }
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_mixedR, self.v_mixedG, self.v_mixedB);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_scaleBetween(
        &mut self,
        mut v_l1551_low: f64,
        mut v_l1551_high: f64,
        mut v_l1551_value: f64,
    ) -> f64 {
        return ((v_l1551_low) + ((v_l1551_value) * ((v_l1551_high) - (v_l1551_low))));
        f64::NAN
    }
    fn f_sliderNumWaves(&mut self, mut v_l2148_v: f64) -> f64 {
        self.v_numWaves = f64::floor(
            ({
                let arg_1: f64 = self.v_maxWaves;
                let arg_2: f64 = v_l2148_v;
                self.f_scaleBetween(1.0, arg_1, arg_2)
            }),
        );
        f64::NAN
    }
    fn f_sliderPalette(&mut self, mut v_l2011_v: f64) -> f64 {
        self.v_whichPalette = f64::floor(
            ({
                let arg_1: f64 = (((self.v_paletteWeights.clone()).length()) - (0.01));
                let arg_2: f64 = v_l2011_v;
                self.f_scaleBetween(0.0, arg_1, arg_2)
            }),
        );
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1819_v: f64) -> f64 {
        self.v_speedFactor = ({
            let arg_2: f64 = v_l1819_v;
            self.f_scaleBetween(1.0, 5.0, arg_2)
        });
        f64::NAN
    }
    fn f_sliderWidth(&mut self, mut v_l1914_v: f64) -> f64 {
        self.v_widthFactor = ({
            let arg_2: f64 = v_l1914_v;
            self.f_scaleBetween(0.1, 0.5, arg_2)
        });
        f64::NAN
    }
}
