// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/bCopiZS6v878jERyS
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ccd28d22be823b6e8af285c592b900364c5f69b9975fb2ea108d2ee486b45d9a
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
    id: "pixelblaze:ccd28d22be823b6e8af285c592b900364c5f69b9975fb2ea108d2ee486b45d9a",
    name: "tixy",
    source: "Pixelblaze",
    sha256: Some("ccd28d22be823b6e8af285c592b900364c5f69b9975fb2ea108d2ee486b45d9a"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Mono Or Color", "number", 0, 100, 50),
        Parameter::new("pb1", "Color Shift", "number", 0, 100, 50),
        Parameter::new("pb2", "Speed Shift", "number", 0, 100, 50),
        Parameter::new("pb3", "Bright Shift", "number", 0, 100, 50),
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
    v_BrightShift: f64,
    v_ColorShift: f64,
    v_MonoOrColor: f64,
    v_Negative: f64,
    v_Positive: f64,
    v_SpeedShift: f64,
    v_a: f64,
    v_ar: Buffer,
    v_h: f64,
    v_pattern: f64,
    v_result: f64,
    v_t1: f64,
    v_tixy: Buffer,
    v_track: f64,
    v_v: f64,
    v_x: f64,
    v_y: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_BrightShift = f64::NAN;
        self.v_ColorShift = f64::NAN;
        self.v_MonoOrColor = f64::NAN;
        self.v_Negative = f64::NAN;
        self.v_Positive = f64::NAN;
        self.v_SpeedShift = f64::NAN;
        self.v_a = f64::NAN;
        self.v_h = f64::NAN;
        self.v_pattern = f64::NAN;
        self.v_result = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_track = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_t1 = 0.0;
        self.v_track = 0.0;
        self.v_a = 0.0;
        self.v_ar = Buffer::zeros(8.0);
        self.v_pattern = 15.0;
        self.v_Positive = 1.0;
        self.v_Negative = 0.5;
        self.v_MonoOrColor = 0.0;
        self.v_ColorShift = 0.0;
        self.v_SpeedShift = 0.0;
        self.v_BrightShift = 0.0;
        self.v_tixy = Buffer::zeros(100.0);
        let _ = (self.v_tixy.clone()).set(0.0, 0.0);
        let _ = (self.v_tixy.clone()).set(1.0, 1.0);
        let _ = (self.v_tixy.clone()).set(2.0, 2.0);
        let _ = (self.v_tixy.clone()).set(3.0, 3.0);
        let _ = (self.v_tixy.clone()).set(4.0, 4.0);
        let _ = (self.v_tixy.clone()).set(5.0, 5.0);
        let _ = (self.v_tixy.clone()).set(6.0, 6.0);
        let _ = (self.v_tixy.clone()).set(7.0, 7.0);
        let _ = (self.v_tixy.clone()).set(8.0, 8.0);
        let _ = (self.v_tixy.clone()).set(9.0, 9.0);
        let _ = (self.v_tixy.clone()).set(10.0, 10.0);
        let _ = (self.v_tixy.clone()).set(11.0, 11.0);
        let _ = (self.v_tixy.clone()).set(12.0, 12.0);
        let _ = (self.v_tixy.clone()).set(13.0, 13.0);
        let _ = (self.v_tixy.clone()).set(14.0, 14.0);
        let _ = (self.v_tixy.clone()).set(15.0, 15.0);
        let _ = (self.v_tixy.clone()).set(16.0, 16.0);
        let _ = (self.v_tixy.clone()).set(17.0, 17.0);
        let _ = (self.v_tixy.clone()).set(18.0, 18.0);
        let _ = (self.v_tixy.clone()).set(19.0, 19.0);
        let _ = (self.v_tixy.clone()).set(20.0, 20.0);
        let _ = (self.v_tixy.clone()).set(21.0, 21.0);
        let _ = (self.v_tixy.clone()).set(22.0, 22.0);
        let _ = (self.v_tixy.clone()).set(23.0, 23.0);
        let _ = (self.v_tixy.clone()).set(24.0, 24.0);
        let _ = (self.v_tixy.clone()).set(25.0, 25.0);
        let _ = (self.v_tixy.clone()).set(26.0, 26.0);
        let _ = (self.v_tixy.clone()).set(27.0, 27.0);
        let _ = (self.v_tixy.clone()).set(28.0, 28.0);
        let _ = (self.v_tixy.clone()).set(29.0, 29.0);
        let _ = (self.v_tixy.clone()).set(30.0, 30.0);
        let _ = (self.v_tixy.clone()).set(31.0, 31.0);
        let _ = (self.v_tixy.clone()).set(32.0, 32.0);
        let _ = (self.v_tixy.clone()).set(33.0, 33.0);
        let _ = (self.v_tixy.clone()).set(34.0, 34.0);
        let _ = (self.v_tixy.clone()).set(35.0, 35.0);
        let _ = (self.v_tixy.clone()).set(36.0, 36.0);
        let _ = (self.v_tixy.clone()).set(37.0, 37.0);
        let _ = (self.v_tixy.clone()).set(38.0, 38.0);
        let _ = (self.v_tixy.clone()).set(39.0, 39.0);
        let _ = (self.v_tixy.clone()).set(40.0, 40.0);
        let _ = (self.v_tixy.clone()).set(41.0, 41.0);
        let _ = (self.v_tixy.clone()).set(42.0, 42.0);
        let _ = (self.v_tixy.clone()).set(43.0, 43.0);
        let _ = (self.v_tixy.clone()).set(44.0, 44.0);
        let _ = (self.v_tixy.clone()).set(45.0, 45.0);
        let _ = (self.v_tixy.clone()).set(46.0, 46.0);
        let _ = (self.v_tixy.clone()).set(47.0, 47.0);
        let _ = (self.v_tixy.clone()).set(48.0, 48.0);
        let _ = (self.v_tixy.clone()).set(49.0, 49.0);
        let _ = (self.v_tixy.clone()).set(50.0, 50.0);
        let _ = (self.v_tixy.clone()).set(51.0, 51.0);
        let _ = (self.v_tixy.clone()).set(52.0, 52.0);
        let _ = (self.v_tixy.clone()).set(53.0, 53.0);
        let _ = (self.v_tixy.clone()).set(54.0, 54.0);
        let _ = (self.v_tixy.clone()).set(55.0, 55.0);
        let _ = (self.v_tixy.clone()).set(56.0, 56.0);
        let _ = (self.v_tixy.clone()).set(57.0, 57.0);
        let _ = (self.v_tixy.clone()).set(58.0, 58.0);
        let _ = (self.v_tixy.clone()).set(59.0, 59.0);
        let _ = (self.v_tixy.clone()).set(60.0, 60.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderMonoOrColor(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderColorShift(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSpeedShift(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderBrightShift(arg_0)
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
    fn f_arctan2(&mut self, mut v_l681_y: f64, mut v_l681_x: f64) -> f64 {
        if pb::truth((if (v_l681_x) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::atan(((v_l681_y) / (v_l681_x)));
        }
        if pb::truth((if (v_l681_y) > (0.0) { 1.0 } else { 0.0 })) {
            return (((PI) / (2.0)) - (f64::atan(((v_l681_x) / (v_l681_y)))));
        }
        if pb::truth((if (v_l681_y) < (0.0) { 1.0 } else { 0.0 })) {
            return (((-(PI)) / (2.0)) - (f64::atan(((v_l681_x) / (v_l681_y)))));
        }
        if pb::truth((if (v_l681_x) < (0.0) { 1.0 } else { 0.0 })) {
            return ((PI) + (f64::atan(((v_l681_y) / (v_l681_x)))));
        }
        return 1.0;
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l6776_delta: f64) -> f64 {
        self.v_t1 = ((self.v_t1) + ((v_l6776_delta) / (((625.0) * (self.v_SpeedShift)) * (5.0))));
        if pb::truth((if (self.v_t1) > (3.0) { 1.0 } else { 0.0 })) {
            self.v_t1 = 0.0;
            let _ = ({
                let old = self.v_pattern;
                self.v_pattern += 1.0;
                old
            });
        }
        f64::NAN
    }
    fn f_callback_1190(
        &mut self,
        mut v_l1010_t: f64,
        mut v_l1010_i: f64,
        mut v_l1010_x: f64,
        mut v_l1010_y: f64,
    ) -> f64 {
        return (if (self.pb.random(1.0)) < (0.1) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_callback_1321(
        &mut self,
        mut v_l1117_t: f64,
        mut v_l1117_i: f64,
        mut v_l1117_x: f64,
        mut v_l1117_y: f64,
    ) -> f64 {
        return self.pb.random(1.0);
        f64::NAN
    }
    fn f_callback_1440(
        &mut self,
        mut v_l1212_t: f64,
        mut v_l1212_i: f64,
        mut v_l1212_x: f64,
        mut v_l1212_y: f64,
    ) -> f64 {
        return f64::sin(v_l1212_t);
        f64::NAN
    }
    fn f_callback_1552(
        &mut self,
        mut v_l1294_t: f64,
        mut v_l1294_i: f64,
        mut v_l1294_x: f64,
        mut v_l1294_y: f64,
    ) -> f64 {
        return ((v_l1294_i) / (256.0));
        f64::NAN
    }
    fn f_callback_1671(
        &mut self,
        mut v_l1383_t: f64,
        mut v_l1383_i: f64,
        mut v_l1383_x: f64,
        mut v_l1383_y: f64,
    ) -> f64 {
        return ((v_l1383_x) / (16.0));
        f64::NAN
    }
    fn f_callback_1783(
        &mut self,
        mut v_l1465_t: f64,
        mut v_l1465_i: f64,
        mut v_l1465_x: f64,
        mut v_l1465_y: f64,
    ) -> f64 {
        return ((v_l1465_y) / (16.0));
        f64::NAN
    }
    fn f_callback_1891(
        &mut self,
        mut v_l1543_t: f64,
        mut v_l1543_i: f64,
        mut v_l1543_x: f64,
        mut v_l1543_y: f64,
    ) -> f64 {
        return ((v_l1543_y) - (7.5));
        f64::NAN
    }
    fn f_callback_2026(
        &mut self,
        mut v_l1648_t: f64,
        mut v_l1648_i: f64,
        mut v_l1648_x: f64,
        mut v_l1648_y: f64,
    ) -> f64 {
        return ((v_l1648_y) - (v_l1648_t));
        f64::NAN
    }
    fn f_callback_2137(
        &mut self,
        mut v_l1723_t: f64,
        mut v_l1723_i: f64,
        mut v_l1723_x: f64,
        mut v_l1723_y: f64,
    ) -> f64 {
        return ((v_l1723_y) - ((v_l1723_t) * (4.0)));
        f64::NAN
    }
    fn f_callback_2283(
        &mut self,
        mut v_l1833_t: f64,
        mut v_l1833_i: f64,
        mut v_l1833_x: f64,
        mut v_l1833_y: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_ar.clone();
            let key = 0.0;
            let val = (-(1.0));
            buf.set(key, val)
        });
        let _ = (self.v_ar.clone()).set(1.0, 0.0);
        let _ = (self.v_ar.clone()).set(2.0, 1.0);
        return (self.v_ar.clone()).get(((v_l1833_i) % (3.0)));
        f64::NAN
    }
    fn f_callback_2526(
        &mut self,
        mut v_l2046_t: f64,
        mut v_l2046_i: f64,
        mut v_l2046_x: f64,
        mut v_l2046_y: f64,
    ) -> f64 {
        return ((v_l2046_y) - (v_l2046_x));
        f64::NAN
    }
    fn f_callback_2623(
        &mut self,
        mut v_l2107_t: f64,
        mut v_l2107_i: f64,
        mut v_l2107_x: f64,
        mut v_l2107_y: f64,
    ) -> f64 {
        return ({
            let __lhs = (if (v_l2107_y) > (v_l2107_x) { 1.0 } else { 0.0 });
            if pb::truth(__lhs) {
                (if ((14.0) - (v_l2107_x)) < (v_l2107_y) {
                    1.0
                } else {
                    0.0
                })
            } else {
                __lhs
            }
        });
        f64::NAN
    }
    fn f_callback_2749(
        &mut self,
        mut v_l2185_t: f64,
        mut v_l2185_i: f64,
        mut v_l2185_x: f64,
        mut v_l2185_y: f64,
    ) -> f64 {
        return (((v_l2185_i) % (4.0)) - ((v_l2185_y) % (4.0)));
        f64::NAN
    }
    fn f_callback_2842(
        &mut self,
        mut v_l2242_t: f64,
        mut v_l2242_i: f64,
        mut v_l2242_x: f64,
        mut v_l2242_y: f64,
    ) -> f64 {
        return ({
            let __lhs = ((v_l2242_x) % (4.0));
            if pb::truth(__lhs) {
                ((v_l2242_y) % (4.0))
            } else {
                __lhs
            }
        });
        f64::NAN
    }
    fn f_callback_2933(
        &mut self,
        mut v_l2297_t: f64,
        mut v_l2297_i: f64,
        mut v_l2297_x: f64,
        mut v_l2297_y: f64,
    ) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(f64::from(
                    pb::int((if (v_l2297_x) > (3.0) { 1.0 } else { 0.0 }))
                        & pb::int((if (v_l2297_y) > (3.0) { 1.0 } else { 0.0 })),
                )) & pb::int((if (v_l2297_x) < (12.0) { 1.0 } else { 0.0 })),
            )) & pb::int((if (v_l2297_y) < (12.0) { 1.0 } else { 0.0 })),
        );
        f64::NAN
    }
    fn f_callback_3051(
        &mut self,
        mut v_l2367_t: f64,
        mut v_l2367_i: f64,
        mut v_l2367_x: f64,
        mut v_l2367_y: f64,
    ) -> f64 {
        return f64::floor((((v_l2367_y) - (6.0)) * ((v_l2367_x) - (6.0))));
        f64::NAN
    }
    fn f_callback_3162(
        &mut self,
        mut v_l2442_t: f64,
        mut v_l2442_i: f64,
        mut v_l2442_x: f64,
        mut v_l2442_y: f64,
    ) -> f64 {
        return f64::sin(f64::from(pb::int(v_l2442_i) ^ pb::int(2.0)));
        f64::NAN
    }
    fn f_callback_3292(
        &mut self,
        mut v_l2542_t: f64,
        mut v_l2542_i: f64,
        mut v_l2542_x: f64,
        mut v_l2542_y: f64,
    ) -> f64 {
        return f64::sin(
            ((v_l2542_t)
                - (f64::sqrt(f64::from(
                    pb::int(f64::from(
                        pb::int(((v_l2542_x) - (7.5))) ^ pb::int(((2.0) + ((v_l2542_y) - (6.0)))),
                    )) ^ pb::int(2.0),
                )))),
        );
        f64::NAN
    }
    fn f_callback_3420(
        &mut self,
        mut v_l2628_t: f64,
        mut v_l2628_i: f64,
        mut v_l2628_x: f64,
        mut v_l2628_y: f64,
    ) -> f64 {
        return f64::sin((((v_l2628_y) / (8.0)) + (v_l2628_t)));
        f64::NAN
    }
    fn f_callback_3521(
        &mut self,
        mut v_l2693_t: f64,
        mut v_l2693_i: f64,
        mut v_l2693_x: f64,
        mut v_l2693_y: f64,
    ) -> f64 {
        return (-(f64::from(
            pb::int(f64::from(
                pb::int(f64::from(
                    pb::int((if (v_l2693_x) > (v_l2693_t) { 1.0 } else { 0.0 }))
                        & pb::int((if (v_l2693_y) > (v_l2693_t) { 1.0 } else { 0.0 })),
                )) & pb::int(
                    (if (v_l2693_x) < ((15.0) - (v_l2693_t)) {
                        1.0
                    } else {
                        0.0
                    }),
                ),
            )) & pb::int(
                (if (v_l2693_y) < ((15.0) - (v_l2693_t)) {
                    1.0
                } else {
                    0.0
                }),
            ),
        )));
        f64::NAN
    }
    fn f_callback_3679(
        &mut self,
        mut v_l2779_t: f64,
        mut v_l2779_i: f64,
        mut v_l2779_x: f64,
        mut v_l2779_y: f64,
    ) -> f64 {
        return ((f64::from(pb::int(((v_l2779_y) - ((4.0) * (v_l2779_t)))) | pb::int(0.0)))
            * (f64::from(pb::int((((v_l2779_x) - (2.0)) - (v_l2779_t))) | pb::int(0.0))));
        f64::NAN
    }
    fn f_callback_3801(
        &mut self,
        mut v_l2853_t: f64,
        mut v_l2853_i: f64,
        mut v_l2853_x: f64,
        mut v_l2853_y: f64,
    ) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(f64::from(
                    pb::int(((4.0) * (v_l2853_t))) & pb::int(v_l2853_i),
                )) & pb::int(v_l2853_x),
            )) & pb::int(v_l2853_y),
        );
        f64::NAN
    }
    fn f_callback_3915(
        &mut self,
        mut v_l2919_t: f64,
        mut v_l2919_i: f64,
        mut v_l2919_x: f64,
        mut v_l2919_y: f64,
    ) -> f64 {
        return ({
            let __lhs = f64::from(
                pb::int(((v_l2919_t) * (10.0)))
                    & pb::int(f64::from(
                        pb::int(1.0).wrapping_shl(pb::int(v_l2919_x) as u32),
                    )),
            );
            if pb::truth(__lhs) {
                (if (v_l2919_y) == (8.0) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        });
        f64::NAN
    }
    fn f_callback_4033(
        &mut self,
        mut v_l2995_t: f64,
        mut v_l2995_i: f64,
        mut v_l2995_x: f64,
        mut v_l2995_y: f64,
    ) -> f64 {
        return (((self.pb.random(1.0)) * (2.0)) - (1.0));
        f64::NAN
    }
    fn f_callback_4127(
        &mut self,
        mut v_l3065_t: f64,
        mut v_l3065_i: f64,
        mut v_l3065_x: f64,
        mut v_l3065_y: f64,
    ) -> f64 {
        return f64::cos((((v_l3065_t) + (v_l3065_i)) + ((v_l3065_x) * (v_l3065_y))));
        f64::NAN
    }
    fn f_callback_4255(
        &mut self,
        mut v_l3145_t: f64,
        mut v_l3145_i: f64,
        mut v_l3145_x: f64,
        mut v_l3145_y: f64,
    ) -> f64 {
        return ((((f64::sin(((v_l3145_x) / (2.0)))) - (f64::sin(((v_l3145_x) - (v_l3145_t)))))
            - (v_l3145_y))
            + (6.0));
        f64::NAN
    }
    fn f_callback_4374(
        &mut self,
        mut v_l3216_t: f64,
        mut v_l3216_i: f64,
        mut v_l3216_x: f64,
        mut v_l3216_y: f64,
    ) -> f64 {
        return ((((v_l3216_x) - (8.0)) * ((v_l3216_y) - (8.0)))
            - ((f64::sin(((v_l3216_t) / (2.0)))) * (64.0)));
        f64::NAN
    }
    fn f_callback_4505(
        &mut self,
        mut v_l3305_t: f64,
        mut v_l3305_i: f64,
        mut v_l3305_x: f64,
        mut v_l3305_y: f64,
    ) -> f64 {
        return ((-(0.4))
            / (({
                let arg_0: f64 = ((v_l3305_x) - ((v_l3305_t) % (10.0)));
                let arg_1: f64 = ((v_l3305_y) - ((v_l3305_t) % (8.0)));
                self.f_hypot(arg_0, arg_1)
            }) - (((v_l3305_t) % (2.0)) * (9.0))));
        f64::NAN
    }
    fn f_callback_4664(
        &mut self,
        mut v_l3410_t: f64,
        mut v_l3410_i: f64,
        mut v_l3410_x: f64,
        mut v_l3410_y: f64,
    ) -> f64 {
        return f64::sin(
            ((v_l3410_t)
                - (f64::sqrt((((v_l3410_x) * (v_l3410_x)) + ((v_l3410_y) * (v_l3410_y)))))),
        );
        f64::NAN
    }
    fn f_callback_4799(
        &mut self,
        mut v_l3491_t: f64,
        mut v_l3491_i: f64,
        mut v_l3491_x: f64,
        mut v_l3491_y: f64,
    ) -> f64 {
        return (((f64::from(
            pb::int(f64::from(
                pb::int(((((v_l3491_x) - (8.0)) / (v_l3491_y)) + (v_l3491_t))) & pb::int(1.0),
            )) ^ pb::int(f64::from(
                pb::int((((1.0) / (v_l3491_y)) * (8.0))) & pb::int(1.0),
            )),
        )) * (v_l3491_y))
            / (5.0));
        f64::NAN
    }
    fn f_callback_4959(
        &mut self,
        mut v_l3597_t: f64,
        mut v_l3597_i: f64,
        mut v_l3597_x: f64,
        mut v_l3597_y: f64,
    ) -> f64 {
        return (((((v_l3597_y) - ((v_l3597_t) * (3.0))) + (9.0))
            + ((3.0) * (f64::cos((((v_l3597_x) * (3.0)) - (v_l3597_t))))))
            - ((5.0) * (f64::sin(((v_l3597_x) * (7.0))))));
        f64::NAN
    }
    fn f_callback_5112(
        &mut self,
        mut v_l3696_t: f64,
        mut v_l3696_i: f64,
        mut v_l3696_x: f64,
        mut v_l3696_y: f64,
    ) -> f64 {
        let _ = (self.v_ar.clone()).set(0.0, 5463.0);
        let _ = (self.v_ar.clone()).set(1.0, 2194.0);
        let _ = (self.v_ar.clone()).set(2.0, 2386.0);
        return f64::from(
            pb::int((self.v_ar.clone()).get(f64::floor(f64::from(
                pb::int(((v_l3696_y) + ((v_l3696_t) * (9.0)))) & pb::int(7.0),
            )))) & pb::int(f64::from(
                pb::int(1.0).wrapping_shl(pb::int(((v_l3696_x) - (1.0))) as u32),
            )),
        );
        f64::NAN
    }
    fn f_callback_5285(
        &mut self,
        mut v_l3827_t: f64,
        mut v_l3827_i: f64,
        mut v_l3827_x: f64,
        mut v_l3827_y: f64,
    ) -> f64 {
        return (if pb::truth(f64::from(
            pb::int((if (v_l3827_x) > (6.0) { 1.0 } else { 0.0 }))
                | pb::int((if (v_l3827_y) > (5.0) { 1.0 } else { 0.0 })),
        )) {
            ({
                let __lhs = (if (v_l3827_y) < (12.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    f64::sin((((v_l3827_y) + (v_l3827_t)) + ((v_l3827_i) * (6.0))))
                } else {
                    __lhs
                }
            })
        } else {
            0.3
        });
        f64::NAN
    }
    fn f_callback_5419(
        &mut self,
        mut v_l3901_t: f64,
        mut v_l3901_i: f64,
        mut v_l3901_x: f64,
        mut v_l3901_y: f64,
    ) -> f64 {
        self.v_a = max(((v_l3901_x) - (8.0)), ((v_l3901_y) - (8.0)));
        self.v_a = max(self.v_a, ((7.0) - (v_l3901_x)));
        self.v_a = max(self.v_a, ((7.0) - (v_l3901_y)));
        return f64::tan((((-(v_l3901_y)) / (self.v_a)) - ((v_l3901_t) / (4.0))));
        f64::NAN
    }
    fn f_callback_5587(
        &mut self,
        mut v_l4009_t: f64,
        mut v_l4009_i: f64,
        mut v_l4009_x: f64,
        mut v_l4009_y: f64,
    ) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l4009_x) & pb::int((if (v_l4009_y) < (9.0) { 1.0 } else { 0.0 })),
            )) & pb::int(
                (if (v_l4009_y)
                    > (((4.0) + (f64::sin((((8.0) * (v_l4009_t)) + ((v_l4009_x) * (v_l4009_x))))))
                        + ((v_l4009_x) / (4.0)))
                {
                    1.0
                } else {
                    0.0
                }),
            ),
        );
        f64::NAN
    }
    fn f_callback_5770(
        &mut self,
        mut v_l4126_t: f64,
        mut v_l4126_i: f64,
        mut v_l4126_x: f64,
        mut v_l4126_y: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_ar.clone();
            let key = 0.0;
            let val = (-(1.0));
            buf.set(key, val)
        });
        let _ = (self.v_ar.clone()).set(1.0, 0.0);
        let _ = (self.v_ar.clone()).set(2.0, 1.0);
        return (self.v_ar.clone()).get((((v_l4126_i) + (v_l4126_t)) % (3.0)));
        f64::NAN
    }
    fn f_callback_5883(
        &mut self,
        mut v_l4203_t: f64,
        mut v_l4203_i: f64,
        mut v_l4203_x: f64,
        mut v_l4203_y: f64,
    ) -> f64 {
        let _ = (self.v_ar.clone()).set(0.0, 1.0);
        let _ = (self.v_ar.clone()).set(1.0, 0.5);
        let _ = (self.v_ar.clone()).set(2.0, 0.0);
        let _ = ({
            let buf = self.v_ar.clone();
            let key = 3.0;
            let val = (-(0.5));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_ar.clone();
            let key = 4.0;
            let val = (-(1.0));
            buf.set(key, val)
        });
        return (self.v_ar.clone())
            .get(((f64::floor(((((v_l4203_t) * (10.0)) + (v_l4203_i)) + (0.5)))) % (5.0)));
        f64::NAN
    }
    fn f_callback_6061(
        &mut self,
        mut v_l4345_t: f64,
        mut v_l4345_i: f64,
        mut v_l4345_x: f64,
        mut v_l4345_y: f64,
    ) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(f64::from(
                    pb::int((if (v_l4345_x) == (0.0) { 1.0 } else { 0.0 }))
                        | pb::int((if (v_l4345_x) == (15.0) { 1.0 } else { 0.0 })),
                )) | pb::int((if (v_l4345_y) == (0.0) { 1.0 } else { 0.0 })),
            )) | pb::int((if (v_l4345_y) == (15.0) { 1.0 } else { 0.0 })),
        );
        f64::NAN
    }
    fn f_callback_6182(
        &mut self,
        mut v_l4418_t: f64,
        mut v_l4418_i: f64,
        mut v_l4418_x: f64,
        mut v_l4418_y: f64,
    ) -> f64 {
        return ({
            let __lhs = (if (v_l4418_y) == (v_l4418_x) { 1.0 } else { 0.0 });
            if !pb::truth(__lhs) {
                (-(if ((15.0) - (v_l4418_x)) == (v_l4418_y) {
                    1.0
                } else {
                    0.0
                }))
            } else {
                __lhs
            }
        });
        f64::NAN
    }
    fn f_callback_6326(
        &mut self,
        mut v_l4514_t: f64,
        mut v_l4514_i: f64,
        mut v_l4514_x: f64,
        mut v_l4514_y: f64,
    ) -> f64 {
        return ((((f64::sin(v_l4514_x))
            - (f64::sin((((v_l4514_x) / (2.0)) - ((2.0) * (v_l4514_t))))))
            - ((v_l4514_y) / (1.2)))
            + (6.0));
        f64::NAN
    }
    fn f_callback_6447(
        &mut self,
        mut v_l4587_t: f64,
        mut v_l4587_i: f64,
        mut v_l4587_x: f64,
        mut v_l4587_y: f64,
    ) -> f64 {
        return f64::sin(((v_l4587_t) * ((v_l4587_i) / (128.0))));
        f64::NAN
    }
    fn f_callback_6547(
        &mut self,
        mut v_l4651_t: f64,
        mut v_l4651_i: f64,
        mut v_l4651_x: f64,
        mut v_l4651_y: f64,
    ) -> f64 {
        return ((((v_l4651_x) - (v_l4651_y)) / (24.0)) - (f64::sin(v_l4651_t)));
        f64::NAN
    }
    fn f_callback_6655(
        &mut self,
        mut v_l4717_t: f64,
        mut v_l4717_i: f64,
        mut v_l4717_x: f64,
        mut v_l4717_y: f64,
    ) -> f64 {
        return (((f64::sin((((v_l4717_y) / (8.0)) + (v_l4717_t)))) + ((v_l4717_x) / (16.0)))
            - (0.5));
        f64::NAN
    }
    fn f_callback_6878(
        &mut self,
        mut v_l4898_t: f64,
        mut v_l4898_i: f64,
        mut v_l4898_x: f64,
        mut v_l4898_y: f64,
    ) -> f64 {
        return f64::sin((((v_l4898_i) / (5.0)) + (v_l4898_t)));
        f64::NAN
    }
    fn f_callback_6978(
        &mut self,
        mut v_l4962_t: f64,
        mut v_l4962_i: f64,
        mut v_l4962_x: f64,
        mut v_l4962_y: f64,
    ) -> f64 {
        return f64::sin(((((f64::cos(v_l4962_x)) * (v_l4962_y)) / (8.0)) + (v_l4962_t)));
        f64::NAN
    }
    fn f_callback_7097(
        &mut self,
        mut v_l5039_t: f64,
        mut v_l5039_i: f64,
        mut v_l5039_x: f64,
        mut v_l5039_y: f64,
    ) -> f64 {
        return f64::sin(
            (((3.0)
                * ({
                    let arg_0: f64 = ((v_l5039_y) - (7.5));
                    let arg_1: f64 = ((v_l5039_x) - (7.5));
                    self.f_arctan2(arg_0, arg_1)
                }))
                + (v_l5039_t)),
        );
        f64::NAN
    }
    fn f_callback_7263(
        &mut self,
        mut v_l5163_t: f64,
        mut v_l5163_i: f64,
        mut v_l5163_x: f64,
        mut v_l5163_y: f64,
    ) -> f64 {
        return f64::sin(
            (((2.0) * (f64::atan((((v_l5163_y) - (7.5)) / ((v_l5163_x) - (7.5))))))
                + ((5.0) * (v_l5163_t))),
        );
        f64::NAN
    }
    fn f_callback_7386(
        &mut self,
        mut v_l5244_t: f64,
        mut v_l5244_i: f64,
        mut v_l5244_x: f64,
        mut v_l5244_y: f64,
    ) -> f64 {
        return f64::sin(
            (((3.0)
                * ({
                    let arg_0: f64 = (((v_l5244_y) - (7.5)) + ((f64::sin(v_l5244_t)) * (5.0)));
                    let arg_1: f64 =
                        (((v_l5244_x) - (7.5)) + ((f64::sin(((v_l5244_t) / (2.0)))) * (5.0)));
                    self.f_arctan2(arg_0, arg_1)
                }))
                + ((v_l5244_t) * (5.0))),
        );
        f64::NAN
    }
    fn f_callback_7620(
        &mut self,
        mut v_l5424_t: f64,
        mut v_l5424_i: f64,
        mut v_l5424_x: f64,
        mut v_l5424_y: f64,
    ) -> f64 {
        return f64::sin(((((0.2) * (v_l5424_i)) % (7.0)) + (v_l5424_t)));
        f64::NAN
    }
    fn f_callback_7729(
        &mut self,
        mut v_l5497_t: f64,
        mut v_l5497_i: f64,
        mut v_l5497_x: f64,
        mut v_l5497_y: f64,
    ) -> f64 {
        return f64::sin(
            ((((0.3) * (v_l5497_y)) + (v_l5497_t))
                + ((4.0)
                    * (f64::sin(((((0.2) * (v_l5497_x)) - ((0.3) * (v_l5497_y))) - (v_l5497_t)))))),
        );
        f64::NAN
    }
    fn f_callback_7881(
        &mut self,
        mut v_l5595_t: f64,
        mut v_l5595_i: f64,
        mut v_l5595_x: f64,
        mut v_l5595_y: f64,
    ) -> f64 {
        return f64::sin(
            ((-(v_l5595_t))
                - (f64::sqrt(f64::from(
                    pb::int((((6.0) * (v_l5595_y)) - ((v_l5595_x) - (7.5)))) ^ pb::int(2.0),
                )))),
        );
        f64::NAN
    }
    fn f_callback_8014(
        &mut self,
        mut v_l5686_t: f64,
        mut v_l5686_i: f64,
        mut v_l5686_x: f64,
        mut v_l5686_y: f64,
    ) -> f64 {
        return ((f64::cos(((v_l5686_x) / (v_l5686_t)))) - (f64::cos(((v_l5686_y) / (v_l5686_t)))));
        f64::NAN
    }
    fn f_callback_8134(
        &mut self,
        mut v_l5758_t: f64,
        mut v_l5758_i: f64,
        mut v_l5758_x: f64,
        mut v_l5758_y: f64,
    ) -> f64 {
        return ((f64::atan(((v_l5758_x) - ((v_l5758_t) * (f64::sin(((v_l5758_t) / (7.5))))))))
            + (f64::sin(((v_l5758_y) / (2.0)))));
        f64::NAN
    }
    fn f_callback_8265(
        &mut self,
        mut v_l5841_t: f64,
        mut v_l5841_i: f64,
        mut v_l5841_x: f64,
        mut v_l5841_y: f64,
    ) -> f64 {
        return (if pb::truth(
            (if (f64::abs(((7.0) - (v_l5841_x)))) < (4.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            f64::cos(((v_l5841_t) + ((((v_l5841_x) + (v_l5841_y)) * (PI)) / (8.0))))
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_callback_8444(
        &mut self,
        mut v_l5972_t: f64,
        mut v_l5972_i: f64,
        mut v_l5972_x: f64,
        mut v_l5972_y: f64,
    ) -> f64 {
        return ((1.0)
            - (({
                let arg_0: f64 = (((f64::sin(v_l5972_t)) * (9.0)) - (v_l5972_x));
                let arg_1: f64 = (((f64::cos(v_l5972_t)) * (9.0)) - (v_l5972_y));
                self.f_hypot(arg_0, arg_1)
            }) / (9.0)));
        f64::NAN
    }
    fn f_callback_8679(
        &mut self,
        mut v_l6159_t: f64,
        mut v_l6159_i: f64,
        mut v_l6159_x: f64,
        mut v_l6159_y: f64,
    ) -> f64 {
        return ((f64::from(
            pb::int(
                (if ({
                    let arg_0: f64 = ({
                        v_l6159_x = ((v_l6159_x) - ((v_l6159_t) * (5.0)));
                        v_l6159_x
                    });
                    let arg_1: f64 = ({
                        v_l6159_y = ((v_l6159_y) - (8.0));
                        v_l6159_y
                    });
                    self.f_hypot(arg_0, arg_1)
                }) < (6.0)
                {
                    1.0
                } else {
                    0.0
                }),
            ) & pb::int(f64::from(
                pb::int((if (v_l6159_x) < (v_l6159_y) { 1.0 } else { 0.0 }))
                    | pb::int(
                        (if (v_l6159_y) < (-(v_l6159_x)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ),
            )),
        )) * (1.2));
        f64::NAN
    }
    fn f_callback_8926(
        &mut self,
        mut v_l6340_t: f64,
        mut v_l6340_i: f64,
        mut v_l6340_x: f64,
        mut v_l6340_y: f64,
    ) -> f64 {
        return f64::from(
            pb::int(f64::from(pb::int(v_l6340_i) & pb::int(v_l6340_x)))
                & pb::int(((v_l6340_y) * (f64::sin(v_l6340_t)))),
        );
        f64::NAN
    }
    fn f_callback_9056(
        &mut self,
        mut v_l6422_t: f64,
        mut v_l6422_i: f64,
        mut v_l6422_x: f64,
        mut v_l6422_y: f64,
    ) -> f64 {
        return (if ((f64::abs(f64::sin(v_l6422_t))) * (32.0)) > ((v_l6422_x) + (v_l6422_y)) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_callback_9168(
        &mut self,
        mut v_l6492_t: f64,
        mut v_l6492_i: f64,
        mut v_l6492_x: f64,
        mut v_l6492_y: f64,
    ) -> f64 {
        return (if ((v_l6492_i) / (v_l6492_x)) == (f64::floor(v_l6492_t)) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_callback_9275(
        &mut self,
        mut v_l6557_t: f64,
        mut v_l6557_i: f64,
        mut v_l6557_x: f64,
        mut v_l6557_y: f64,
    ) -> f64 {
        return (if pb::truth(
            (if (v_l6557_x)
                > ((7.0) - ((f64::sin((((v_l6557_t) * (5.0)) + ((v_l6557_y) * (3.0))))) * (6.0)))
            {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.2
        });
        f64::NAN
    }
    fn f_callback_9450(
        &mut self,
        mut v_l6690_t: f64,
        mut v_l6690_i: f64,
        mut v_l6690_x: f64,
        mut v_l6690_y: f64,
    ) -> f64 {
        return (if (v_l6690_y)
            == (f64::from(!pb::int(f64::from(!pb::int(
                ((8.0) - ((7.0) * (f64::sin((((v_l6690_t) * (5.0)) + ((v_l6690_x) / (3.0))))))),
            ))))) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_hsvPickerNegativeColor(
        &mut self,
        mut v_l249_h: f64,
        mut v_l249_s: f64,
        mut v_l249_v: f64,
    ) -> f64 {
        self.v_Negative = v_l249_h;
        f64::NAN
    }
    fn f_hsvPickerPositiveColor(
        &mut self,
        mut v_l170_h: f64,
        mut v_l170_s: f64,
        mut v_l170_v: f64,
    ) -> f64 {
        self.v_Positive = v_l170_h;
        f64::NAN
    }
    fn f_hypot(&mut self, mut v_l631_x: f64, mut v_l631_y: f64) -> f64 {
        return f64::sqrt((((v_l631_x) * (v_l631_x)) + ((v_l631_y) * (v_l631_y))));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l6900_index: f64) -> f64 {
        self.v_x = f64::floor(((v_l6900_index) / (16.0)));
        self.v_y = ((v_l6900_index) - ((self.v_x) * (16.0)));
        self.v_v = (match ((self.v_tixy.clone()).get(1.0)) as usize {
            0 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1190(arg_0, arg_1, arg_2, arg_3)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1321(arg_0, arg_1, arg_2, arg_3)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1440(arg_0, arg_1, arg_2, arg_3)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1552(arg_0, arg_1, arg_2, arg_3)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1671(arg_0, arg_1, arg_2, arg_3)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1783(arg_0, arg_1, arg_2, arg_3)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1891(arg_0, arg_1, arg_2, arg_3)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2026(arg_0, arg_1, arg_2, arg_3)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2137(arg_0, arg_1, arg_2, arg_3)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2283(arg_0, arg_1, arg_2, arg_3)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2526(arg_0, arg_1, arg_2, arg_3)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2623(arg_0, arg_1, arg_2, arg_3)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2749(arg_0, arg_1, arg_2, arg_3)
                })
            }
            13 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2842(arg_0, arg_1, arg_2, arg_3)
                })
            }
            14 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2933(arg_0, arg_1, arg_2, arg_3)
                })
            }
            15 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3051(arg_0, arg_1, arg_2, arg_3)
                })
            }
            16 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3162(arg_0, arg_1, arg_2, arg_3)
                })
            }
            17 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3292(arg_0, arg_1, arg_2, arg_3)
                })
            }
            18 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3420(arg_0, arg_1, arg_2, arg_3)
                })
            }
            19 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3521(arg_0, arg_1, arg_2, arg_3)
                })
            }
            20 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3679(arg_0, arg_1, arg_2, arg_3)
                })
            }
            21 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3801(arg_0, arg_1, arg_2, arg_3)
                })
            }
            22 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3915(arg_0, arg_1, arg_2, arg_3)
                })
            }
            23 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4033(arg_0, arg_1, arg_2, arg_3)
                })
            }
            24 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4127(arg_0, arg_1, arg_2, arg_3)
                })
            }
            25 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4255(arg_0, arg_1, arg_2, arg_3)
                })
            }
            26 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4374(arg_0, arg_1, arg_2, arg_3)
                })
            }
            27 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4505(arg_0, arg_1, arg_2, arg_3)
                })
            }
            28 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4664(arg_0, arg_1, arg_2, arg_3)
                })
            }
            29 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4799(arg_0, arg_1, arg_2, arg_3)
                })
            }
            30 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4959(arg_0, arg_1, arg_2, arg_3)
                })
            }
            31 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5112(arg_0, arg_1, arg_2, arg_3)
                })
            }
            32 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5285(arg_0, arg_1, arg_2, arg_3)
                })
            }
            33 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5419(arg_0, arg_1, arg_2, arg_3)
                })
            }
            34 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5587(arg_0, arg_1, arg_2, arg_3)
                })
            }
            35 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5770(arg_0, arg_1, arg_2, arg_3)
                })
            }
            36 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5883(arg_0, arg_1, arg_2, arg_3)
                })
            }
            37 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6061(arg_0, arg_1, arg_2, arg_3)
                })
            }
            38 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6182(arg_0, arg_1, arg_2, arg_3)
                })
            }
            39 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6326(arg_0, arg_1, arg_2, arg_3)
                })
            }
            40 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6447(arg_0, arg_1, arg_2, arg_3)
                })
            }
            41 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6547(arg_0, arg_1, arg_2, arg_3)
                })
            }
            42 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6655(arg_0, arg_1, arg_2, arg_3)
                })
            }
            43 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6878(arg_0, arg_1, arg_2, arg_3)
                })
            }
            44 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6978(arg_0, arg_1, arg_2, arg_3)
                })
            }
            45 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7097(arg_0, arg_1, arg_2, arg_3)
                })
            }
            46 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7263(arg_0, arg_1, arg_2, arg_3)
                })
            }
            47 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7386(arg_0, arg_1, arg_2, arg_3)
                })
            }
            48 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7620(arg_0, arg_1, arg_2, arg_3)
                })
            }
            49 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7729(arg_0, arg_1, arg_2, arg_3)
                })
            }
            50 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7881(arg_0, arg_1, arg_2, arg_3)
                })
            }
            51 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8014(arg_0, arg_1, arg_2, arg_3)
                })
            }
            52 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8134(arg_0, arg_1, arg_2, arg_3)
                })
            }
            53 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8265(arg_0, arg_1, arg_2, arg_3)
                })
            }
            54 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8444(arg_0, arg_1, arg_2, arg_3)
                })
            }
            55 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8679(arg_0, arg_1, arg_2, arg_3)
                })
            }
            56 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8926(arg_0, arg_1, arg_2, arg_3)
                })
            }
            57 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9056(arg_0, arg_1, arg_2, arg_3)
                })
            }
            58 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9168(arg_0, arg_1, arg_2, arg_3)
                })
            }
            59 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9275(arg_0, arg_1, arg_2, arg_3)
                })
            }
            60 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l6900_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9450(arg_0, arg_1, arg_2, arg_3)
                })
            }
            _ => f64::NAN,
        });
        self.v_h = 0.0;
        if pb::truth((if (self.v_v) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_v = f64::abs(self.v_v);
            self.v_h = 0.0;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l7070_index: f64,
        mut v_l7070_xo: f64,
        mut v_l7070_yo: f64,
    ) -> f64 {
        self.v_x = f64::floor(((v_l7070_xo) * (16.0)));
        self.v_y = f64::floor(((v_l7070_yo) * (16.0)));
        self.v_result = (match ((self.v_tixy.clone()).get(self.v_pattern)) as usize {
            0 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1190(arg_0, arg_1, arg_2, arg_3)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1321(arg_0, arg_1, arg_2, arg_3)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1440(arg_0, arg_1, arg_2, arg_3)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1552(arg_0, arg_1, arg_2, arg_3)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1671(arg_0, arg_1, arg_2, arg_3)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1783(arg_0, arg_1, arg_2, arg_3)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_1891(arg_0, arg_1, arg_2, arg_3)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2026(arg_0, arg_1, arg_2, arg_3)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2137(arg_0, arg_1, arg_2, arg_3)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2283(arg_0, arg_1, arg_2, arg_3)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2526(arg_0, arg_1, arg_2, arg_3)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2623(arg_0, arg_1, arg_2, arg_3)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2749(arg_0, arg_1, arg_2, arg_3)
                })
            }
            13 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2842(arg_0, arg_1, arg_2, arg_3)
                })
            }
            14 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_2933(arg_0, arg_1, arg_2, arg_3)
                })
            }
            15 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3051(arg_0, arg_1, arg_2, arg_3)
                })
            }
            16 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3162(arg_0, arg_1, arg_2, arg_3)
                })
            }
            17 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3292(arg_0, arg_1, arg_2, arg_3)
                })
            }
            18 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3420(arg_0, arg_1, arg_2, arg_3)
                })
            }
            19 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3521(arg_0, arg_1, arg_2, arg_3)
                })
            }
            20 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3679(arg_0, arg_1, arg_2, arg_3)
                })
            }
            21 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3801(arg_0, arg_1, arg_2, arg_3)
                })
            }
            22 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_3915(arg_0, arg_1, arg_2, arg_3)
                })
            }
            23 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4033(arg_0, arg_1, arg_2, arg_3)
                })
            }
            24 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4127(arg_0, arg_1, arg_2, arg_3)
                })
            }
            25 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4255(arg_0, arg_1, arg_2, arg_3)
                })
            }
            26 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4374(arg_0, arg_1, arg_2, arg_3)
                })
            }
            27 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4505(arg_0, arg_1, arg_2, arg_3)
                })
            }
            28 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4664(arg_0, arg_1, arg_2, arg_3)
                })
            }
            29 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4799(arg_0, arg_1, arg_2, arg_3)
                })
            }
            30 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_4959(arg_0, arg_1, arg_2, arg_3)
                })
            }
            31 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5112(arg_0, arg_1, arg_2, arg_3)
                })
            }
            32 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5285(arg_0, arg_1, arg_2, arg_3)
                })
            }
            33 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5419(arg_0, arg_1, arg_2, arg_3)
                })
            }
            34 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5587(arg_0, arg_1, arg_2, arg_3)
                })
            }
            35 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5770(arg_0, arg_1, arg_2, arg_3)
                })
            }
            36 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_5883(arg_0, arg_1, arg_2, arg_3)
                })
            }
            37 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6061(arg_0, arg_1, arg_2, arg_3)
                })
            }
            38 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6182(arg_0, arg_1, arg_2, arg_3)
                })
            }
            39 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6326(arg_0, arg_1, arg_2, arg_3)
                })
            }
            40 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6447(arg_0, arg_1, arg_2, arg_3)
                })
            }
            41 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6547(arg_0, arg_1, arg_2, arg_3)
                })
            }
            42 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6655(arg_0, arg_1, arg_2, arg_3)
                })
            }
            43 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6878(arg_0, arg_1, arg_2, arg_3)
                })
            }
            44 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_6978(arg_0, arg_1, arg_2, arg_3)
                })
            }
            45 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7097(arg_0, arg_1, arg_2, arg_3)
                })
            }
            46 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7263(arg_0, arg_1, arg_2, arg_3)
                })
            }
            47 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7386(arg_0, arg_1, arg_2, arg_3)
                })
            }
            48 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7620(arg_0, arg_1, arg_2, arg_3)
                })
            }
            49 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7729(arg_0, arg_1, arg_2, arg_3)
                })
            }
            50 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_7881(arg_0, arg_1, arg_2, arg_3)
                })
            }
            51 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8014(arg_0, arg_1, arg_2, arg_3)
                })
            }
            52 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8134(arg_0, arg_1, arg_2, arg_3)
                })
            }
            53 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8265(arg_0, arg_1, arg_2, arg_3)
                })
            }
            54 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8444(arg_0, arg_1, arg_2, arg_3)
                })
            }
            55 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8679(arg_0, arg_1, arg_2, arg_3)
                })
            }
            56 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_8926(arg_0, arg_1, arg_2, arg_3)
                })
            }
            57 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9056(arg_0, arg_1, arg_2, arg_3)
                })
            }
            58 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9168(arg_0, arg_1, arg_2, arg_3)
                })
            }
            59 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9275(arg_0, arg_1, arg_2, arg_3)
                })
            }
            60 => {
                ({
                    let arg_0: f64 = self.v_t1;
                    let arg_1: f64 = v_l7070_index;
                    let arg_2: f64 = self.v_x;
                    let arg_3: f64 = self.v_y;
                    self.f_callback_9450(arg_0, arg_1, arg_2, arg_3)
                })
            }
            _ => f64::NAN,
        });
        if pb::truth(self.v_MonoOrColor) {
            self.v_h = ((self.v_result) * (self.v_ColorShift));
            self.v_v = ((f64::abs(self.v_result)) + (self.v_BrightShift));
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            self.v_v = self.v_result;
            self.v_h = self.v_Positive;
            if pb::truth((if (self.v_result) < (0.0) { 1.0 } else { 0.0 })) {
                self.v_v = ((f64::abs(self.v_v)) + (self.v_BrightShift));
                self.v_h = self.v_Negative;
            }
            let _ = ({
                let (__arg0, __arg1, __arg2) =
                    (self.v_h, 1.0, (((self.v_v) * (self.v_v)) * (self.v_v)));
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderBrightShift(&mut self, mut v_l571_q: f64) -> f64 {
        self.v_BrightShift = ((v_l571_q) - (0.5));
        f64::NAN
    }
    fn f_sliderColorShift(&mut self, mut v_l418_q: f64) -> f64 {
        self.v_ColorShift = ((v_l418_q) * (2.0));
        f64::NAN
    }
    fn f_sliderMonoOrColor(&mut self, mut v_l332_q: f64) -> f64 {
        self.v_MonoOrColor = f64::floor(((v_l332_q) + (0.5)));
        f64::NAN
    }
    fn f_sliderSpeedShift(&mut self, mut v_l496_q: f64) -> f64 {
        self.v_SpeedShift = v_l496_q;
        f64::NAN
    }
}
