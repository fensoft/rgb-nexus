// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Df9Hy2gufFnaB48uq
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d080b699ce8ffaf19c2ef7fab39464ce7b9ea809198d83ac69b21d70f973a0b5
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
    id: "pixelblaze:d080b699ce8ffaf19c2ef7fab39464ce7b9ea809198d83ac69b21d70f973a0b5",
    name: "SOUND - lavablob",
    source: "Pixelblaze",
    sha256: Some("d080b699ce8ffaf19c2ef7fab39464ce7b9ea809198d83ac69b21d70f973a0b5"),
    audio: true,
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
    v_energyAverage: f64,
    v_frequencyData: Buffer,
    v_h: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_s: f64,
    v_scale: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_energyAverage = f64::NAN;
        self.v_h = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_s = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_speed = ((100.0) * ((f64::NAN) * (1000.0)));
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
    fn f_beforeRender(&mut self, mut v_l306_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = (((0.1) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_t2 = ({
            let (__arg0,) = (((0.13) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_t3 = ({
            let (__arg0,) = (((0.085) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_scale =
            ((((0.001) + (pb::triangle(self.pb.time(0.3)))) * (self.v_energyAverage)) * (50.0));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l464_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l464_index;
            let arg_1: f64 = ((v_l464_index) / (132.0));
            self.f_render3D(arg_0, arg_1, 0.0, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l534_index: f64, mut v_l534_x: f64, mut v_l534_y: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l534_index;
            let arg_1: f64 = v_l534_x;
            let arg_2: f64 = v_l534_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l597_index: f64,
        mut v_l597_x: f64,
        mut v_l597_y: f64,
        mut v_l597_z: f64,
    ) -> f64 {
        self.v_h =
            ((((self.v_t1) + ((v_l597_x) * (0.2))) + ((v_l597_y) * (0.2))) + ((v_l597_z) * (0.2)));
        self.v_s = (((self.v_h) * (self.v_h)) * (self.v_h));
        self.v_v = ((((pb::triangle((((v_l597_y) * (self.v_scale)) + (wave(self.v_t1)))))
            * (wave((((v_l597_y) * (self.v_scale)) + (wave(self.v_t2))))))
            * (wave((((v_l597_x) * (self.v_scale)) + (wave(self.v_t3))))))
            * (10.0));
        self.v_s = ((self.v_v) - (1.0));
        self.v_v =
            (((((self.v_frequencyData.clone()).get(16.0)) * (8.0)) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
