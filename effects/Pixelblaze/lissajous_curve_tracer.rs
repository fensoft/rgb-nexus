// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/rw9wspkrLrPEkR7dX
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 5d7c841d58ecf866c33d7f5402accf34a50df385f8182dc1d0d16bf79ef479b8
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
    id: "pixelblaze:5d7c841d58ecf866c33d7f5402accf34a50df385f8182dc1d0d16bf79ef479b8",
    name: "Lissajous curve tracer",
    source: "Pixelblaze",
    sha256: Some("186340e2db0f1123397e8a5a6a223e97df3ee9e1bd0aebc514dc58248ccc7f74"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Hue Shift", "number", 0, 100, 50),
        Parameter::new("pb1", "Hue Shift Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Persistence", "number", 0, 100, 50),
        Parameter::new("pb3", "Size", "number", 0, 100, 50),
        Parameter::new("pb4", "Speed", "number", 0, 100, 50),
        Parameter::new("pb5", "A", "number", 0, 100, 50),
        Parameter::new("pb6", "B", "number", 0, 100, 50),
        Parameter::new("pb7", "Delta", "number", 0, 100, 50),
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
    v_a1: f64,
    v_b1: f64,
    v_clearOnChange: f64,
    v_d1: f64,
    v_fade: f64,
    v_frameHue: f64,
    v_h: f64,
    v_hueShift: f64,
    v_hueShiftTimer: Buffer,
    v_hues: Buffer,
    v_livecount: f64,
    v_pixelDensity: f64,
    v_pixels: Buffer,
    v_s: f64,
    v_secondcolor: f64,
    v_t: Buffer,
    v_timer: f64,
    v_v: f64,
    v_x1: f64,
    v_y1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a1 = f64::NAN;
        self.v_b1 = f64::NAN;
        self.v_clearOnChange = f64::NAN;
        self.v_d1 = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_frameHue = f64::NAN;
        self.v_h = f64::NAN;
        self.v_hueShift = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_pixelDensity = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x1 = f64::NAN;
        self.v_y1 = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_clearOnChange = 1.0;
        self.v_x1 = 0.0;
        self.v_y1 = 0.0;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_hues = Buffer::zeros(132.0);
        self.v_frameHue = 0.0;
        self.v_pixelDensity = 8.0;
        self.v_t = self.f_timer(0.1);
        self.v_a1 = 3.0;
        self.v_b1 = 4.0;
        self.v_d1 = ((PI) / (2.0));
        self.v_fade = 0.9;
        self.v_h = 0.0;
        self.v_s = 1.0;
        self.v_v = 1.0;
        self.v_hueShift = 0.2;
        self.v_hueShiftTimer = self.f_timer(0.1);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderHueShift(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderHueShiftSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderPersistence(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderA(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderB(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[7]) / (100.0));
            self.f_sliderDelta(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1768_delta: f64) -> f64 {
        let mut v_l1768_now: f64 = f64::NAN;
        v_l1768_now = ({
            let arg_0: Buffer = self.v_t.clone();
            self.f_timerNow(arg_0)
        });
        self.v_x1 = f64::sin(((((v_l1768_now) * (self.v_a1)) * (TAU)) + (self.v_d1)));
        self.v_y1 = f64::sin((((v_l1768_now) * (self.v_b1)) * (TAU)));
        self.v_frameHue = (((self.v_h) - ((self.v_hueShift) / (2.0)))
            + ((pb::triangle(
                ({
                    let arg_0: Buffer = self.v_hueShiftTimer.clone();
                    self.f_timerNow(arg_0)
                }),
            )) * (self.v_hueShift)));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (
                ((2.0) + ((1.7) / (self.v_pixelDensity))),
                ((2.0) + ((1.7) / (self.v_pixelDensity))),
            );
            self.pb.scale(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_clearPixels(&mut self) -> f64 {
        if pb::truth(self.v_clearOnChange) {
            let _ = ({
                let items = self.v_pixels.clone();
                let dest = items.clone();
                for ix in 0..items.length() as usize {
                    let next = 0.0;
                    dest.set(ix as f64, next);
                }
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_hsvPickerColor(
        &mut self,
        mut v_l773__h: f64,
        mut v_l773__s: f64,
        mut v_l773__v: f64,
    ) -> f64 {
        self.v_h = v_l773__h;
        self.v_v = v_l773__v;
        self.v_s = v_l773__s;
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2231_index: f64,
        mut v_l2231_x: f64,
        mut v_l2231_y: f64,
    ) -> f64 {
        let mut v_l2231_closeness: f64 = f64::NAN;
        let mut v_l2231_distance: f64 = f64::NAN;
        let mut v_l2231_pixelValue: f64 = f64::NAN;
        v_l2231_distance = hypot(((self.v_x1) - (v_l2231_x)), ((self.v_y1) - (v_l2231_y)));
        v_l2231_closeness = pb::clamp(
            ((1.0) - ((v_l2231_distance) * (self.v_pixelDensity))),
            0.0,
            1.0,
        );
        v_l2231_pixelValue = ({
            let buf = self.v_pixels.clone();
            let key = f64::trunc(v_l2231_index);
            let val = max(
                (((self.v_pixels.clone()).get(f64::trunc(v_l2231_index))) * (self.v_fade)),
                v_l2231_closeness,
            );
            buf.set(key, val)
        });
        if pb::truth(
            (if (v_l2231_closeness) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = self.v_hues.clone();
                let key = f64::trunc(v_l2231_index);
                let val = self.v_frameHue;
                buf.set(key, val)
            });
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_hues.clone()).get(f64::trunc(v_l2231_index)),
                self.v_s,
                ((v_l2231_pixelValue) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderA(&mut self, mut v_l1274_v: f64) -> f64 {
        let mut v_l1274_newValue: f64 = f64::NAN;
        v_l1274_newValue = ((1.0) + (f64::floor(((v_l1274_v) * (7.0)))));
        if pb::truth(
            (if (self.v_a1) != (v_l1274_newValue) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_clearPixels();
        }
        self.v_a1 = v_l1274_newValue;
        f64::NAN
    }
    fn f_sliderB(&mut self, mut v_l1418_v: f64) -> f64 {
        let mut v_l1418_newValue: f64 = f64::NAN;
        v_l1418_newValue = ((1.0) + (f64::floor(((v_l1418_v) * (7.0)))));
        if pb::truth(
            (if (self.v_b1) != (v_l1418_newValue) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_clearPixels();
        }
        self.v_b1 = v_l1418_newValue;
        f64::NAN
    }
    fn f_sliderDelta(&mut self, mut v_l1556_v: f64) -> f64 {
        let mut v_l1556_newValue: f64 = f64::NAN;
        v_l1556_v = ((f64::floor(((v_l1556_v) * (7.0)))) / (8.0));
        v_l1556_newValue = (((PI) * (2.0)) * (v_l1556_v));
        if pb::truth(
            (if (self.v_d1) != (v_l1556_newValue) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_clearPixels();
        }
        self.v_d1 = v_l1556_newValue;
        f64::NAN
    }
    fn f_sliderHueShift(&mut self, mut v_l865_v: f64) -> f64 {
        self.v_hueShift = v_l865_v;
        f64::NAN
    }
    fn f_sliderHueShiftSpeed(&mut self, mut v_l912_v: f64) -> f64 {
        v_l912_v = ((1.0) - (v_l912_v));
        let _ = ({
            let arg_0: Buffer = self.v_hueShiftTimer.clone();
            let arg_1: f64 = ((0.001) + (((v_l912_v) * (v_l912_v)) * (v_l912_v)));
            self.f_timerSetInterval(arg_0, arg_1)
        });
        f64::NAN
    }
    fn f_sliderPersistence(&mut self, mut v_l1039_v: f64) -> f64 {
        v_l1039_v = ((1.0) - (v_l1039_v));
        self.v_fade = ((1.0) - ((v_l1039_v) * (v_l1039_v)));
        f64::NAN
    }
    fn f_sliderSize(&mut self, mut v_l1099_v: f64) -> f64 {
        v_l1099_v = ((1.0) - (v_l1099_v));
        self.v_pixelDensity = ((1.0) + (((v_l1099_v) * (v_l1099_v)) * (32.0)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1165_v: f64) -> f64 {
        v_l1165_v = ((1.0) - (v_l1165_v));
        let _ = ({
            let arg_0: Buffer = self.v_t.clone();
            let arg_1: f64 = ((0.001) + ((((v_l1165_v) * (v_l1165_v)) * (v_l1165_v)) / (5.0)));
            self.f_timerSetInterval(arg_0, arg_1)
        });
        f64::NAN
    }
    fn f_timer(&mut self, mut v_l2815_interval: f64) -> Buffer {
        return Buffer::from_vec(vec![0.0, v_l2815_interval]);
        Default::default()
    }
    fn f_timerNow(&mut self, mut v_l3153_timer: Buffer) -> f64 {
        return (((self.pb.time((v_l3153_timer.clone()).get(1.0)))
            + ((v_l3153_timer.clone()).get(0.0)))
            % (1.0));
        f64::NAN
    }
    fn f_timerSetInterval(&mut self, mut v_l2868_timer: Buffer, mut v_l2868_interval: f64) -> f64 {
        let mut v_l2868_p1: f64 = f64::NAN;
        let mut v_l2868_p2: f64 = f64::NAN;
        v_l2868_p1 = self.pb.time((v_l2868_timer.clone()).get(1.0));
        v_l2868_p2 = self.pb.time(v_l2868_interval);
        let _ = ({
            let buf = v_l2868_timer.clone();
            let key = 0.0;
            let val = pb::modulo(
                ((((v_l2868_timer.clone()).get(0.0)) + (v_l2868_p1)) - (v_l2868_p2)),
                1.0,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2868_timer.clone();
            let key = 1.0;
            let val = v_l2868_interval;
            buf.set(key, val)
        });
        f64::NAN
    }
}
