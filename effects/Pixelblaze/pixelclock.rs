// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Qn8EawSjEHBTmQAuK
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 1ca589e1b0f044facd7a51ebbbd02e658e82c875bb3c7455c3cac4d4a778360d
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
    id: "pixelblaze:1ca589e1b0f044facd7a51ebbbd02e658e82c875bb3c7455c3cac4d4a778360d",
    name: "pixelClock",
    source: "Pixelblaze",
    sha256: Some("1ca589e1b0f044facd7a51ebbbd02e658e82c875bb3c7455c3cac4d4a778360d"),
    audio: false,
    clock: true,
    parameters: &[Parameter::new(
        "hubTempo",
        "Tempo (%)",
        "number",
        1,
        300,
        100,
    )],
    create: || Box::new(Pattern::<Kernel>::new(true)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_pixelsPerRegion: f64,
    v_pixelsPerRegionMinutesSeconds: f64,
    v_regionsHours: f64,
    v_regionsMinutesSeconds: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_pixelsPerRegion = f64::NAN;
        self.v_pixelsPerRegionMinutesSeconds = f64::NAN;
        self.v_regionsHours = f64::NAN;
        self.v_regionsMinutesSeconds = f64::NAN;
        self.v_regionsMinutesSeconds = 60.0;
        self.v_regionsHours = 12.0;
        self.v_pixelsPerRegion = f64::floor(((132.0) / (self.v_regionsHours)));
        self.v_pixelsPerRegionMinutesSeconds =
            f64::floor(((132.0) / (self.v_regionsMinutesSeconds)));
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_render(&mut self, mut v_l428_index: f64) -> f64 {
        let mut v_l428_region: f64 = f64::NAN;
        let mut v_l428_regionMinutesSeconds: f64 = f64::NAN;
        v_l428_regionMinutesSeconds =
            f64::floor(((v_l428_index) / (self.v_pixelsPerRegionMinutesSeconds)));
        v_l428_region = f64::floor(((v_l428_index) / (self.v_pixelsPerRegion)));
        if pb::truth(
            (if (v_l428_regionMinutesSeconds) == (self.clock[2]) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.6, 1.0, 0.5);
                f64::NAN
            });
        } else {
            if pb::truth(
                (if (v_l428_regionMinutesSeconds) == (self.clock[1]) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    self.pb.hsv(0.3, 1.0, 1.0);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    (if (v_l428_region) == ((self.clock[0]) % (self.v_regionsHours)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        self.pb.hsv(0.0, 0.8, 1.0);
                        f64::NAN
                    });
                } else {
                    let _ = ({
                        self.pb.hsv(0.0, 0.0, 0.04);
                        f64::NAN
                    });
                }
            }
        }
        f64::NAN
    }
}
