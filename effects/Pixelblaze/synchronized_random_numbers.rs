// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/YNWSzjo7urZx5JQGB
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3a8409f72c787aaaeaf084107b396d68c5757555d5618fc8bde8cfaafde18d31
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
    id: "pixelblaze:3a8409f72c787aaaeaf084107b396d68c5757555d5618fc8bde8cfaafde18d31",
    name: "Synchronized Random Numbers",
    source: "Pixelblaze",
    sha256: Some("3a8409f72c787aaaeaf084107b396d68c5757555d5618fc8bde8cfaafde18d31"),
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
    v_adjusts: Buffer,
    v_h: f64,
    v_mod: f64,
    v_mulres: f64,
    v_prng_state: f64,
    v_s: f64,
    v_t1: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_mod = f64::NAN;
        self.v_mulres = f64::NAN;
        self.v_prng_state = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_prng_state = 0.0;
        self.v_mulres = 0.0;
        self.v_mod = ({
            let (__x, __y): (f64, f64) = (2.0, 16.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        self.v_adjusts = Buffer::zeros(132.0);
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
    fn f_addmod(&mut self, mut v_l109_a: f64, mut v_l109_b: f64, mut v_l109_mod: f64) -> f64 {
        let mut v_l109_am: f64 = f64::NAN;
        let mut v_l109_bm: f64 = f64::NAN;
        let mut v_l109_diff: f64 = f64::NAN;
        v_l109_am = ((v_l109_a) % (v_l109_mod));
        v_l109_bm = ((v_l109_b) % (v_l109_mod));
        v_l109_diff = ((v_l109_mod) - (v_l109_bm));
        if pb::truth(
            (if (v_l109_diff) < (v_l109_am) {
                1.0
            } else {
                0.0
            }),
        ) {
            return ((v_l109_am) - (v_l109_diff));
        }
        return ((v_l109_am) + (v_l109_bm));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1215_delta: f64) -> f64 {
        let mut v_l1215_i: f64 = f64::NAN;
        let mut v_l1215_sparkliness: f64 = f64::NAN;
        self.v_t1 = self.pb.time(0.1);
        v_l1215_sparkliness = 0.01;
        v_l1215_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1215_i;
                        v_l1215_i += 1.0;
                        v_l1215_i
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1215_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_adjusts.clone();
                    let key = v_l1215_i;
                    let val = ((buf.get(key))
                        + (({
                            let arg_0: f64 = v_l1215_sparkliness;
                            self.f_prng(arg_0)
                        }) - ((v_l1215_sparkliness) / (2.0))));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_mulmod(&mut self, mut v_l630_a: f64, mut v_l630_b: f64, mut v_l630_mod: f64) -> f64 {
        let mut v_l630_res: f64 = f64::NAN;
        v_l630_res = 0.0;
        if pb::truth((if (v_l630_b) == (0.0) { 1.0 } else { 0.0 })) {
            return 0.0;
        }
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth((if (v_l630_a) != (0.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(f64::from(pb::int(v_l630_a) & pb::int(1.0))) {
                    v_l630_res = ({
                        let arg_0: f64 = v_l630_res;
                        let arg_1: f64 = v_l630_b;
                        let arg_2: f64 = v_l630_mod;
                        self.f_addmod(arg_0, arg_1, arg_2)
                    });
                }
                v_l630_a = f64::from(pb::int(v_l630_a).wrapping_shr(pb::int(1.0) as u32));
                v_l630_b = ({
                    let arg_0: f64 = v_l630_b;
                    let arg_1: f64 = v_l630_b;
                    let arg_2: f64 = v_l630_mod;
                    self.f_addmod(arg_0, arg_1, arg_2)
                });
            }
        }
        return v_l630_res;
        f64::NAN
    }
    fn f_prng(&mut self, mut v_l1010_max: f64) -> f64 {
        self.v_mulres = ({
            let arg_1: f64 = self.v_prng_state;
            let arg_2: f64 = f64::NAN;
            self.f_mulmod(1103515245.0, arg_1, arg_2)
        });
        self.v_prng_state = ({
            let arg_0: f64 = ({
                let arg_1: f64 = self.v_prng_state;
                let arg_2: f64 = self.v_mod;
                self.f_mulmod(1103515245.0, arg_1, arg_2)
            });
            let arg_2: f64 = self.v_mod;
            self.f_addmod(arg_0, 12345.0, arg_2)
        });
        return (((self.v_prng_state) / (self.v_mod)) * (v_l1010_max));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1390_index: f64) -> f64 {
        self.v_h = (((self.v_t1) + ((v_l1390_index) / (132.0)))
            + ((self.v_adjusts.clone()).get(v_l1390_index)));
        self.v_s = 1.0;
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
