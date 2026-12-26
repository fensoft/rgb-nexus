// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/7bqSEZdvPK42pCNyA
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 2b2443d47f90eb48e8a87e5fa6921dbc76937fff
// Source: https://github.com/zranger1/PixelblazePatterns/blob/2b2443d47f90eb48e8a87e5fa6921dbc76937fff/2D_and_3D/dire-spider-2d.js
// Source SHA-256: bf3f435c54173663065ab2f653c417eef37cfb1ff606a7c2f878968313022883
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
    id: "pixelblaze:bf3f435c54173663065ab2f653c417eef37cfb1ff606a7c2f878968313022883",
    name: "Dire Spider 2D",
    source: "Pixelblaze",
    sha256: Some("b442c5cf3dfb2c3821e8f7db460ed2e3b4201110da2d7184ce0da5d186b3f9c9"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Leg Width", "number", 0, 100, 50),
        Parameter::new("pb1", "Background Level", "number", 0, 100, 50),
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
    v_a: f64,
    v_aDensity: f64,
    v_abdomenDiameter: f64,
    v_backGroundLevel: f64,
    v_backgroundLevel: f64,
    v_baseHue: f64,
    v_crawlAngle: f64,
    v_crawlSpeed: f64,
    v_f: f64,
    v_h: f64,
    v_l1: Buffer,
    v_l2: Buffer,
    v_lastPos: f64,
    v_leg1: Buffer,
    v_leg2: Buffer,
    v_legAngle: f64,
    v_lineWidth: f64,
    v_livecount: f64,
    v_morphTime: f64,
    v_r: f64,
    v_r2: f64,
    v_rDensity: f64,
    v_rTime: f64,
    v_rf: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_timebase: f64,
    v_timer: f64,
    v_v: f64,
    v_webCrawl: f64,
    v_z: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a = f64::NAN;
        self.v_aDensity = f64::NAN;
        self.v_abdomenDiameter = f64::NAN;
        self.v_backGroundLevel = f64::NAN;
        self.v_backgroundLevel = f64::NAN;
        self.v_baseHue = f64::NAN;
        self.v_crawlAngle = f64::NAN;
        self.v_crawlSpeed = f64::NAN;
        self.v_f = f64::NAN;
        self.v_h = f64::NAN;
        self.v_lastPos = f64::NAN;
        self.v_legAngle = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_morphTime = f64::NAN;
        self.v_r = f64::NAN;
        self.v_r2 = f64::NAN;
        self.v_rDensity = f64::NAN;
        self.v_rTime = f64::NAN;
        self.v_rf = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_webCrawl = f64::NAN;
        self.v_z = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_lineWidth = 0.125;
        self.v_baseHue = 0.02;
        self.v_backGroundLevel = 0.012;
        self.v_abdomenDiameter = 0.125;
        self.v_webCrawl = 0.0;
        self.v_crawlAngle = 0.0;
        self.v_aDensity = 7.0;
        self.v_rDensity = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_aDensity, 255.0, 255.0);
            self.pb.set_perlin_wrap(__arg0, __arg1, __arg2);
            f64::NAN
        });
        self.v_leg1 = Buffer::from_vec(vec![0.55, 0.25, 0.475]);
        self.v_leg2 = Buffer::from_vec(vec![0.35, 0.85, 0.35]);
        self.v_l1 = Buffer::zeros(3.0);
        self.v_l2 = Buffer::zeros(3.0);
        self.v_timebase = 0.0;
        self.v_lastPos = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderLegWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderBackgroundLevel(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1804_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l1804_delta) / (1000.0))) % (3600.0));
        self.v_crawlSpeed = (((self.v_timebase) / (9.0)) % (1.0));
        self.v_morphTime = ((self.pb.time(7.0)) * (256.0));
        self.v_rTime = ((self.pb.time(3.0)) * (256.0));
        self.v_legAngle = ((0.1) * (f64::sin(((self.v_timebase) * (8.0)))));
        self.v_webCrawl = (((-(3.0)) * (self.v_crawlSpeed)) + (1.5));
        if pb::truth(
            (if (self.v_lastPos) < (self.v_webCrawl) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_crawlAngle = self.pb.random(TAU);
        }
        self.v_lastPos = self.v_webCrawl;
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = (self.v_crawlAngle,);
            self.pb.rotate(__arg0);
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (self.v_webCrawl, ((self.v_legAngle) / (4.0)));
            self.pb.translate(__arg0, __arg1);
            f64::NAN
        });
        let _ = ({
            let arg_0: Buffer = self.v_leg1.clone();
            let arg_1: Buffer = self.v_l1.clone();
            let arg_2: f64 = self.v_legAngle;
            self.f_rotateLeg(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let arg_0: Buffer = self.v_leg2.clone();
            let arg_1: Buffer = self.v_l2.clone();
            let arg_2: f64 = ((-(self.v_legAngle)) * (0.85));
            self.f_rotateLeg(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_drawLeg(
        &mut self,
        mut v_l1362_r: f64,
        mut v_l1362_x1: f64,
        mut v_l1362_y1: f64,
        mut v_l1362_px: f64,
        mut v_l1362_py: f64,
        mut v_l1362_plen: f64,
        mut v_l1362_pcol: f64,
    ) -> f64 {
        if pb::truth(
            (if (v_l1362_r) > (v_l1362_plen) {
                1.0
            } else {
                0.0
            }),
        ) {
            return 0.0;
        }
        if pb::truth(
            (if (((v_l1362_x1) * (v_l1362_px)) + ((v_l1362_y1) * (v_l1362_py))) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            return 0.0;
        }
        self.v_z = ((f64::abs(
            (((v_l1362_px) * ((v_l1362_py) - (v_l1362_y1)))
                - (((v_l1362_px) - (v_l1362_x1)) * (v_l1362_py))),
        )) / (v_l1362_plen));
        return ((1.0) - ((self.v_z) / (self.v_lineWidth)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2746_index: f64,
        mut v_l2746_x: f64,
        mut v_l2746_y: f64,
    ) -> f64 {
        self.v_rf = pb::clamp(hypot(v_l2746_x, v_l2746_y), 0.0, 1.0);
        self.v_r = ((self.v_rf) - ((v_l2746_x) / (6.0)));
        self.v_r2 = hypot(((v_l2746_x) + (0.12)), v_l2746_y);
        self.v_a = (((atan2(v_l2746_y, v_l2746_x)) + (PI)) / (TAU));
        self.v_f = ({
            let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5, __arg6) = (
                ((self.v_a) * (self.v_aDensity)),
                (((self.v_rf) * (self.v_rDensity)) - (self.v_rTime)),
                self.v_morphTime,
                2.0,
                0.5,
                1.1,
                3.0,
            );
            self.pb
                .perlin_ridge(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5, __arg6)
        });
        self.v_f = ((((self.v_f) * (self.v_f)) * (self.v_f)) * (self.v_f));
        self.v_rf = ((1.0) - (self.v_rf));
        self.v_f = ((self.v_f) * (self.v_rf));
        v_l2746_x = f64::abs(v_l2746_x);
        v_l2746_y = f64::abs(v_l2746_y);
        self.v_v = ({
            let arg_0: f64 = self.v_r;
            let arg_1: f64 = v_l2746_x;
            let arg_2: f64 = v_l2746_y;
            let arg_3: f64 = (self.v_l1.clone()).get(0.0);
            let arg_4: f64 = (self.v_l1.clone()).get(1.0);
            let arg_5: f64 = (self.v_l1.clone()).get(2.0);
            let arg_6: f64 = f64::NAN;
            self.f_drawLeg(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
        });
        self.v_v = max(
            self.v_v,
            ({
                let arg_0: f64 = self.v_r;
                let arg_1: f64 = v_l2746_x;
                let arg_2: f64 = v_l2746_y;
                let arg_3: f64 = (self.v_l2.clone()).get(0.0);
                let arg_4: f64 = (self.v_l2.clone()).get(1.0);
                let arg_5: f64 = (self.v_l2.clone()).get(2.0);
                let arg_6: f64 = f64::NAN;
                self.f_drawLeg(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
            }),
        );
        self.v_v = max(
            pb::smoothstep(0.45, 0.8, self.v_v),
            (((4.0) * ((self.v_abdomenDiameter) - (self.v_r2))) / (self.v_abdomenDiameter)),
        );
        if pb::truth((if (self.v_f) >= (self.v_v) { 1.0 } else { 0.0 })) {
            self.v_h = ((0.33333) - ((0.1) * (self.v_f)));
            self.v_s = ((1.0) - ((self.v_f) / (5.0)));
            self.v_v = max(self.v_backgroundLevel, self.v_f);
        } else {
            self.v_h = (if pb::truth(
                (if (self.v_r2) < (self.v_abdomenDiameter) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_baseHue
            } else {
                ((self.v_baseHue) + ((self.v_r2) / (3.0)))
            });
            self.v_s = 1.0;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rotateLeg(
        &mut self,
        mut v_l896_inLeg: Buffer,
        mut v_l896_outLeg: Buffer,
        mut v_l896_angle: f64,
    ) -> f64 {
        let mut v_l896_c1: f64 = f64::NAN;
        let mut v_l896_s1: f64 = f64::NAN;
        v_l896_c1 = f64::cos(v_l896_angle);
        v_l896_s1 = f64::sin(v_l896_angle);
        let _ = ({
            let buf = v_l896_outLeg.clone();
            let key = 0.0;
            let val = (((v_l896_c1) * ((v_l896_inLeg.clone()).get(0.0)))
                - ((v_l896_s1) * ((v_l896_inLeg.clone()).get(1.0))));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l896_outLeg.clone();
            let key = 1.0;
            let val = (((v_l896_s1) * ((v_l896_inLeg.clone()).get(0.0)))
                + ((v_l896_c1) * ((v_l896_inLeg.clone()).get(1.0))));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l896_outLeg.clone();
            let key = 2.0;
            let val = (v_l896_inLeg.clone()).get(2.0);
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_sliderBackgroundLevel(&mut self, mut v_l484_v: f64) -> f64 {
        self.v_backgroundLevel = pb::mix(0.0, 0.3, v_l484_v);
        f64::NAN
    }
    fn f_sliderLegWidth(&mut self, mut v_l422_v: f64) -> f64 {
        self.v_lineWidth = pb::mix(0.1, 0.2, v_l422_v);
        f64::NAN
    }
}
