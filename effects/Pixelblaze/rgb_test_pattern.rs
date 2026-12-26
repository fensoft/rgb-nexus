// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/to7TLGBX7qspLpHzz
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d90b03af3696949c736c6a64fa5e2ec00209edb69a39f79929299a1e3ba22a78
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
    id: "pixelblaze:d90b03af3696949c736c6a64fa5e2ec00209edb69a39f79929299a1e3ba22a78",
    name: "RGB Test Pattern",
    source: "Pixelblaze",
    sha256: Some("d90b03af3696949c736c6a64fa5e2ec00209edb69a39f79929299a1e3ba22a78"),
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
    v_mode: f64,
    v_modes: Grid,
    v_numModes: f64,
    v_rgbColor: Buffer,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_mode = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_numModes = 4.0;
        self.v_modes = Grid::zeros(self.v_numModes);
        let _ = ({
            let buf = self.v_modes.clone();
            let key = 0.0;
            let val = Buffer::from_vec(vec![0.5, 0.5, 0.5]);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_modes.clone();
            let key = 1.0;
            let val = Buffer::from_vec(vec![1.0, 0.0, 0.0]);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_modes.clone();
            let key = 2.0;
            let val = Buffer::from_vec(vec![0.0, 1.0, 0.0]);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_modes.clone();
            let key = 3.0;
            let val = Buffer::from_vec(vec![0.0, 0.0, 1.0]);
            buf.set(key, val)
        });
        self.v_timer = 0.0;
        self.v_mode = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l265_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l265_delta));
        if pb::truth((if (self.v_timer) > (2000.0) { 1.0 } else { 0.0 })) {
            self.v_timer = ((self.v_timer) - (2000.0));
            self.v_mode = (((self.v_mode) + (1.0)) % (self.v_numModes));
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l541_index: f64) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if (v_l541_index) == (0.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (v_l541_index) == ((132.0) - (1.0)) {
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
                self.pb.rgb(0.5, 0.5, 0.5);
                f64::NAN
            });
        } else {
            if pb::truth(
                (if ((v_l541_index) % (10.0)) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_rgbColor = (self.v_modes.clone()).row(self.v_mode);
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        (self.v_rgbColor.clone()).get(0.0),
                        (self.v_rgbColor.clone()).get(1.0),
                        (self.v_rgbColor.clone()).get(2.0),
                    );
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    self.pb.rgb(0.0, 0.0, 0.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
}
