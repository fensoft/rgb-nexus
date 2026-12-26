// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/tDydtqqnzaRZYKjLx
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: ZRanger1
// Source SHA-256: 035373c800f321f70a9fb603a9ca38a77a420d870c823ffd15cb6487d4fd0124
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
    id: "pixelblaze:035373c800f321f70a9fb603a9ca38a77a420d870c823ffd15cb6487d4fd0124",
    name: "Oasis",
    source: "Pixelblaze",
    sha256: Some("c32be2f7d775cadbed3cb6a2fc8bdfe2d3e039db22774637667784d150f0f8a5"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Hue", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Whitecaps", "number", 0, 100, 50),
        Parameter::new("pb3", "Depth", "number", 0, 100, 50),
        Parameter::new("pb4", "Wavelength", "number", 0, 100, 50),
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
    v__cSpeed: f64,
    v__cWlen: f64,
    v__direction: f64,
    v__divisor: f64,
    v__speed: f64,
    v__tSpeed: f64,
    v_aura: f64,
    v_baseHue: f64,
    v_depth: f64,
    v_descriptorSize: f64,
    v_gamma: Buffer,
    v_i: f64,
    v_layer1: Buffer,
    v_layer2: Buffer,
    v_layer3: Buffer,
    v_layer4: Buffer,
    v_livecount: f64,
    v_offs: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_timer: f64,
    v_wavelenScale: f64,
    v_whiteCaps: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v__cSpeed = f64::NAN;
        self.v__cWlen = f64::NAN;
        self.v__direction = f64::NAN;
        self.v__divisor = f64::NAN;
        self.v__speed = f64::NAN;
        self.v__tSpeed = f64::NAN;
        self.v_aura = f64::NAN;
        self.v_baseHue = f64::NAN;
        self.v_depth = f64::NAN;
        self.v_descriptorSize = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_offs = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_wavelenScale = f64::NAN;
        self.v_whiteCaps = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v__speed = 0.0;
        self.v__direction = 1.0;
        self.v__divisor = 2.0;
        self.v__tSpeed = 3.0;
        self.v__cSpeed = 4.0;
        self.v__cWlen = 5.0;
        self.v_descriptorSize = 6.0;
        self.v_layer1 = Buffer::zeros(self.v_descriptorSize);
        self.v_layer2 = Buffer::zeros(self.v_descriptorSize);
        self.v_layer3 = Buffer::zeros(self.v_descriptorSize);
        self.v_layer4 = Buffer::zeros(self.v_descriptorSize);
        self.v_gamma = Buffer::zeros(512.0);
        self.v_speed = 1.0;
        self.v_whiteCaps = 1.46;
        self.v_depth = 0.65;
        self.v_aura = 0.66667;
        self.v_wavelenScale = 1.0;
        self.v_baseHue = 0.0;
        self.v_offs = ((-(PI)) / (2.0));
        self.v_i = 0.0;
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
                if !pb::truth((if (self.v_i) < (512.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_gamma.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ({
                        let (__x, __y): (f64, f64) =
                            (wave(((self.v_offs) + ((self.v_i) / (512.0)))), 4.0);
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    });
                    buf.set(key, val)
                });
            }
        }
        let _ = self.f_setup();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderHue(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderWhitecaps(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderDepth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderWavelength(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3528_delta: f64) -> f64 {
        let mut v_l3528_t: f64 = f64::NAN;
        v_l3528_t = pb::triangle(self.pb.time(0.3));
        let _ = ({
            let buf = self.v_layer1.clone();
            let key = 3.0;
            let val = ((132.0)
                * (if pb::truth((self.v_layer1.clone()).get(1.0)) {
                    ({
                        let arg_0: f64 = (self.v_layer1.clone()).get(4.0);
                        self.f_waveForward(arg_0)
                    })
                } else {
                    ({
                        let arg_0: f64 = (self.v_layer1.clone()).get(4.0);
                        self.f_waveReverse(arg_0)
                    })
                }));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_layer2.clone();
            let key = 3.0;
            let val = ((132.0)
                * (if pb::truth((self.v_layer2.clone()).get(1.0)) {
                    ({
                        let arg_0: f64 = (self.v_layer2.clone()).get(4.0);
                        self.f_waveForward(arg_0)
                    })
                } else {
                    ({
                        let arg_0: f64 = (self.v_layer2.clone()).get(4.0);
                        self.f_waveReverse(arg_0)
                    })
                }));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_layer3.clone();
            let key = 3.0;
            let val = ((132.0)
                * (if pb::truth((self.v_layer3.clone()).get(1.0)) {
                    ({
                        let arg_0: f64 = (self.v_layer3.clone()).get(4.0);
                        self.f_waveForward(arg_0)
                    })
                } else {
                    ({
                        let arg_0: f64 = (self.v_layer3.clone()).get(4.0);
                        self.f_waveReverse(arg_0)
                    })
                }));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_layer4.clone();
            let key = 3.0;
            let val = ((132.0)
                * (if pb::truth((self.v_layer4.clone()).get(1.0)) {
                    ({
                        let arg_0: f64 = (self.v_layer4.clone()).get(4.0);
                        self.f_waveForward(arg_0)
                    })
                } else {
                    ({
                        let arg_0: f64 = (self.v_layer4.clone()).get(4.0);
                        self.f_waveReverse(arg_0)
                    })
                }));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_layer4.clone();
            let key = 5.0;
            let val = (((self.v_layer4.clone()).get(2.0)) * ((0.9) + ((v_l3528_t) * (0.2))));
            buf.set(key, val)
        });
        self.v_baseHue = ((self.v_aura) + ((0.02) * (v_l3528_t)));
        f64::NAN
    }
    fn f_gammatron(&mut self, mut v_l2016_index: f64) -> f64 {
        let mut v_l2016_n: f64 = f64::NAN;
        let mut v_l2016_v: f64 = f64::NAN;
        v_l2016_v = 0.0;
        v_l2016_n = 0.0;
        v_l2016_n = ((((v_l2016_index) + ((self.v_layer1.clone()).get(3.0)))
            * ((self.v_layer1.clone()).get(5.0)))
            / (132.0));
        v_l2016_v = (self.v_gamma.clone()).get(f64::trunc(((511.0) * ((v_l2016_n) % (1.0)))));
        v_l2016_n = ((((v_l2016_index) + ((self.v_layer2.clone()).get(3.0)))
            * ((self.v_layer2.clone()).get(5.0)))
            / (132.0));
        v_l2016_v = ((v_l2016_v)
            + ((self.v_gamma.clone()).get(f64::trunc(((511.0) * ((v_l2016_n) % (1.0)))))));
        v_l2016_n = ((((v_l2016_index) + ((self.v_layer3.clone()).get(3.0)))
            * ((self.v_layer3.clone()).get(5.0)))
            / (132.0));
        v_l2016_v = ((v_l2016_v)
            + ((self.v_gamma.clone()).get(f64::trunc(((511.0) * ((v_l2016_n) % (1.0)))))));
        v_l2016_n = ((((v_l2016_index) + ((self.v_layer4.clone()).get(3.0)))
            * ((self.v_layer4.clone()).get(5.0)))
            / (132.0));
        v_l2016_v = ((v_l2016_v)
            + ((self.v_gamma.clone()).get(f64::trunc(((511.0) * ((v_l2016_n) % (1.0)))))));
        return ((v_l2016_v) / (4.0));
        f64::NAN
    }
    fn f_initWave(
        &mut self,
        mut v_l2885_w: Buffer,
        mut v_l2885_spd: f64,
        mut v_l2885_dir: f64,
        mut v_l2885_divisor: f64,
    ) -> f64 {
        let _ = ({
            let buf = v_l2885_w.clone();
            let key = f64::trunc(self.v__speed);
            let val = ({
                let arg_0: f64 = ((v_l2885_spd) * (self.v_speed));
                self.f_scaleSpeedToStrip(arg_0)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2885_w.clone();
            let key = f64::trunc(self.v__direction);
            let val = v_l2885_dir;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2885_w.clone();
            let key = f64::trunc(self.v__divisor);
            let val = ((v_l2885_divisor) * (self.v_wavelenScale));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2885_w.clone();
            let key = f64::trunc(self.v__cSpeed);
            let val = (v_l2885_w.clone()).get(f64::trunc(self.v__speed));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2885_w.clone();
            let key = f64::trunc(self.v__cWlen);
            let val = (v_l2885_w.clone()).get(f64::trunc(self.v__divisor));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l4034_index: f64) -> f64 {
        let mut v_l4034_h: f64 = f64::NAN;
        let mut v_l4034_s: f64 = f64::NAN;
        let mut v_l4034_v: f64 = f64::NAN;
        v_l4034_h = 0.0;
        v_l4034_s = 0.0;
        v_l4034_v = 0.0;
        v_l4034_v = ({
            let arg_0: f64 = v_l4034_index;
            self.f_gammatron(arg_0)
        });
        v_l4034_h = ((self.v_baseHue) - (((self.v_depth) * (v_l4034_v)) * (0.3)));
        v_l4034_s = ((self.v_whiteCaps) - (v_l4034_v));
        let _ = ({
            self.pb.hsv(v_l4034_h, v_l4034_s, v_l4034_v);
            f64::NAN
        });
        f64::NAN
    }
    fn f_scaleSpeedToStrip(&mut self, mut v_l2794_seconds: f64) -> f64 {
        return (((v_l2794_seconds) / (65.356)) * ((132.0) / (150.0)));
        f64::NAN
    }
    fn f_scaleWaveToStrip(&mut self, mut v_l2559_divisor: f64) -> f64 {
        return ((v_l2559_divisor) * ((132.0) / (150.0)));
        f64::NAN
    }
    fn f_setup(&mut self) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_layer1.clone();
            self.f_initWave(arg_0, 10.0, 1.0, 21.0)
        });
        let _ = ({
            let arg_0: Buffer = self.v_layer2.clone();
            self.f_initWave(arg_0, 6.0, 1.0, 9.0)
        });
        let _ = ({
            let arg_0: Buffer = self.v_layer3.clone();
            self.f_initWave(arg_0, 15.0, 0.0, 11.0)
        });
        let _ = ({
            let arg_0: Buffer = self.v_layer4.clone();
            self.f_initWave(arg_0, 22.0, 0.0, 5.0)
        });
        f64::NAN
    }
    fn f_sliderDepth(&mut self, mut v_l1612_v: f64) -> f64 {
        self.v_depth = ((1.0) - (v_l1612_v));
        f64::NAN
    }
    fn f_sliderHue(&mut self, mut v_l1461_v: f64) -> f64 {
        self.v_aura = v_l1461_v;
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1499_v: f64) -> f64 {
        self.v_speed = ((1.5) + ((4.5) * ((1.0) - (v_l1499_v))));
        f64::NAN
    }
    fn f_sliderWavelength(&mut self, mut v_l1658_v: f64) -> f64 {
        self.v_wavelenScale = ((0.15) + ((2.0) * ((1.0) - (v_l1658_v))));
        let _ = self.f_setup();
        f64::NAN
    }
    fn f_sliderWhitecaps(&mut self, mut v_l1556_v: f64) -> f64 {
        self.v_whiteCaps = ((1.0) + ((1.0) - (v_l1556_v)));
        f64::NAN
    }
    fn f_waveForward(&mut self, mut v_l1878_n: f64) -> f64 {
        return self.pb.time(v_l1878_n);
        f64::NAN
    }
    fn f_waveReverse(&mut self, mut v_l1828_n: f64) -> f64 {
        return ((1.0) - (self.pb.time(v_l1828_n)));
        f64::NAN
    }
}
