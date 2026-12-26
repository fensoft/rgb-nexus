// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dBynuWSboDHGQFiwv
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 7d6c5c16c7d547c464e71491e28d41c60b04126f1aae276daea856106fdf9dcf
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
    id: "pixelblaze:7d6c5c16c7d547c464e71491e28d41c60b04126f1aae276daea856106fdf9dcf",
    name: "Utility: Perceptual hue",
    source: "Pixelblaze",
    sha256: Some("7d6c5c16c7d547c464e71491e28d41c60b04126f1aae276daea856106fdf9dcf"),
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
    v_base: f64,
    v_bin: f64,
    v_binPct: f64,
    v_binWidth: f64,
    v_gap: f64,
    v_h: f64,
    v_hMap: Buffer,
    v_hMapSize: f64,
    v_t1: f64,
    v_t2: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_base = f64::NAN;
        self.v_bin = f64::NAN;
        self.v_binPct = f64::NAN;
        self.v_binWidth = f64::NAN;
        self.v_gap = f64::NAN;
        self.v_h = f64::NAN;
        self.v_hMapSize = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_hMapSize = 10.0;
        self.v_hMap = Buffer::zeros(((self.v_hMapSize) + (1.0)));
        let _ = (self.v_hMap.clone()).set(0.0, 0.0);
        let _ = (self.v_hMap.clone()).set(1.0, 0.015);
        let _ = (self.v_hMap.clone()).set(2.0, 0.08);
        let _ = (self.v_hMap.clone()).set(3.0, 0.3);
        let _ = (self.v_hMap.clone()).set(4.0, 0.44);
        let _ = (self.v_hMap.clone()).set(5.0, 0.65);
        let _ = (self.v_hMap.clone()).set(6.0, 0.7);
        let _ = (self.v_hMap.clone()).set(7.0, 0.77);
        let _ = (self.v_hMap.clone()).set(8.0, 0.985);
        let _ = (self.v_hMap.clone()).set(9.0, 1.0);
        let _ = (self.v_hMap.clone()).set(10.0, 1.0);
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
    fn f_beforeRender(&mut self, mut v_l480_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(((1.0) / (65.535)));
        self.v_t2 = self.pb.time(((12.0) / (65.535)));
        f64::NAN
    }
    fn f_fixH(&mut self, mut v_l1568_pH: f64) -> f64 {
        v_l1568_pH = ((v_l1568_pH) % (1.0));
        self.v_binWidth = ((1.0) / ((self.v_hMapSize) - (1.0)));
        self.v_bin = f64::floor(((v_l1568_pH) / (self.v_binWidth)));
        self.v_binPct = (((v_l1568_pH) % (self.v_binWidth)) / (self.v_binWidth));
        self.v_base = (self.v_hMap.clone()).get(self.v_bin);
        self.v_gap = (((self.v_hMap.clone()).get(((self.v_bin) + (1.0)))) - (self.v_base));
        return ((self.v_base) + ((self.v_binPct) * (self.v_gap)));
        f64::NAN
    }
    fn f_fixH2(&mut self, mut v_l2501_pH: f64) -> f64 {
        v_l2501_pH = ((v_l2501_pH) % (1.0));
        return wave((((v_l2501_pH) - (0.5)) / (2.0)));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l631_index: f64) -> f64 {
        self.v_h = (((v_l631_index) / (132.0)) + (self.v_t1));
        if pb::truth(
            ({
                let __lhs = (if (self.v_t2) > (0.33) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_t2) < (0.66) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_h = ({
                let arg_0: f64 = self.v_h;
                self.f_fixH(arg_0)
            });
        } else {
            if pb::truth((if (self.v_t2) > (0.66) { 1.0 } else { 0.0 })) {
                self.v_h = ({
                    let arg_0: f64 = self.v_h;
                    self.f_fixH2(arg_0)
                });
            }
        }
        self.v_v = (if ((self.v_t2) % (0.33)) > (0.05) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
