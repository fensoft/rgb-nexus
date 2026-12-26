// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/vrijJKhMQdpCaCCtM
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 528b73ad495698aba5fc55cd32c58e9a2145cfc5378aa9d443fddf1858b0ac81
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
    id: "pixelblaze:528b73ad495698aba5fc55cd32c58e9a2145cfc5378aa9d443fddf1858b0ac81",
    name: "static random colors",
    source: "Pixelblaze",
    sha256: Some("528b73ad495698aba5fc55cd32c58e9a2145cfc5378aa9d443fddf1858b0ac81"),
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
    v_h: f64,
    v_s: f64,
    v_seed: f64,
    v_v: f64,
    v_xs: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_s = f64::NAN;
        self.v_seed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_xs = f64::NAN;
        self.v_seed = self.pb.random(65535.0);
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
    fn f_beforeRender(&mut self, mut v_l615_delta: f64) -> f64 {
        self.v_xs = self.v_seed;
        f64::NAN
    }
    fn f_pseudorandomFraction(&mut self) -> f64 {
        return (((self.f_xorshift()) / (100.0)) % (1.0));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l725_index: f64) -> f64 {
        self.v_h = self.f_pseudorandomFraction();
        self.v_s = self.f_pseudorandomFraction();
        self.v_s = ((1.0) - (((self.v_s) * (self.v_s)) * (self.v_s)));
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_xorshift(&mut self) -> f64 {
        self.v_xs = f64::from(
            pb::int(self.v_xs)
                ^ pb::int(f64::from(
                    pb::int(self.v_xs).wrapping_shl(pb::int(7.0) as u32),
                )),
        );
        self.v_xs = f64::from(
            pb::int(self.v_xs)
                ^ pb::int(f64::from(
                    pb::int(self.v_xs).wrapping_shr(pb::int(9.0) as u32),
                )),
        );
        self.v_xs = f64::from(
            pb::int(self.v_xs)
                ^ pb::int(f64::from(
                    pb::int(self.v_xs).wrapping_shl(pb::int(8.0) as u32),
                )),
        );
        return self.v_xs;
        f64::NAN
    }
}
