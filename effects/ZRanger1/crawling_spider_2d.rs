// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Pdvxh3xzAtvmanwLf
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 60d533daee434ab169ebd45d8735f52a0c4a3367
// Source: https://github.com/zranger1/PixelblazePatterns/blob/60d533daee434ab169ebd45d8735f52a0c4a3367/2D_and_3D/crawling-spider-2d.js
// Source SHA-256: 45b16fbe4ced5587d1a4bd7fceb1f075eb3f19c18bff68c4f0b5f4e23c96721c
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
    id: "pixelblaze:45b16fbe4ced5587d1a4bd7fceb1f075eb3f19c18bff68c4f0b5f4e23c96721c",
    name: "Crawling Spider 2D",
    source: "Pixelblaze",
    sha256: Some("9074f6e44b52540d481cc72c8de749af3e947dc1d089b9f919d7a789207ef8c0"),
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
    v_abdomenDiameter: f64,
    v_baseHue: f64,
    v_crawlAngle: f64,
    v_crawlSpeed: f64,
    v_h: f64,
    v_l1: Buffer,
    v_l2: Buffer,
    v_lastPos: f64,
    v_leg1: Buffer,
    v_leg2: Buffer,
    v_legAngle: f64,
    v_lineWidth: f64,
    v_livecount: f64,
    v_r: f64,
    v_r2: f64,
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
        self.v_abdomenDiameter = f64::NAN;
        self.v_baseHue = f64::NAN;
        self.v_crawlAngle = f64::NAN;
        self.v_crawlSpeed = f64::NAN;
        self.v_h = f64::NAN;
        self.v_lastPos = f64::NAN;
        self.v_legAngle = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_r = f64::NAN;
        self.v_r2 = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_webCrawl = f64::NAN;
        self.v_z = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_lineWidth = 0.15;
        self.v_baseHue = 0.022;
        self.v_abdomenDiameter = 0.112;
        self.v_webCrawl = 0.0;
        self.v_crawlAngle = 0.0;
        self.v_leg1 = Buffer::from_vec(vec![0.55, 0.25, 0.475]);
        self.v_leg2 = Buffer::from_vec(vec![0.35, 0.85, 0.35]);
        self.v_l1 = Buffer::zeros(3.0);
        self.v_l2 = Buffer::zeros(3.0);
        self.v_timebase = 0.0;
        self.v_lastPos = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l1545_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l1545_delta) / (1000.0))) % (3600.0));
        self.v_crawlSpeed = (((self.v_timebase) / (9.0)) % (1.0));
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
        mut v_l1103_r: f64,
        mut v_l1103_x1: f64,
        mut v_l1103_y1: f64,
        mut v_l1103_px: f64,
        mut v_l1103_py: f64,
        mut v_l1103_plen: f64,
        mut v_l1103_pcol: f64,
    ) -> f64 {
        if pb::truth(
            (if (v_l1103_r) > (v_l1103_plen) {
                1.0
            } else {
                0.0
            }),
        ) {
            return 0.0;
        }
        if pb::truth(
            (if (((v_l1103_x1) * (v_l1103_px)) + ((v_l1103_y1) * (v_l1103_py))) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            return 0.0;
        }
        self.v_z = ((f64::abs(
            (((v_l1103_px) * ((v_l1103_py) - (v_l1103_y1)))
                - (((v_l1103_px) - (v_l1103_x1)) * (v_l1103_py))),
        )) / (v_l1103_plen));
        return ((1.0) - ((self.v_z) / (self.v_lineWidth)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2428_index: f64,
        mut v_l2428_x: f64,
        mut v_l2428_y: f64,
    ) -> f64 {
        self.v_r = ((hypot(v_l2428_x, v_l2428_y)) - ((v_l2428_x) / (6.0)));
        self.v_r2 = hypot(((v_l2428_x) + (0.12)), v_l2428_y);
        v_l2428_x = f64::abs(v_l2428_x);
        v_l2428_y = f64::abs(v_l2428_y);
        self.v_v = ({
            let arg_0: f64 = self.v_r;
            let arg_1: f64 = v_l2428_x;
            let arg_2: f64 = v_l2428_y;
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
                let arg_1: f64 = v_l2428_x;
                let arg_2: f64 = v_l2428_y;
                let arg_3: f64 = (self.v_l2.clone()).get(0.0);
                let arg_4: f64 = (self.v_l2.clone()).get(1.0);
                let arg_5: f64 = (self.v_l2.clone()).get(2.0);
                let arg_6: f64 = f64::NAN;
                self.f_drawLeg(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
            }),
        );
        self.v_v = max(
            pb::smoothstep(0.45, 0.8, self.v_v),
            (((self.v_abdomenDiameter) - (self.v_r2)) / (self.v_abdomenDiameter)),
        );
        self.v_h = (if pb::truth(
            (if (self.v_r2) < (self.v_abdomenDiameter) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_baseHue
        } else {
            ((self.v_baseHue) + ((self.v_r2) / (2.0)))
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rotateLeg(
        &mut self,
        mut v_l637_inLeg: Buffer,
        mut v_l637_outLeg: Buffer,
        mut v_l637_angle: f64,
    ) -> f64 {
        let mut v_l637_c1: f64 = f64::NAN;
        let mut v_l637_s1: f64 = f64::NAN;
        v_l637_c1 = f64::cos(v_l637_angle);
        v_l637_s1 = f64::sin(v_l637_angle);
        let _ = ({
            let buf = v_l637_outLeg.clone();
            let key = 0.0;
            let val = (((v_l637_c1) * ((v_l637_inLeg.clone()).get(0.0)))
                - ((v_l637_s1) * ((v_l637_inLeg.clone()).get(1.0))));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l637_outLeg.clone();
            let key = 1.0;
            let val = (((v_l637_s1) * ((v_l637_inLeg.clone()).get(0.0)))
                + ((v_l637_c1) * ((v_l637_inLeg.clone()).get(1.0))));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l637_outLeg.clone();
            let key = 2.0;
            let val = (v_l637_inLeg.clone()).get(2.0);
            buf.set(key, val)
        });
        f64::NAN
    }
}
