// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/xhGuirrqE6LBLaD5o
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e8de5e1c08a20fcd44d7a33c2f473ec12e72b0fb7e8287b156e8ee051d629ae8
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
    id: "pixelblaze:e8de5e1c08a20fcd44d7a33c2f473ec12e72b0fb7e8287b156e8ee051d629ae8",
    name: "2D canvas example",
    source: "Pixelblaze",
    sha256: Some("9727accb6de83e77abab6b8e59f050433acd052346800287c631a1f48705a0fe"),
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
    v_canvasHues: Buffer,
    v_canvasValues: Buffer,
    v_fade: f64,
    v_h: f64,
    v_height: f64,
    v_livecount: f64,
    v_numPixels: f64,
    v_secondcolor: f64,
    v_timer: f64,
    v_v: f64,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_fade = f64::NAN;
        self.v_h = f64::NAN;
        self.v_height = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_numPixels = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_width = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 8.0;
        self.v_height = 8.0;
        self.v_numPixels = ((self.v_width) * (self.v_height));
        self.v_canvasValues = Buffer::zeros(self.v_numPixels);
        self.v_canvasHues = Buffer::zeros(self.v_numPixels);
        self.v_fade = 0.95;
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
    fn f_beforeRender(&mut self, mut v_l1020_delta: f64) -> f64 {
        let mut v_l1020_a: f64 = f64::NAN;
        let mut v_l1020_index: f64 = f64::NAN;
        let mut v_l1020_r: f64 = f64::NAN;
        let mut v_l1020_x: f64 = f64::NAN;
        let mut v_l1020_y: f64 = f64::NAN;
        let _ = ({
            let items = self.v_canvasValues.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l1107_p = items.get(ix as f64);
                let next = ((v_l1107_p) * (self.v_fade));
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        v_l1020_a = ((self.pb.time(0.01)) * (TAU));
        v_l1020_r = ((1.0) / (3.0));
        v_l1020_x = (((f64::sin(v_l1020_a)) * (v_l1020_r)) + (0.5));
        v_l1020_y = (((f64::cos(v_l1020_a)) * (v_l1020_r)) + (0.5));
        v_l1020_index = ({
            let arg_0: f64 = v_l1020_x;
            let arg_1: f64 = v_l1020_y;
            self.f_getIndex(arg_0, arg_1)
        });
        if pb::truth(
            ({
                let arg_0: f64 = v_l1020_index;
                self.f_isIndexValid(arg_0)
            }),
        ) {
            let _ = ({
                let buf = self.v_canvasValues.clone();
                let key = v_l1020_index;
                let val = 1.0;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_canvasHues.clone();
                let key = v_l1020_index;
                let val = self.pb.time(0.015);
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_getIndex(&mut self, mut v_l868_x: f64, mut v_l868_y: f64) -> f64 {
        return ((f64::floor(((v_l868_x) * (self.v_width))))
            + ((f64::floor(((v_l868_y) * (self.v_height)))) * (self.v_width)));
        f64::NAN
    }
    fn f_isIndexValid(&mut self, mut v_l945_index: f64) -> f64 {
        return ({
            let __lhs = (if (v_l945_index) >= (0.0) { 1.0 } else { 0.0 });
            if pb::truth(__lhs) {
                (if (v_l945_index) < (self.v_numPixels) {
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
    fn f_render2D(
        &mut self,
        mut v_l1801_index: f64,
        mut v_l1801_x: f64,
        mut v_l1801_y: f64,
    ) -> f64 {
        v_l1801_index = ({
            let arg_0: f64 = v_l1801_x;
            let arg_1: f64 = v_l1801_y;
            self.f_getIndex(arg_0, arg_1)
        });
        self.v_h = (self.v_canvasHues.clone()).get(v_l1801_index);
        self.v_v = (self.v_canvasValues.clone()).get(v_l1801_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
