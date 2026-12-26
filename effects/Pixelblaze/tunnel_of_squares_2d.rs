// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/W9XaXuW9LFhNY7Bju
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 9b20aaab8cbc236c55091dcb2463077f0eac7117eba5b08862f447266ae88e54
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
    id: "pixelblaze:9b20aaab8cbc236c55091dcb2463077f0eac7117eba5b08862f447266ae88e54",
    name: "Tunnel of Squares 2D",
    source: "Pixelblaze",
    sha256: Some("54e5447773d1ece4774f1f1d3732ac3ee62776b4bc47d85073a13939611f8d3b"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Squarocity", "number", 0, 100, 50),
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
    v_cosT: f64,
    v_dx: f64,
    v_livecount: f64,
    v_nSquares: f64,
    v_secondcolor: f64,
    v_sinT: f64,
    v_speed: f64,
    v_sx: f64,
    v_sy: f64,
    v_t1: f64,
    v_t2: f64,
    v_timebase: f64,
    v_timer: f64,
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
        self.v_cosT = f64::NAN;
        self.v_dx = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_nSquares = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sinT = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_sx = f64::NAN;
        self.v_sy = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_x1 = f64::NAN;
        self.v_y1 = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_t2 = 0.0;
        self.v_speed = 5.0;
        self.v_nSquares = 4.0;
        self.v_cosT = f64::cos(0.1);
        self.v_sinT = f64::sin(0.1);
        self.v_speed = 5.0;
        self.v_timebase = 0.0;
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSquarocity(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l522_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l522_delta) / (1000.0))) % (3600.0));
        self.v_t2 = self.pb.time(0.08);
        self.v_t1 = ((self.v_speed) * (self.v_timebase));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l727_index: f64, mut v_l727_x: f64, mut v_l727_y: f64) -> f64 {
        self.v_x1 = ({
            let arg_0: f64 = v_l727_x;
            self.f_signum(arg_0)
        });
        self.v_y1 = ({
            let arg_0: f64 = v_l727_y;
            self.f_signum(arg_0)
        });
        self.v_sx = (((self.v_x1) * (self.v_cosT)) + ((self.v_y1) * (self.v_sinT)));
        self.v_sy = (((self.v_y1) * (self.v_cosT)) - ((self.v_x1) * (self.v_sinT)));
        self.v_dx = f64::abs(f64::sin(
            ((((self.v_nSquares)
                * (f64::ln((((v_l727_x) * (self.v_sx)) + ((v_l727_y) * (self.v_sy))))))
                + (atan2(v_l727_y, v_l727_x)))
                - (self.v_t1)),
        ));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (((self.v_t2) + ((v_l727_x) * (self.v_sx))) + ((v_l727_y) * (self.v_sy))),
                1.0,
                (((self.v_dx) * (self.v_dx)) * (self.v_dx)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_signum(&mut self, mut v_l307_a: f64) -> f64 {
        return ((if (v_l307_a) > (0.0) { 1.0 } else { 0.0 })
            - (if (v_l307_a) < (0.0) { 1.0 } else { 0.0 }));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l390_v: f64) -> f64 {
        self.v_speed = ((1.0) + ((9.0) * (v_l390_v)));
        f64::NAN
    }
    fn f_sliderSquarocity(&mut self, mut v_l437_v: f64) -> f64 {
        self.v_nSquares = ((1.0) + (f64::floor(((6.0) * (v_l437_v)))));
        f64::NAN
    }
}
