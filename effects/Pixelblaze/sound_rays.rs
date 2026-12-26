// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/RFQ83888m35aJfJMZ
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 375b2a0beab720a27d8b38cc81f96aa5e44e746112c642c1af9c78411d493e94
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
    id: "pixelblaze:375b2a0beab720a27d8b38cc81f96aa5e44e746112c642c1af9c78411d493e94",
    name: "sound - rays",
    source: "Pixelblaze",
    sha256: Some("375b2a0beab720a27d8b38cc81f96aa5e44e746112c642c1af9c78411d493e94"),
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
    v_hues: Buffer,
    v_i: f64,
    v_lastVal: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_pic: Buffer,
    v_pos: f64,
    v_sensitivity: f64,
    v_t1: f64,
    v_v: f64,
    v_vals: Buffer,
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
        self.v_i = f64::NAN;
        self.v_lastVal = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_pos = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_vals = Buffer::zeros(132.0);
        self.v_hues = Buffer::zeros(132.0);
        self.v_pos = 0.0;
        self.v_lastVal = 0.0;
        self.v_pic = self.f_makePIController(0.05, 0.35, 30.0, 0.0, 400.0);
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l550_delta: f64) -> f64 {
        self.v_sensitivity = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((0.5) - (self.v_lastVal));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_t1 = self.pb.time(0.1);
        self.v_pos = (((self.v_pos) + ((v_l550_delta) * (0.05))) % (132.0));
        self.v_lastVal = ({
            let buf = self.v_vals.clone();
            let key = self.v_pos;
            let val = ({
                let (__x, __y): (f64, f64) =
                    (((self.v_maxFrequencyMagnitude) * (self.v_sensitivity)), 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_hues.clone();
            let key = self.v_pos;
            let val = ((self.v_maxFrequency) / (5000.0));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l422_pic: Buffer, mut v_l422_err: f64) -> f64 {
        let _ = ({
            let buf = v_l422_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l422_pic.clone()).get(2.0)) + (v_l422_err)),
                (v_l422_pic.clone()).get(3.0),
                (v_l422_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return ((((v_l422_pic.clone()).get(0.0)) * (v_l422_err))
            + (((v_l422_pic.clone()).get(1.0)) * ((v_l422_pic.clone()).get(2.0))));
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l257_kp: f64,
        mut v_l257_ki: f64,
        mut v_l257_start: f64,
        mut v_l257_min: f64,
        mut v_l257_max: f64,
    ) -> Buffer {
        let mut v_l257_pic: Buffer = Default::default();
        v_l257_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l257_pic.clone();
            let key = 0.0;
            let val = v_l257_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l257_pic.clone();
            let key = 1.0;
            let val = v_l257_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l257_pic.clone();
            let key = 2.0;
            let val = v_l257_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l257_pic.clone();
            let key = 3.0;
            let val = v_l257_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l257_pic.clone();
            let key = 4.0;
            let val = v_l257_max;
            buf.set(key, val)
        });
        return v_l257_pic.clone();
        Default::default()
    }
    fn f_render(&mut self, mut v_l797_index: f64) -> f64 {
        v_l797_index = ((132.0) - (v_l797_index));
        self.v_i = ((((v_l797_index) + (self.v_pos)) + (0.0)) % (132.0));
        self.v_v = (self.v_vals.clone()).get(self.v_i);
        self.v_v = ((self.v_v) * (self.v_v));
        self.v_h = ((((self.v_hues.clone()).get(self.v_i)) + (((v_l797_index) / (132.0)) / (4.0)))
            + (self.v_t1));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
