// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/RtREWXYigJ2RPQNqw
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 5a8a8b6bacdc6f2d5cdc63fe11559d61b0c72b0ef9eee03336d64c0b95dd5f8a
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
    id: "pixelblaze:5a8a8b6bacdc6f2d5cdc63fe11559d61b0c72b0ef9eee03336d64c0b95dd5f8a",
    name: "Perlin/Simplex Noise 2D",
    source: "Pixelblaze",
    sha256: Some("922274adf92b1af6af6713e41820487d4d7fbb426c4dd2233613fbcfdb20e5d2"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Perlin Or Simplex", "number", 0, 100, 50),
        Parameter::new("pb1", "Scale", "number", 0, 100, 50),
        Parameter::new("pb2", "Motion", "number", 0, 100, 50),
        Parameter::new("pb3", "Auto Color", "number", 0, 100, 50),
        Parameter::new("pb4", "Auto Color Palette", "number", 0, 100, 50),
        Parameter::new("pb5", "Number Of Stripes", "number", 0, 100, 50),
        Parameter::new("pb6", "Stripe Speed", "number", 0, 100, 50),
        Parameter::new("pb7", "Stripe Weight", "number", 0, 100, 50),
        Parameter::new("pb8", "X_ Offset", "number", 0, 100, 50),
        Parameter::new("pb9", "Y_ Offset", "number", 0, 100, 50),
        Parameter::new("pb10", "Show Progress", "number", 0, 100, 50),
        Parameter::new("pb11", "Bass Threshold", "number", 0, 100, 50),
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
    v_F2: f64,
    v_G2: f64,
    v_altRange: f64,
    v_autoColor: f64,
    v_bassDuration: f64,
    v_bassPlaying: f64,
    v_bassThreshold: f64,
    v_bassTimeAccum: f64,
    v_bassTrigger: f64,
    v_color1: f64,
    v_color2: f64,
    v_color3: f64,
    v_colorOffset: f64,
    v_elevationRange: f64,
    v_energyAverage: f64,
    v_frequencyData: Buffer,
    v_grad3: Grid,
    v_gradIndex: f64,
    v_gradP: Grid,
    v_h: f64,
    v_height: f64,
    v_i: f64,
    v_livecount: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_maxHeight: f64,
    v_minHeight: f64,
    v_motion: f64,
    v_n: f64,
    v_needsRecalc: f64,
    v_noiseFunc: f64,
    v_p: Buffer,
    v_panning: f64,
    v_perm: Buffer,
    v_pixels: Grid,
    v_scale: f64,
    v_secondcolor: f64,
    v_seed: f64,
    v_showProgressBar: f64,
    v_stripes: f64,
    v_subStripes: f64,
    v_sweepSpeed: f64,
    v_t1: f64,
    v_t1SoundOffset: f64,
    v_t2: f64,
    v_timer: f64,
    v_tx: f64,
    v_ty: f64,
    v_useSimplex: f64,
    v_v: f64,
    v_width: f64,
    v_x: f64,
    v_x0: f64,
    v_y: f64,
    v_y0: f64,
    v_z: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_F2 = f64::NAN;
        self.v_G2 = f64::NAN;
        self.v_altRange = f64::NAN;
        self.v_autoColor = f64::NAN;
        self.v_bassDuration = f64::NAN;
        self.v_bassPlaying = f64::NAN;
        self.v_bassThreshold = f64::NAN;
        self.v_bassTimeAccum = f64::NAN;
        self.v_bassTrigger = f64::NAN;
        self.v_color1 = f64::NAN;
        self.v_color2 = f64::NAN;
        self.v_color3 = f64::NAN;
        self.v_colorOffset = f64::NAN;
        self.v_elevationRange = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_gradIndex = f64::NAN;
        self.v_h = f64::NAN;
        self.v_height = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_maxHeight = f64::NAN;
        self.v_minHeight = f64::NAN;
        self.v_motion = f64::NAN;
        self.v_n = f64::NAN;
        self.v_needsRecalc = f64::NAN;
        self.v_noiseFunc = f64::NAN;
        self.v_panning = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_seed = f64::NAN;
        self.v_showProgressBar = f64::NAN;
        self.v_stripes = f64::NAN;
        self.v_subStripes = f64::NAN;
        self.v_sweepSpeed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t1SoundOffset = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_tx = f64::NAN;
        self.v_ty = f64::NAN;
        self.v_useSimplex = f64::NAN;
        self.v_v = f64::NAN;
        self.v_width = f64::NAN;
        self.v_x = f64::NAN;
        self.v_x0 = f64::NAN;
        self.v_y = f64::NAN;
        self.v_y0 = f64::NAN;
        self.v_z = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 16.0;
        self.v_height = ((132.0) / (self.v_width));
        self.v_pixels = Grid::zeros(self.v_width);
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
                    (if (self.v_i) < (self.v_width) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(self.v_i);
                    let val = Buffer::zeros(self.v_height);
                    buf.set(key, val)
                });
            }
        }
        self.v_useSimplex = 1.0;
        self.v_scale = 2.0;
        self.v_motion = 0.0;
        self.v_panning = 0.0;
        self.v_autoColor = 1.0;
        self.v_colorOffset = 0.4;
        self.v_stripes = 3.0;
        self.v_sweepSpeed = 1.0;
        self.v_subStripes = 1.0;
        self.v_x0 = 0.0;
        self.v_y0 = 0.0;
        self.v_showProgressBar = 0.0;
        self.v_bassThreshold = 0.0;
        self.v_seed = 30.0;
        self.v_bassDuration = 160.0;
        self.v_color1 = 0.0;
        self.v_color2 = 0.028;
        self.v_color3 = 0.07;
        self.v_needsRecalc = 1.0;
        self.v_bassPlaying = 0.0;
        self.v_bassTimeAccum = 0.0;
        self.v_t1SoundOffset = 0.0;
        self.v_minHeight = 0.0;
        self.v_maxHeight = 0.0;
        self.v_altRange = 0.0;
        self.v_grad3 = Grid::zeros(12.0);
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
                if !pb::truth((if (self.v_i) < (12.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_grad3.clone();
                    let key = f64::trunc(self.v_i);
                    let val = Buffer::zeros(3.0);
                    buf.set(key, val)
                });
            }
        }
        self.v_gradIndex = 0.0;
        let _ = self.f_grad(1.0, 1.0, 0.0);
        let _ = ({
            let arg_0: f64 = (-(1.0));
            self.f_grad(arg_0, 1.0, 0.0)
        });
        let _ = ({
            let arg_1: f64 = (-(1.0));
            self.f_grad(1.0, arg_1, 0.0)
        });
        let _ = ({
            let arg_0: f64 = (-(1.0));
            let arg_1: f64 = (-(1.0));
            self.f_grad(arg_0, arg_1, 0.0)
        });
        let _ = self.f_grad(1.0, 0.0, 1.0);
        let _ = ({
            let arg_0: f64 = (-(1.0));
            self.f_grad(arg_0, 0.0, 1.0)
        });
        let _ = ({
            let arg_2: f64 = (-(1.0));
            self.f_grad(1.0, 0.0, arg_2)
        });
        let _ = ({
            let arg_0: f64 = (-(1.0));
            let arg_2: f64 = (-(1.0));
            self.f_grad(arg_0, 0.0, arg_2)
        });
        let _ = self.f_grad(0.0, 1.0, 1.0);
        let _ = ({
            let arg_1: f64 = (-(1.0));
            self.f_grad(0.0, arg_1, 1.0)
        });
        let _ = ({
            let arg_2: f64 = (-(1.0));
            self.f_grad(0.0, 1.0, arg_2)
        });
        let _ = ({
            let arg_1: f64 = (-(1.0));
            let arg_2: f64 = (-(1.0));
            self.f_grad(0.0, arg_1, arg_2)
        });
        self.v_p = Buffer::zeros(256.0);
        let _ = (self.v_p.clone()).set(0.0, 151.0);
        let _ = (self.v_p.clone()).set(1.0, 160.0);
        let _ = (self.v_p.clone()).set(2.0, 137.0);
        let _ = (self.v_p.clone()).set(3.0, 91.0);
        let _ = (self.v_p.clone()).set(4.0, 90.0);
        let _ = (self.v_p.clone()).set(5.0, 15.0);
        let _ = (self.v_p.clone()).set(6.0, 131.0);
        let _ = (self.v_p.clone()).set(7.0, 13.0);
        let _ = (self.v_p.clone()).set(8.0, 201.0);
        let _ = (self.v_p.clone()).set(9.0, 95.0);
        let _ = (self.v_p.clone()).set(10.0, 96.0);
        let _ = (self.v_p.clone()).set(11.0, 53.0);
        let _ = (self.v_p.clone()).set(12.0, 194.0);
        let _ = (self.v_p.clone()).set(13.0, 233.0);
        let _ = (self.v_p.clone()).set(14.0, 7.0);
        let _ = (self.v_p.clone()).set(15.0, 225.0);
        let _ = (self.v_p.clone()).set(16.0, 140.0);
        let _ = (self.v_p.clone()).set(17.0, 36.0);
        let _ = (self.v_p.clone()).set(18.0, 103.0);
        let _ = (self.v_p.clone()).set(19.0, 30.0);
        let _ = (self.v_p.clone()).set(20.0, 69.0);
        let _ = (self.v_p.clone()).set(21.0, 142.0);
        let _ = (self.v_p.clone()).set(22.0, 8.0);
        let _ = (self.v_p.clone()).set(23.0, 99.0);
        let _ = (self.v_p.clone()).set(24.0, 37.0);
        let _ = (self.v_p.clone()).set(25.0, 240.0);
        let _ = (self.v_p.clone()).set(26.0, 21.0);
        let _ = (self.v_p.clone()).set(27.0, 10.0);
        let _ = (self.v_p.clone()).set(28.0, 23.0);
        let _ = (self.v_p.clone()).set(29.0, 190.0);
        let _ = (self.v_p.clone()).set(30.0, 6.0);
        let _ = (self.v_p.clone()).set(31.0, 148.0);
        let _ = (self.v_p.clone()).set(32.0, 247.0);
        let _ = (self.v_p.clone()).set(33.0, 120.0);
        let _ = (self.v_p.clone()).set(34.0, 234.0);
        let _ = (self.v_p.clone()).set(35.0, 75.0);
        let _ = (self.v_p.clone()).set(36.0, 0.0);
        let _ = (self.v_p.clone()).set(37.0, 26.0);
        let _ = (self.v_p.clone()).set(38.0, 197.0);
        let _ = (self.v_p.clone()).set(39.0, 62.0);
        let _ = (self.v_p.clone()).set(40.0, 94.0);
        let _ = (self.v_p.clone()).set(41.0, 252.0);
        let _ = (self.v_p.clone()).set(42.0, 219.0);
        let _ = (self.v_p.clone()).set(43.0, 203.0);
        let _ = (self.v_p.clone()).set(44.0, 117.0);
        let _ = (self.v_p.clone()).set(45.0, 35.0);
        let _ = (self.v_p.clone()).set(46.0, 11.0);
        let _ = (self.v_p.clone()).set(47.0, 32.0);
        let _ = (self.v_p.clone()).set(48.0, 57.0);
        let _ = (self.v_p.clone()).set(49.0, 177.0);
        let _ = (self.v_p.clone()).set(50.0, 33.0);
        let _ = (self.v_p.clone()).set(51.0, 88.0);
        let _ = (self.v_p.clone()).set(52.0, 237.0);
        let _ = (self.v_p.clone()).set(53.0, 149.0);
        let _ = (self.v_p.clone()).set(54.0, 56.0);
        let _ = (self.v_p.clone()).set(55.0, 87.0);
        let _ = (self.v_p.clone()).set(56.0, 174.0);
        let _ = (self.v_p.clone()).set(57.0, 20.0);
        let _ = (self.v_p.clone()).set(58.0, 125.0);
        let _ = (self.v_p.clone()).set(59.0, 136.0);
        let _ = (self.v_p.clone()).set(60.0, 171.0);
        let _ = (self.v_p.clone()).set(61.0, 168.0);
        let _ = (self.v_p.clone()).set(62.0, 68.0);
        let _ = (self.v_p.clone()).set(63.0, 175.0);
        let _ = (self.v_p.clone()).set(64.0, 74.0);
        let _ = (self.v_p.clone()).set(65.0, 165.0);
        let _ = (self.v_p.clone()).set(66.0, 71.0);
        let _ = (self.v_p.clone()).set(67.0, 134.0);
        let _ = (self.v_p.clone()).set(68.0, 139.0);
        let _ = (self.v_p.clone()).set(69.0, 48.0);
        let _ = (self.v_p.clone()).set(70.0, 27.0);
        let _ = (self.v_p.clone()).set(71.0, 166.0);
        let _ = (self.v_p.clone()).set(72.0, 77.0);
        let _ = (self.v_p.clone()).set(73.0, 146.0);
        let _ = (self.v_p.clone()).set(74.0, 158.0);
        let _ = (self.v_p.clone()).set(75.0, 231.0);
        let _ = (self.v_p.clone()).set(76.0, 83.0);
        let _ = (self.v_p.clone()).set(77.0, 111.0);
        let _ = (self.v_p.clone()).set(78.0, 229.0);
        let _ = (self.v_p.clone()).set(79.0, 122.0);
        let _ = (self.v_p.clone()).set(80.0, 60.0);
        let _ = (self.v_p.clone()).set(81.0, 211.0);
        let _ = (self.v_p.clone()).set(82.0, 133.0);
        let _ = (self.v_p.clone()).set(83.0, 230.0);
        let _ = (self.v_p.clone()).set(84.0, 220.0);
        let _ = (self.v_p.clone()).set(85.0, 105.0);
        let _ = (self.v_p.clone()).set(86.0, 92.0);
        let _ = (self.v_p.clone()).set(87.0, 41.0);
        let _ = (self.v_p.clone()).set(88.0, 55.0);
        let _ = (self.v_p.clone()).set(89.0, 46.0);
        let _ = (self.v_p.clone()).set(90.0, 245.0);
        let _ = (self.v_p.clone()).set(91.0, 40.0);
        let _ = (self.v_p.clone()).set(92.0, 244.0);
        let _ = (self.v_p.clone()).set(93.0, 102.0);
        let _ = (self.v_p.clone()).set(94.0, 143.0);
        let _ = (self.v_p.clone()).set(95.0, 54.0);
        let _ = (self.v_p.clone()).set(96.0, 65.0);
        let _ = (self.v_p.clone()).set(97.0, 25.0);
        let _ = (self.v_p.clone()).set(98.0, 63.0);
        let _ = (self.v_p.clone()).set(99.0, 161.0);
        let _ = (self.v_p.clone()).set(100.0, 1.0);
        let _ = (self.v_p.clone()).set(101.0, 216.0);
        let _ = (self.v_p.clone()).set(102.0, 80.0);
        let _ = (self.v_p.clone()).set(103.0, 73.0);
        let _ = (self.v_p.clone()).set(104.0, 209.0);
        let _ = (self.v_p.clone()).set(105.0, 76.0);
        let _ = (self.v_p.clone()).set(106.0, 132.0);
        let _ = (self.v_p.clone()).set(107.0, 187.0);
        let _ = (self.v_p.clone()).set(108.0, 208.0);
        let _ = (self.v_p.clone()).set(109.0, 89.0);
        let _ = (self.v_p.clone()).set(110.0, 18.0);
        let _ = (self.v_p.clone()).set(111.0, 169.0);
        let _ = (self.v_p.clone()).set(112.0, 200.0);
        let _ = (self.v_p.clone()).set(113.0, 196.0);
        let _ = (self.v_p.clone()).set(114.0, 135.0);
        let _ = (self.v_p.clone()).set(115.0, 130.0);
        let _ = (self.v_p.clone()).set(116.0, 116.0);
        let _ = (self.v_p.clone()).set(117.0, 188.0);
        let _ = (self.v_p.clone()).set(118.0, 159.0);
        let _ = (self.v_p.clone()).set(119.0, 86.0);
        let _ = (self.v_p.clone()).set(120.0, 164.0);
        let _ = (self.v_p.clone()).set(121.0, 100.0);
        let _ = (self.v_p.clone()).set(122.0, 109.0);
        let _ = (self.v_p.clone()).set(123.0, 198.0);
        let _ = (self.v_p.clone()).set(124.0, 173.0);
        let _ = (self.v_p.clone()).set(125.0, 186.0);
        let _ = (self.v_p.clone()).set(126.0, 3.0);
        let _ = (self.v_p.clone()).set(127.0, 64.0);
        let _ = (self.v_p.clone()).set(128.0, 52.0);
        let _ = (self.v_p.clone()).set(129.0, 217.0);
        let _ = (self.v_p.clone()).set(130.0, 226.0);
        let _ = (self.v_p.clone()).set(131.0, 250.0);
        let _ = (self.v_p.clone()).set(132.0, 124.0);
        let _ = (self.v_p.clone()).set(133.0, 123.0);
        let _ = (self.v_p.clone()).set(134.0, 5.0);
        let _ = (self.v_p.clone()).set(135.0, 202.0);
        let _ = (self.v_p.clone()).set(136.0, 38.0);
        let _ = (self.v_p.clone()).set(137.0, 147.0);
        let _ = (self.v_p.clone()).set(138.0, 118.0);
        let _ = (self.v_p.clone()).set(139.0, 126.0);
        let _ = (self.v_p.clone()).set(140.0, 255.0);
        let _ = (self.v_p.clone()).set(141.0, 82.0);
        let _ = (self.v_p.clone()).set(142.0, 85.0);
        let _ = (self.v_p.clone()).set(143.0, 212.0);
        let _ = (self.v_p.clone()).set(144.0, 207.0);
        let _ = (self.v_p.clone()).set(145.0, 206.0);
        let _ = (self.v_p.clone()).set(146.0, 59.0);
        let _ = (self.v_p.clone()).set(147.0, 227.0);
        let _ = (self.v_p.clone()).set(148.0, 47.0);
        let _ = (self.v_p.clone()).set(149.0, 16.0);
        let _ = (self.v_p.clone()).set(150.0, 58.0);
        let _ = (self.v_p.clone()).set(151.0, 17.0);
        let _ = (self.v_p.clone()).set(152.0, 182.0);
        let _ = (self.v_p.clone()).set(153.0, 189.0);
        let _ = (self.v_p.clone()).set(154.0, 28.0);
        let _ = (self.v_p.clone()).set(155.0, 42.0);
        let _ = (self.v_p.clone()).set(156.0, 223.0);
        let _ = (self.v_p.clone()).set(157.0, 183.0);
        let _ = (self.v_p.clone()).set(158.0, 170.0);
        let _ = (self.v_p.clone()).set(159.0, 213.0);
        let _ = (self.v_p.clone()).set(160.0, 119.0);
        let _ = (self.v_p.clone()).set(161.0, 248.0);
        let _ = (self.v_p.clone()).set(162.0, 152.0);
        let _ = (self.v_p.clone()).set(163.0, 2.0);
        let _ = (self.v_p.clone()).set(164.0, 44.0);
        let _ = (self.v_p.clone()).set(165.0, 154.0);
        let _ = (self.v_p.clone()).set(166.0, 163.0);
        let _ = (self.v_p.clone()).set(167.0, 70.0);
        let _ = (self.v_p.clone()).set(168.0, 221.0);
        let _ = (self.v_p.clone()).set(169.0, 153.0);
        let _ = (self.v_p.clone()).set(170.0, 101.0);
        let _ = (self.v_p.clone()).set(171.0, 155.0);
        let _ = (self.v_p.clone()).set(172.0, 167.0);
        let _ = (self.v_p.clone()).set(173.0, 43.0);
        let _ = (self.v_p.clone()).set(174.0, 172.0);
        let _ = (self.v_p.clone()).set(175.0, 9.0);
        let _ = (self.v_p.clone()).set(176.0, 129.0);
        let _ = (self.v_p.clone()).set(177.0, 22.0);
        let _ = (self.v_p.clone()).set(178.0, 39.0);
        let _ = (self.v_p.clone()).set(179.0, 253.0);
        let _ = (self.v_p.clone()).set(180.0, 19.0);
        let _ = (self.v_p.clone()).set(181.0, 98.0);
        let _ = (self.v_p.clone()).set(182.0, 108.0);
        let _ = (self.v_p.clone()).set(183.0, 110.0);
        let _ = (self.v_p.clone()).set(184.0, 79.0);
        let _ = (self.v_p.clone()).set(185.0, 113.0);
        let _ = (self.v_p.clone()).set(186.0, 224.0);
        let _ = (self.v_p.clone()).set(187.0, 232.0);
        let _ = (self.v_p.clone()).set(188.0, 178.0);
        let _ = (self.v_p.clone()).set(189.0, 185.0);
        let _ = (self.v_p.clone()).set(190.0, 112.0);
        let _ = (self.v_p.clone()).set(191.0, 104.0);
        let _ = (self.v_p.clone()).set(192.0, 218.0);
        let _ = (self.v_p.clone()).set(193.0, 246.0);
        let _ = (self.v_p.clone()).set(194.0, 97.0);
        let _ = (self.v_p.clone()).set(195.0, 228.0);
        let _ = (self.v_p.clone()).set(196.0, 251.0);
        let _ = (self.v_p.clone()).set(197.0, 34.0);
        let _ = (self.v_p.clone()).set(198.0, 242.0);
        let _ = (self.v_p.clone()).set(199.0, 193.0);
        let _ = (self.v_p.clone()).set(200.0, 238.0);
        let _ = (self.v_p.clone()).set(201.0, 210.0);
        let _ = (self.v_p.clone()).set(202.0, 144.0);
        let _ = (self.v_p.clone()).set(203.0, 12.0);
        let _ = (self.v_p.clone()).set(204.0, 191.0);
        let _ = (self.v_p.clone()).set(205.0, 179.0);
        let _ = (self.v_p.clone()).set(206.0, 162.0);
        let _ = (self.v_p.clone()).set(207.0, 241.0);
        let _ = (self.v_p.clone()).set(208.0, 81.0);
        let _ = (self.v_p.clone()).set(209.0, 51.0);
        let _ = (self.v_p.clone()).set(210.0, 145.0);
        let _ = (self.v_p.clone()).set(211.0, 235.0);
        let _ = (self.v_p.clone()).set(212.0, 249.0);
        let _ = (self.v_p.clone()).set(213.0, 14.0);
        let _ = (self.v_p.clone()).set(214.0, 239.0);
        let _ = (self.v_p.clone()).set(215.0, 107.0);
        let _ = (self.v_p.clone()).set(216.0, 49.0);
        let _ = (self.v_p.clone()).set(217.0, 192.0);
        let _ = (self.v_p.clone()).set(218.0, 214.0);
        let _ = (self.v_p.clone()).set(219.0, 31.0);
        let _ = (self.v_p.clone()).set(220.0, 181.0);
        let _ = (self.v_p.clone()).set(221.0, 199.0);
        let _ = (self.v_p.clone()).set(222.0, 106.0);
        let _ = (self.v_p.clone()).set(223.0, 157.0);
        let _ = (self.v_p.clone()).set(224.0, 184.0);
        let _ = (self.v_p.clone()).set(225.0, 84.0);
        let _ = (self.v_p.clone()).set(226.0, 204.0);
        let _ = (self.v_p.clone()).set(227.0, 176.0);
        let _ = (self.v_p.clone()).set(228.0, 115.0);
        let _ = (self.v_p.clone()).set(229.0, 121.0);
        let _ = (self.v_p.clone()).set(230.0, 50.0);
        let _ = (self.v_p.clone()).set(231.0, 45.0);
        let _ = (self.v_p.clone()).set(232.0, 127.0);
        let _ = (self.v_p.clone()).set(233.0, 4.0);
        let _ = (self.v_p.clone()).set(234.0, 150.0);
        let _ = (self.v_p.clone()).set(235.0, 254.0);
        let _ = (self.v_p.clone()).set(236.0, 138.0);
        let _ = (self.v_p.clone()).set(237.0, 236.0);
        let _ = (self.v_p.clone()).set(238.0, 205.0);
        let _ = (self.v_p.clone()).set(239.0, 93.0);
        let _ = (self.v_p.clone()).set(240.0, 222.0);
        let _ = (self.v_p.clone()).set(241.0, 114.0);
        let _ = (self.v_p.clone()).set(242.0, 67.0);
        let _ = (self.v_p.clone()).set(243.0, 29.0);
        let _ = (self.v_p.clone()).set(244.0, 24.0);
        let _ = (self.v_p.clone()).set(245.0, 72.0);
        let _ = (self.v_p.clone()).set(246.0, 243.0);
        let _ = (self.v_p.clone()).set(247.0, 141.0);
        let _ = (self.v_p.clone()).set(248.0, 128.0);
        let _ = (self.v_p.clone()).set(249.0, 195.0);
        let _ = (self.v_p.clone()).set(250.0, 78.0);
        let _ = (self.v_p.clone()).set(251.0, 66.0);
        let _ = (self.v_p.clone()).set(252.0, 215.0);
        let _ = (self.v_p.clone()).set(253.0, 61.0);
        let _ = (self.v_p.clone()).set(254.0, 156.0);
        let _ = (self.v_p.clone()).set(255.0, 180.0);
        self.v_perm = Buffer::zeros(512.0);
        self.v_gradP = Grid::zeros(512.0);
        let _ = ({
            let arg_0: f64 = self.v_seed;
            self.f_perlinSeed(arg_0)
        });
        self.v_F2 = (((f64::sqrt(3.0)) - (1.0)) / (2.0));
        self.v_G2 = (((3.0) - (f64::sqrt(3.0))) / (6.0));
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderPerlinOrSimplex(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderScale(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderMotion(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderAutoColor(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderAutoColorPalette(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderNumberOfStripes(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderStripeSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[7]) / (100.0));
            self.f_sliderStripeWeight(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[8]) / (100.0));
            self.f_sliderX_Offset(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[9]) / (100.0));
            self.f_sliderY_Offset(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[10]) / (100.0));
            self.f_sliderShowProgress(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[11]) / (100.0));
            self.f_sliderBassThreshold(arg_0)
        });
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
        (
            self.v_frequencyData,
            self.v_energyAverage,
            self.v_maxFrequencyMagnitude,
            self.v_maxFrequency,
        ) = patterns::spectrum(ctx);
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
    fn f_beforeRender(&mut self, mut v_l3650_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = (((((0.44) / (self.v_sweepSpeed)) * (self.v_stripes)) / (65.536)),);
            self.pb.time(__arg0)
        });
        if pb::truth(self.v_bassThreshold) {
            let _ = ({
                let arg_0: f64 = v_l3650_delta;
                self.f_reactToSound(arg_0)
            });
        }
        self.v_t1 = (((self.v_t1) + (self.v_t1SoundOffset)) % (1.0));
        self.v_t2 = self.pb.time(((100.0) / (65.536)));
        self.v_tx = (((((self.v_panning) * (40.0)) / (self.v_scale))
            * (f64::sin(((TAU) * (self.v_t2)))))
            / (2.0));
        self.v_ty = (((((self.v_panning) * (40.0)) / (self.v_scale))
            * (f64::cos(((TAU) * (self.v_t2)))))
            / (2.0));
        if pb::truth(
            ({
                let __lhs = self.v_needsRecalc;
                if !pb::truth(__lhs) {
                    self.v_panning
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let arg_0: f64 = ((self.v_tx) + (self.v_x0));
                let arg_1: f64 = ((self.v_ty) + (self.v_y0));
                self.f_recalculate(arg_0, arg_1)
            });
            self.v_needsRecalc = 0.0;
        }
        f64::NAN
    }
    fn f_dot2(
        &mut self,
        mut v_l10503_gradElement: Buffer,
        mut v_l10503_x: f64,
        mut v_l10503_y: f64,
    ) -> f64 {
        return ((((v_l10503_gradElement.clone()).get(0.0)) * (v_l10503_x))
            + (((v_l10503_gradElement.clone()).get(1.0)) * (v_l10503_y)));
        f64::NAN
    }
    fn f_fade(&mut self, mut v_l12910_t: f64) -> f64 {
        return ((((v_l12910_t) * (v_l12910_t)) * (v_l12910_t))
            * (((v_l12910_t) * (((v_l12910_t) * (6.0)) - (15.0))) + (10.0)));
        f64::NAN
    }
    fn f_grad(&mut self, mut v_l6205_x: f64, mut v_l6205_y: f64, mut v_l6205_z: f64) -> f64 {
        let _ = ({
            let buf = (self.v_grad3.clone()).row(f64::trunc(self.v_gradIndex));
            let key = 0.0;
            let val = v_l6205_x;
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_grad3.clone()).row(f64::trunc(self.v_gradIndex));
            let key = 0.0;
            let val = v_l6205_y;
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_grad3.clone()).row(f64::trunc(self.v_gradIndex));
            let key = 0.0;
            let val = v_l6205_z;
            buf.set(key, val)
        });
        let _ = ({
            let old = self.v_gradIndex;
            self.v_gradIndex += 1.0;
            old
        });
        f64::NAN
    }
    fn f_lerp(&mut self, mut v_l12977_a: f64, mut v_l12977_b: f64, mut v_l12977_t: f64) -> f64 {
        return ((((1.0) - (v_l12977_t)) * (v_l12977_a)) + ((v_l12977_t) * (v_l12977_b)));
        f64::NAN
    }
    fn f_perlin2(&mut self, mut v_l13131_x: f64, mut v_l13131_y: f64) -> f64 {
        let mut v_l13131_X: f64 = f64::NAN;
        let mut v_l13131_Y: f64 = f64::NAN;
        let mut v_l13131_n00: f64 = f64::NAN;
        let mut v_l13131_n01: f64 = f64::NAN;
        let mut v_l13131_n10: f64 = f64::NAN;
        let mut v_l13131_n11: f64 = f64::NAN;
        let mut v_l13131_u: f64 = f64::NAN;
        v_l13131_X = f64::floor(v_l13131_x);
        v_l13131_Y = f64::floor(v_l13131_y);
        v_l13131_x = ((v_l13131_x) - (v_l13131_X));
        v_l13131_y = ((v_l13131_y) - (v_l13131_Y));
        v_l13131_X = f64::from(pb::int(v_l13131_X) & pb::int(255.0));
        v_l13131_Y = f64::from(pb::int(v_l13131_Y) & pb::int(255.0));
        v_l13131_n00 = ({
            let arg_0: Buffer = (self.v_gradP.clone()).row(f64::trunc(
                ((v_l13131_X) + ((self.v_perm.clone()).get(f64::trunc(v_l13131_Y)))),
            ));
            let arg_1: f64 = v_l13131_x;
            let arg_2: f64 = v_l13131_y;
            self.f_dot2(arg_0, arg_1, arg_2)
        });
        v_l13131_n01 = ({
            let arg_0: Buffer = (self.v_gradP.clone()).row(f64::trunc(
                ((v_l13131_X) + ((self.v_perm.clone()).get(f64::trunc(((v_l13131_Y) + (1.0)))))),
            ));
            let arg_1: f64 = v_l13131_x;
            let arg_2: f64 = ((v_l13131_y) - (1.0));
            self.f_dot2(arg_0, arg_1, arg_2)
        });
        v_l13131_n10 = ({
            let arg_0: Buffer = (self.v_gradP.clone()).row(f64::trunc(
                (((v_l13131_X) + (1.0)) + ((self.v_perm.clone()).get(f64::trunc(v_l13131_Y)))),
            ));
            let arg_1: f64 = ((v_l13131_x) - (1.0));
            let arg_2: f64 = v_l13131_y;
            self.f_dot2(arg_0, arg_1, arg_2)
        });
        v_l13131_n11 = ({
            let arg_0: Buffer = (self.v_gradP.clone()).row(f64::trunc(
                (((v_l13131_X) + (1.0))
                    + ((self.v_perm.clone()).get(f64::trunc(((v_l13131_Y) + (1.0)))))),
            ));
            let arg_1: f64 = ((v_l13131_x) - (1.0));
            let arg_2: f64 = ((v_l13131_y) - (1.0));
            self.f_dot2(arg_0, arg_1, arg_2)
        });
        v_l13131_u = ({
            let arg_0: f64 = v_l13131_x;
            self.f_fade(arg_0)
        });
        return ((0.5)
            + ({
                let arg_0: f64 = ({
                    let arg_0: f64 = v_l13131_n00;
                    let arg_1: f64 = v_l13131_n10;
                    let arg_2: f64 = v_l13131_u;
                    self.f_lerp(arg_0, arg_1, arg_2)
                });
                let arg_1: f64 = ({
                    let arg_0: f64 = v_l13131_n01;
                    let arg_1: f64 = v_l13131_n11;
                    let arg_2: f64 = v_l13131_u;
                    self.f_lerp(arg_0, arg_1, arg_2)
                });
                let arg_2: f64 = ({
                    let arg_0: f64 = v_l13131_y;
                    self.f_fade(arg_0)
                });
                self.f_lerp(arg_0, arg_1, arg_2)
            }));
        f64::NAN
    }
    fn f_perlinSeed(&mut self, mut v_l9968_seed: f64) -> f64 {
        let mut v_l9968_perlinv: f64 = f64::NAN;
        if pb::truth(
            ({
                let __lhs = (if (v_l9968_seed) > (0.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (v_l9968_seed) < (1.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l9968_seed = ((v_l9968_seed) * (32768.0));
        }
        v_l9968_seed = f64::floor(v_l9968_seed);
        if pb::truth((if (v_l9968_seed) < (256.0) { 1.0 } else { 0.0 })) {
            v_l9968_seed = f64::from(
                pb::int(v_l9968_seed)
                    | pb::int(f64::from(
                        pb::int(v_l9968_seed).wrapping_shl(pb::int(8.0) as u32),
                    )),
            );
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
                if !pb::truth((if (self.v_i) < (256.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l9968_perlinv = 0.0;
                if pb::truth(f64::from(pb::int(self.v_i) & pb::int(1.0))) {
                    v_l9968_perlinv = f64::from(
                        pb::int((self.v_p.clone()).get(f64::trunc(self.v_i)))
                            ^ pb::int(f64::from(pb::int(v_l9968_seed) & pb::int(255.0))),
                    );
                } else {
                    v_l9968_perlinv = f64::from(
                        pb::int((self.v_p.clone()).get(f64::trunc(self.v_i)))
                            ^ pb::int(f64::from(
                                pb::int(f64::from(
                                    pb::int(v_l9968_seed).wrapping_shr(pb::int(8.0) as u32),
                                )) & pb::int(255.0),
                            )),
                    );
                }
                let _ = ({
                    let buf = self.v_perm.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ({
                        let buf = self.v_perm.clone();
                        let key = f64::trunc(((self.v_i) + (256.0)));
                        let val = v_l9968_perlinv;
                        buf.set(key, val)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_gradP.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ({
                        let buf = self.v_gradP.clone();
                        let key = f64::trunc(((self.v_i) + (256.0)));
                        let val =
                            (self.v_grad3.clone()).row(f64::trunc(((v_l9968_perlinv) % (12.0))));
                        buf.set(key, val)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_reactToSound(&mut self, mut v_l3202_delta: f64) -> f64 {
        self.v_bassTrigger = (if (((((self.v_frequencyData.clone()).get(2.0))
            + ((self.v_frequencyData.clone()).get(3.0)))
            + ((self.v_frequencyData.clone()).get(4.0)))
            + ((self.v_frequencyData.clone()).get(5.0)))
            > (self.v_bassThreshold)
        {
            1.0
        } else {
            0.0
        });
        self.v_bassPlaying = ({
            let __lhs = self.v_bassPlaying;
            if !pb::truth(__lhs) {
                self.v_bassTrigger
            } else {
                __lhs
            }
        });
        if pb::truth(self.v_bassPlaying) {
            self.v_bassTimeAccum = ((self.v_bassTimeAccum) + (v_l3202_delta));
            self.v_t1SoundOffset = ((self.v_t1SoundOffset)
                + ((f64::from(pb::int(v_l3202_delta).wrapping_shr(pb::int(11.0) as u32)))
                    * ((1.0) + (self.v_sweepSpeed))));
            if pb::truth(
                (if (self.v_t1SoundOffset) > (1.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_t1SoundOffset = ((self.v_t1SoundOffset) - (1.0));
            }
            if pb::truth(
                (if (self.v_bassTimeAccum) > (self.v_bassDuration) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_bassTimeAccum = 0.0;
                self.v_bassPlaying = 0.0;
            }
        }
        f64::NAN
    }
    fn f_recalculate(&mut self, mut v_l4212_offsetX: f64, mut v_l4212_offsetY: f64) -> f64 {
        self.v_minHeight = ({
            self.v_maxHeight = 0.0;
            self.v_maxHeight
        });
        let _ = ({
            self.v_x = 0.0;
            self.v_x
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_x;
                        self.v_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_x) < (self.v_width) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    self.v_y = 0.0;
                    self.v_y
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_y;
                                self.v_y += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_y) < (self.v_height) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_noiseFunc = (if pb::truth(self.v_useSimplex) {
                            1.0
                        } else {
                            2.0
                        });
                        let _ = ({
                            let buf = (self.v_pixels.clone()).row(f64::trunc(self.v_x));
                            let key = f64::trunc(self.v_y);
                            let val = (match (self.v_noiseFunc) as usize {
                                1 => {
                                    ({
                                        let arg_0: f64 = ((((self.v_x) / (self.v_width))
                                            - (v_l4212_offsetX))
                                            * (self.v_scale));
                                        let arg_1: f64 = ((((self.v_y) / (self.v_height))
                                            - (v_l4212_offsetY))
                                            * (self.v_scale));
                                        self.f_simplex2(arg_0, arg_1)
                                    })
                                }
                                2 => {
                                    ({
                                        let arg_0: f64 = ((((self.v_x) / (self.v_width))
                                            - (v_l4212_offsetX))
                                            * (self.v_scale));
                                        let arg_1: f64 = ((((self.v_y) / (self.v_height))
                                            - (v_l4212_offsetY))
                                            * (self.v_scale));
                                        self.f_perlin2(arg_0, arg_1)
                                    })
                                }
                                _ => f64::NAN,
                            });
                            buf.set(key, val)
                        });
                        self.v_minHeight = min(
                            self.v_minHeight,
                            ((self.v_pixels.clone()).row(f64::trunc(self.v_x)))
                                .get(f64::trunc(self.v_y)),
                        );
                        self.v_maxHeight = max(
                            self.v_maxHeight,
                            ((self.v_pixels.clone()).row(f64::trunc(self.v_x)))
                                .get(f64::trunc(self.v_y)),
                        );
                    }
                }
            }
        }
        self.v_elevationRange = ((self.v_maxHeight) - (self.v_minHeight));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l4743_index: f64,
        mut v_l4743_x: f64,
        mut v_l4743_y: f64,
    ) -> f64 {
        self.v_z = ((self.v_pixels.clone()).row(f64::trunc(((v_l4743_x) * (self.v_width)))))
            .get(f64::trunc(((v_l4743_y) * (self.v_height))));
        self.v_n = (((self.v_z) - (self.v_minHeight)) / (self.v_elevationRange));
        if pb::truth(self.v_autoColor) {
            self.v_h = ((((f64::floor(((self.v_stripes) * ((self.v_n) - (self.v_t1)))))
                / (self.v_stripes))
                % (1.0))
                - (self.v_colorOffset));
        } else {
            self.v_stripes = 3.0;
            self.v_h = (((self.v_color1)
                + (((self.v_color2) - (self.v_color1))
                    * (pb::square(
                        (((self.v_n) - (self.v_t1)) - ((1.0) / (3.0))),
                        ((2.0) / (3.0)),
                    ))))
                + (((self.v_color3) - (self.v_color2))
                    * (pb::square(
                        (((self.v_n) - (self.v_t1)) - ((2.0) / (3.0))),
                        ((1.0) / (3.0)),
                    ))));
        }
        self.v_v =
            pb::triangle(((((self.v_n) - (self.v_t1)) * (self.v_subStripes)) * (self.v_stripes)));
        self.v_v = ((self.v_v)
            * (if ((f64::floor(
                (((((1.0) + (self.v_n)) - (self.v_t1)) * (self.v_subStripes)) * (self.v_stripes)),
            )) % (self.v_subStripes))
                == (0.0)
            {
                1.0
            } else {
                0.0
            }));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        if pb::truth(self.v_showProgressBar) {
            if pb::truth(
                ({
                    let __lhs = (if (v_l4743_y) >= (((self.v_height) - (1.0)) / (self.v_height)) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if ((f64::abs(((self.v_t1) - (v_l4743_x)))) * (self.v_width)) < (2.0) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        0.0,
                        0.0,
                        ((1.0)
                            - (pb::clamp(
                                f64::abs((((self.v_t1) - (v_l4743_x)) * (self.v_width))),
                                0.0,
                                1.0,
                            ))),
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_simplex2(&mut self, mut v_l10808_xin: f64, mut v_l10808_yin: f64) -> f64 {
        let mut v_l10808_gi0: Buffer = Default::default();
        let mut v_l10808_gi1: Buffer = Default::default();
        let mut v_l10808_gi2: Buffer = Default::default();
        let mut v_l10808_i: f64 = f64::NAN;
        let mut v_l10808_i1: f64 = f64::NAN;
        let mut v_l10808_j: f64 = f64::NAN;
        let mut v_l10808_j1: f64 = f64::NAN;
        let mut v_l10808_n0: f64 = f64::NAN;
        let mut v_l10808_n1: f64 = f64::NAN;
        let mut v_l10808_n2: f64 = f64::NAN;
        let mut v_l10808_pst0: f64 = f64::NAN;
        let mut v_l10808_pst1: f64 = f64::NAN;
        let mut v_l10808_pst2: f64 = f64::NAN;
        let mut v_l10808_s: f64 = f64::NAN;
        let mut v_l10808_t: f64 = f64::NAN;
        let mut v_l10808_x0: f64 = f64::NAN;
        let mut v_l10808_x1: f64 = f64::NAN;
        let mut v_l10808_x2: f64 = f64::NAN;
        let mut v_l10808_y0: f64 = f64::NAN;
        let mut v_l10808_y1: f64 = f64::NAN;
        let mut v_l10808_y2: f64 = f64::NAN;
        v_l10808_n0 = 0.0;
        v_l10808_n1 = 0.0;
        v_l10808_n2 = 0.0;
        v_l10808_s = (((v_l10808_xin) + (v_l10808_yin)) * (self.v_F2));
        v_l10808_i = f64::floor(((v_l10808_xin) + (v_l10808_s)));
        v_l10808_j = f64::floor(((v_l10808_yin) + (v_l10808_s)));
        v_l10808_t = (((v_l10808_i) + (v_l10808_j)) * (self.v_G2));
        v_l10808_x0 = (((v_l10808_xin) - (v_l10808_i)) + (v_l10808_t));
        v_l10808_y0 = (((v_l10808_yin) - (v_l10808_j)) + (v_l10808_t));
        v_l10808_i1 = 0.0;
        v_l10808_j1 = 0.0;
        if pb::truth(
            (if (v_l10808_x0) > (v_l10808_y0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l10808_i1 = 1.0;
            v_l10808_j1 = 0.0;
        } else {
            v_l10808_i1 = 0.0;
            v_l10808_j1 = 1.0;
        }
        v_l10808_x1 = (((v_l10808_x0) - (v_l10808_i1)) + (self.v_G2));
        v_l10808_y1 = (((v_l10808_y0) - (v_l10808_j1)) + (self.v_G2));
        v_l10808_x2 = (((v_l10808_x0) - (1.0)) + ((2.0) * (self.v_G2)));
        v_l10808_y2 = (((v_l10808_y0) - (1.0)) + ((2.0) * (self.v_G2)));
        v_l10808_i = f64::from(pb::int(v_l10808_i) & pb::int(255.0));
        v_l10808_j = f64::from(pb::int(v_l10808_j) & pb::int(255.0));
        v_l10808_gi0 = (self.v_gradP.clone()).row(f64::trunc(
            ((v_l10808_i) + ((self.v_perm.clone()).get(f64::trunc(v_l10808_j)))),
        ));
        v_l10808_gi1 = (self.v_gradP.clone()).row(f64::trunc(
            (((v_l10808_i) + (v_l10808_i1))
                + ((self.v_perm.clone()).get(f64::trunc(((v_l10808_j) + (v_l10808_j1)))))),
        ));
        v_l10808_gi2 = (self.v_gradP.clone()).row(f64::trunc(
            (((v_l10808_i) + (1.0))
                + ((self.v_perm.clone()).get(f64::trunc(((v_l10808_j) + (1.0)))))),
        ));
        v_l10808_pst0 =
            (((0.5) - ((v_l10808_x0) * (v_l10808_x0))) - ((v_l10808_y0) * (v_l10808_y0)));
        if pb::truth((if (v_l10808_pst0) < (0.0) { 1.0 } else { 0.0 })) {
            v_l10808_n0 = 0.0;
        } else {
            v_l10808_pst0 = ((v_l10808_pst0) * (v_l10808_pst0));
            v_l10808_n0 = (((v_l10808_pst0) * (v_l10808_pst0))
                * ({
                    let arg_0: Buffer = v_l10808_gi0.clone();
                    let arg_1: f64 = v_l10808_x0;
                    let arg_2: f64 = v_l10808_y0;
                    self.f_dot2(arg_0, arg_1, arg_2)
                }));
        }
        v_l10808_pst1 =
            (((0.5) - ((v_l10808_x1) * (v_l10808_x1))) - ((v_l10808_y1) * (v_l10808_y1)));
        if pb::truth((if (v_l10808_pst1) < (0.0) { 1.0 } else { 0.0 })) {
            v_l10808_n1 = 0.0;
        } else {
            v_l10808_pst1 = ((v_l10808_pst1) * (v_l10808_pst1));
            v_l10808_n1 = (((v_l10808_pst1) * (v_l10808_pst1))
                * ({
                    let arg_0: Buffer = v_l10808_gi1.clone();
                    let arg_1: f64 = v_l10808_x1;
                    let arg_2: f64 = v_l10808_y1;
                    self.f_dot2(arg_0, arg_1, arg_2)
                }));
        }
        v_l10808_pst2 =
            (((0.5) - ((v_l10808_x2) * (v_l10808_x2))) - ((v_l10808_y2) * (v_l10808_y2)));
        if pb::truth((if (v_l10808_pst2) < (0.0) { 1.0 } else { 0.0 })) {
            v_l10808_n2 = 0.0;
        } else {
            v_l10808_pst2 = ((v_l10808_pst2) * (v_l10808_pst2));
            v_l10808_n2 = (((v_l10808_pst2) * (v_l10808_pst2))
                * ({
                    let arg_0: Buffer = v_l10808_gi2.clone();
                    let arg_1: f64 = v_l10808_x2;
                    let arg_2: f64 = v_l10808_y2;
                    self.f_dot2(arg_0, arg_1, arg_2)
                }));
        }
        return ((((70.0) * (((v_l10808_n0) + (v_l10808_n1)) + (v_l10808_n2))) + (1.0)) / (2.0));
        f64::NAN
    }
    fn f_sliderAutoColor(&mut self, mut v_l1733_v: f64) -> f64 {
        self.v_autoColor = (if (v_l1733_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderAutoColorPalette(&mut self, mut v_l1834_h: f64) -> f64 {
        self.v_colorOffset = v_l1834_h;
        f64::NAN
    }
    fn f_sliderBassThreshold(&mut self, mut v_l2481_v: f64) -> f64 {
        self.v_bassThreshold = ((v_l2481_v) * (0.03));
        f64::NAN
    }
    fn f_sliderMotion(&mut self, mut v_l1657_v: f64) -> f64 {
        self.v_panning = v_l1657_v;
        f64::NAN
    }
    fn f_sliderNumberOfStripes(&mut self, mut v_l1889_v: f64) -> f64 {
        self.v_stripes = ((1.0) + (f64::floor(((v_l1889_v) * (4.0)))));
        f64::NAN
    }
    fn f_sliderPerlinOrSimplex(&mut self, mut v_l1471_v: f64) -> f64 {
        self.v_useSimplex = (if (v_l1471_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderScale(&mut self, mut v_l1562_v: f64) -> f64 {
        self.v_scale = ((1.0) + ((v_l1562_v) * (4.0)));
        self.v_needsRecalc = 1.0;
        f64::NAN
    }
    fn f_sliderShowProgress(&mut self, mut v_l2388_v: f64) -> f64 {
        self.v_showProgressBar = (if (v_l2388_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderStripeSpeed(&mut self, mut v_l2003_v: f64) -> f64 {
        self.v_sweepSpeed = v_l2003_v;
        f64::NAN
    }
    fn f_sliderStripeWeight(&mut self, mut v_l2076_v: f64) -> f64 {
        self.v_subStripes = ((5.0) - (f64::floor(((v_l2076_v) * (4.0)))));
        f64::NAN
    }
    fn f_sliderX_Offset(&mut self, mut v_l2200_x: f64) -> f64 {
        self.v_x0 = (((v_l2200_x) * (self.v_scale)) * (4.0));
        self.v_needsRecalc = 1.0;
        f64::NAN
    }
    fn f_sliderY_Offset(&mut self, mut v_l2294_y: f64) -> f64 {
        self.v_y0 = (((v_l2294_y) * (self.v_scale)) * (4.0));
        self.v_needsRecalc = 1.0;
        f64::NAN
    }
}
