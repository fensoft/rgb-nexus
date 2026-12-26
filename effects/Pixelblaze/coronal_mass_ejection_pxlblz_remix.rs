// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/pxbCqRGBwrkfgrHTa
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 868acf0bc237df04631e4ced0f868a3cb6a78000e566599564309434cfecd419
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
    id: "pixelblaze:868acf0bc237df04631e4ced0f868a3cb6a78000e566599564309434cfecd419",
    name: "Coronal Mass Ejection PXLBLZ remix",
    source: "Pixelblaze",
    sha256: Some("0994ce69c3b3c0bd73a0e744d014e496ef1c461c7dc43cd6def4cbbc7cee7043"),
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
    v___pxlblz_A: f64,
    v___pxlblz_B: f64,
    v___pxlblz_C: f64,
    v___pxlblz_F: f64,
    v___pxlblz_G: f64,
    v___pxlblz_N: f64,
    v___pxlblz_O: f64,
    v___pxlblz_P: f64,
    v___pxlblz_Q: f64,
    v___pxlblz_a: f64,
    v___pxlblz_aA: f64,
    v___pxlblz_aa: f64,
    v___pxlblz_af: f64,
    v___pxlblz_ag: f64,
    v___pxlblz_ah: f64,
    v___pxlblz_ai: f64,
    v___pxlblz_aj: f64,
    v___pxlblz_am: f64,
    v___pxlblz_an: f64,
    v___pxlblz_aq: f64,
    v___pxlblz_av: f64,
    v___pxlblz_aw: f64,
    v___pxlblz_ax: f64,
    v___pxlblz_ay: f64,
    v___pxlblz_az: f64,
    v___pxlblz_b: f64,
    v___pxlblz_bc: f64,
    v___pxlblz_bd: f64,
    v___pxlblz_be: f64,
    v___pxlblz_bf: f64,
    v___pxlblz_bh: f64,
    v___pxlblz_bi: f64,
    v___pxlblz_bl: Buffer,
    v___pxlblz_bm: Buffer,
    v___pxlblz_bn: Buffer,
    v___pxlblz_c: f64,
    v___pxlblz_d: f64,
    v___pxlblz_e: f64,
    v___pxlblz_f: f64,
    v___pxlblz_g: f64,
    v___pxlblz_h: f64,
    v___pxlblz_i: f64,
    v___pxlblz_j: f64,
    v___pxlblz_k: f64,
    v___pxlblz_m: f64,
    v___pxlblz_n: f64,
    v___pxlblz_o: f64,
    v___pxlblz_p: f64,
    v___pxlblz_u: f64,
    v___pxlblz_v: f64,
    v___pxlblz_w: f64,
    v___pxlblz_x: f64,
    v___pxlblz_y: f64,
    v___pxlblz_z: f64,
    v_livecount: f64,
    v_secondcolor: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v___pxlblz_A = f64::NAN;
        self.v___pxlblz_B = f64::NAN;
        self.v___pxlblz_C = f64::NAN;
        self.v___pxlblz_F = f64::NAN;
        self.v___pxlblz_G = f64::NAN;
        self.v___pxlblz_N = f64::NAN;
        self.v___pxlblz_O = f64::NAN;
        self.v___pxlblz_P = f64::NAN;
        self.v___pxlblz_Q = f64::NAN;
        self.v___pxlblz_a = f64::NAN;
        self.v___pxlblz_aA = f64::NAN;
        self.v___pxlblz_aa = f64::NAN;
        self.v___pxlblz_af = f64::NAN;
        self.v___pxlblz_ag = f64::NAN;
        self.v___pxlblz_ah = f64::NAN;
        self.v___pxlblz_ai = f64::NAN;
        self.v___pxlblz_aj = f64::NAN;
        self.v___pxlblz_am = f64::NAN;
        self.v___pxlblz_an = f64::NAN;
        self.v___pxlblz_aq = f64::NAN;
        self.v___pxlblz_av = f64::NAN;
        self.v___pxlblz_aw = f64::NAN;
        self.v___pxlblz_ax = f64::NAN;
        self.v___pxlblz_ay = f64::NAN;
        self.v___pxlblz_az = f64::NAN;
        self.v___pxlblz_b = f64::NAN;
        self.v___pxlblz_bc = f64::NAN;
        self.v___pxlblz_bd = f64::NAN;
        self.v___pxlblz_be = f64::NAN;
        self.v___pxlblz_bf = f64::NAN;
        self.v___pxlblz_bh = f64::NAN;
        self.v___pxlblz_bi = f64::NAN;
        self.v___pxlblz_c = f64::NAN;
        self.v___pxlblz_d = f64::NAN;
        self.v___pxlblz_e = f64::NAN;
        self.v___pxlblz_f = f64::NAN;
        self.v___pxlblz_g = f64::NAN;
        self.v___pxlblz_h = f64::NAN;
        self.v___pxlblz_i = f64::NAN;
        self.v___pxlblz_j = f64::NAN;
        self.v___pxlblz_k = f64::NAN;
        self.v___pxlblz_m = f64::NAN;
        self.v___pxlblz_n = f64::NAN;
        self.v___pxlblz_o = f64::NAN;
        self.v___pxlblz_p = f64::NAN;
        self.v___pxlblz_u = f64::NAN;
        self.v___pxlblz_v = f64::NAN;
        self.v___pxlblz_w = f64::NAN;
        self.v___pxlblz_x = f64::NAN;
        self.v___pxlblz_y = f64::NAN;
        self.v___pxlblz_z = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v___pxlblz_bl = Buffer::zeros(2000.0);
        self.v___pxlblz_bm = Buffer::zeros(2000.0);
        self.v___pxlblz_bn = Buffer::zeros(2000.0);
        self.v___pxlblz_a = 0.0;
        self.v___pxlblz_Q = 2450.0;
        self.v___pxlblz_G = 2.45;
        self.v___pxlblz_C = 132.0;
        self.v___pxlblz_n = 1.0;
        self.v___pxlblz_P = 0.0;
        self.v___pxlblz_F = 0.5;
        self.v___pxlblz_O = 0.0;
        self.v___pxlblz_h = 0.0;
        self.v___pxlblz_g = 0.0;
        self.v___pxlblz_b = 0.0;
        self.v___pxlblz_o = 1.0;
        self.v___pxlblz_p = 1.0;
        self.v___pxlblz_m = 0.0;
        self.v___pxlblz_A = 0.0;
        self.v___pxlblz_B = 0.0;
        self.v___pxlblz_c = 1.0;
        self.v___pxlblz_d = 0.0;
        self.v___pxlblz_e = 0.0;
        self.v___pxlblz_f = 1.0;
        self.v___pxlblz_i = 0.0;
        self.v___pxlblz_j = 0.0;
        self.v___pxlblz_ag = 1.0;
        self.v___pxlblz_ah = 0.0;
        self.v___pxlblz_ai = 0.0;
        self.v___pxlblz_aj = 1.0;
        self.v___pxlblz_am = 0.0;
        self.v___pxlblz_an = 0.0;
        self.v___pxlblz_u = 1.0;
        self.v___pxlblz_v = 0.0;
        self.v___pxlblz_w = 0.0;
        self.v___pxlblz_x = 1.0;
        self.v___pxlblz_y = 0.0;
        self.v___pxlblz_z = 0.0;
        self.v___pxlblz_af = 0.1;
        self.v___pxlblz_aq = ((self.v___pxlblz_af) / (4.0));
        let _ = ({
            let arg_0: f64 = (-(0.5));
            let arg_1: f64 = (-(0.5));
            self.f___pxlblz_bb(arg_0, arg_1)
        });
        let _ = ({
            self.pb.set_perlin_wrap(3.0, 256.0, 256.0);
            f64::NAN
        });
        self.v___pxlblz_av = self.v___pxlblz_u;
        self.v___pxlblz_aw = self.v___pxlblz_v;
        self.v___pxlblz_ax = self.v___pxlblz_w;
        self.v___pxlblz_ay = self.v___pxlblz_x;
        self.v___pxlblz_az = self.v___pxlblz_y;
        self.v___pxlblz_aA = self.v___pxlblz_z;
        self.v___pxlblz_N = 0.0;
        self.v___pxlblz_aa = 0.0;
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
    fn f___pxlblz_X(&mut self) -> f64 {
        let mut v_l1954___pxlblz_H: f64 = f64::NAN;
        let mut v_l1954___pxlblz_I: f64 = f64::NAN;
        let mut v_l1954___pxlblz_J: f64 = f64::NAN;
        let mut v_l1954___pxlblz_K: f64 = f64::NAN;
        let mut v_l1954___pxlblz_L: f64 = f64::NAN;
        let mut v_l1954___pxlblz_M: f64 = f64::NAN;
        let mut v_l1954___pxlblz_R: f64 = f64::NAN;
        let mut v_l1954___pxlblz_S: f64 = f64::NAN;
        let mut v_l1954___pxlblz_T: f64 = f64::NAN;
        let mut v_l1954___pxlblz_U: f64 = f64::NAN;
        let mut v_l1954___pxlblz_V: f64 = f64::NAN;
        let mut v_l1954___pxlblz_W: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aB: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aC: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aD: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aE: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aF: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aG: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aH: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aI: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aJ: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aK: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aL: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aM: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aN: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aO: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aP: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aQ: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aR: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aS: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aT: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aU: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aV: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aW: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aX: f64 = f64::NAN;
        let mut v_l1954___pxlblz_aY: f64 = f64::NAN;
        let mut v_l1954___pxlblz_ak: f64 = f64::NAN;
        let mut v_l1954___pxlblz_al: f64 = f64::NAN;
        let mut v_l1954___pxlblz_l: f64 = f64::NAN;
        self.v___pxlblz_c = 1.0;
        self.v___pxlblz_d = 0.0;
        self.v___pxlblz_e = 0.0;
        self.v___pxlblz_f = 1.0;
        self.v___pxlblz_i = 0.0;
        self.v___pxlblz_j = 0.0;
        v_l1954___pxlblz_H = self.v___pxlblz_o;
        v_l1954___pxlblz_R = 0.0;
        v_l1954___pxlblz_S = 0.0;
        v_l1954___pxlblz_I = self.v___pxlblz_p;
        v_l1954___pxlblz_aH = ((0.5) - ((v_l1954___pxlblz_H) * (0.5)));
        v_l1954___pxlblz_aI = ((0.5) - ((v_l1954___pxlblz_I) * (0.5)));
        v_l1954___pxlblz_aB = (((v_l1954___pxlblz_H) * (self.v___pxlblz_c))
            + ((v_l1954___pxlblz_S) * (self.v___pxlblz_d)));
        v_l1954___pxlblz_aC = (((v_l1954___pxlblz_R) * (self.v___pxlblz_c))
            + ((v_l1954___pxlblz_I) * (self.v___pxlblz_d)));
        v_l1954___pxlblz_aD = (((v_l1954___pxlblz_H) * (self.v___pxlblz_e))
            + ((v_l1954___pxlblz_S) * (self.v___pxlblz_f)));
        v_l1954___pxlblz_aE = (((v_l1954___pxlblz_R) * (self.v___pxlblz_e))
            + ((v_l1954___pxlblz_I) * (self.v___pxlblz_f)));
        v_l1954___pxlblz_aF = ((((v_l1954___pxlblz_H) * (self.v___pxlblz_i))
            + ((v_l1954___pxlblz_S) * (self.v___pxlblz_j)))
            + (v_l1954___pxlblz_aH));
        v_l1954___pxlblz_aG = ((((v_l1954___pxlblz_R) * (self.v___pxlblz_i))
            + ((v_l1954___pxlblz_I) * (self.v___pxlblz_j)))
            + (v_l1954___pxlblz_aI));
        self.v___pxlblz_c = v_l1954___pxlblz_aB;
        self.v___pxlblz_d = v_l1954___pxlblz_aC;
        self.v___pxlblz_e = v_l1954___pxlblz_aD;
        self.v___pxlblz_f = v_l1954___pxlblz_aE;
        self.v___pxlblz_i = v_l1954___pxlblz_aF;
        self.v___pxlblz_j = v_l1954___pxlblz_aG;
        v_l1954___pxlblz_ak = f64::cos(((self.v___pxlblz_m) * (TAU)));
        v_l1954___pxlblz_al = f64::sin(((self.v___pxlblz_m) * (TAU)));
        v_l1954___pxlblz_J = v_l1954___pxlblz_ak;
        v_l1954___pxlblz_K = v_l1954___pxlblz_al;
        v_l1954___pxlblz_L = (-(v_l1954___pxlblz_al));
        v_l1954___pxlblz_M = v_l1954___pxlblz_ak;
        v_l1954___pxlblz_aP =
            (((0.5) - ((v_l1954___pxlblz_J) * (0.5))) - ((v_l1954___pxlblz_L) * (0.5)));
        v_l1954___pxlblz_aQ =
            (((0.5) - ((v_l1954___pxlblz_K) * (0.5))) - ((v_l1954___pxlblz_M) * (0.5)));
        v_l1954___pxlblz_aJ = (((v_l1954___pxlblz_J) * (self.v___pxlblz_c))
            + ((v_l1954___pxlblz_L) * (self.v___pxlblz_d)));
        v_l1954___pxlblz_aK = (((v_l1954___pxlblz_K) * (self.v___pxlblz_c))
            + ((v_l1954___pxlblz_M) * (self.v___pxlblz_d)));
        v_l1954___pxlblz_aL = (((v_l1954___pxlblz_J) * (self.v___pxlblz_e))
            + ((v_l1954___pxlblz_L) * (self.v___pxlblz_f)));
        v_l1954___pxlblz_aM = (((v_l1954___pxlblz_K) * (self.v___pxlblz_e))
            + ((v_l1954___pxlblz_M) * (self.v___pxlblz_f)));
        v_l1954___pxlblz_aN = ((((v_l1954___pxlblz_J) * (self.v___pxlblz_i))
            + ((v_l1954___pxlblz_L) * (self.v___pxlblz_j)))
            + (v_l1954___pxlblz_aP));
        v_l1954___pxlblz_aO = ((((v_l1954___pxlblz_K) * (self.v___pxlblz_i))
            + ((v_l1954___pxlblz_M) * (self.v___pxlblz_j)))
            + (v_l1954___pxlblz_aQ));
        self.v___pxlblz_c = v_l1954___pxlblz_aJ;
        self.v___pxlblz_d = v_l1954___pxlblz_aK;
        self.v___pxlblz_e = v_l1954___pxlblz_aL;
        self.v___pxlblz_f = v_l1954___pxlblz_aM;
        self.v___pxlblz_i = v_l1954___pxlblz_aN;
        self.v___pxlblz_j = v_l1954___pxlblz_aO;
        v_l1954___pxlblz_T = 1.0;
        v_l1954___pxlblz_U = 0.0;
        v_l1954___pxlblz_V = 0.0;
        v_l1954___pxlblz_W = 1.0;
        v_l1954___pxlblz_aX = self.v___pxlblz_A;
        v_l1954___pxlblz_aY = self.v___pxlblz_B;
        v_l1954___pxlblz_aR = (((v_l1954___pxlblz_T) * (self.v___pxlblz_c))
            + ((v_l1954___pxlblz_V) * (self.v___pxlblz_d)));
        v_l1954___pxlblz_aS = (((v_l1954___pxlblz_U) * (self.v___pxlblz_c))
            + ((v_l1954___pxlblz_W) * (self.v___pxlblz_d)));
        v_l1954___pxlblz_aT = (((v_l1954___pxlblz_T) * (self.v___pxlblz_e))
            + ((v_l1954___pxlblz_V) * (self.v___pxlblz_f)));
        v_l1954___pxlblz_aU = (((v_l1954___pxlblz_U) * (self.v___pxlblz_e))
            + ((v_l1954___pxlblz_W) * (self.v___pxlblz_f)));
        v_l1954___pxlblz_aV = ((((v_l1954___pxlblz_T) * (self.v___pxlblz_i))
            + ((v_l1954___pxlblz_V) * (self.v___pxlblz_j)))
            + (v_l1954___pxlblz_aX));
        v_l1954___pxlblz_aW = ((((v_l1954___pxlblz_U) * (self.v___pxlblz_i))
            + ((v_l1954___pxlblz_W) * (self.v___pxlblz_j)))
            + (v_l1954___pxlblz_aY));
        self.v___pxlblz_c = v_l1954___pxlblz_aR;
        self.v___pxlblz_d = v_l1954___pxlblz_aS;
        self.v___pxlblz_e = v_l1954___pxlblz_aT;
        self.v___pxlblz_f = v_l1954___pxlblz_aU;
        self.v___pxlblz_i = v_l1954___pxlblz_aV;
        self.v___pxlblz_j = v_l1954___pxlblz_aW;
        v_l1954___pxlblz_l = (((self.v___pxlblz_c) * (self.v___pxlblz_f))
            - ((self.v___pxlblz_d) * (self.v___pxlblz_e)));
        if pb::truth(
            (if (f64::abs(v_l1954___pxlblz_l)) < (1e-6) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l1954___pxlblz_l = (if pb::truth(
                (if (v_l1954___pxlblz_l) < (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                (-(1e-6))
            } else {
                1e-6
            });
        }
        self.v___pxlblz_ag = ((self.v___pxlblz_f) / (v_l1954___pxlblz_l));
        self.v___pxlblz_ah = ((-(self.v___pxlblz_d)) / (v_l1954___pxlblz_l));
        self.v___pxlblz_ai = ((-(self.v___pxlblz_e)) / (v_l1954___pxlblz_l));
        self.v___pxlblz_aj = ((self.v___pxlblz_c) / (v_l1954___pxlblz_l));
        self.v___pxlblz_am = ((((self.v___pxlblz_e) * (self.v___pxlblz_j))
            - ((self.v___pxlblz_f) * (self.v___pxlblz_i)))
            / (v_l1954___pxlblz_l));
        self.v___pxlblz_an = ((((self.v___pxlblz_d) * (self.v___pxlblz_i))
            - ((self.v___pxlblz_c) * (self.v___pxlblz_j)))
            / (v_l1954___pxlblz_l));
        f64::NAN
    }
    fn f___pxlblz_Y(&mut self, mut v_l6662_interval: f64) -> f64 {
        return (((self.v___pxlblz_G) / ((v_l6662_interval) * (65.536))) % (1.0));
        f64::NAN
    }
    fn f___pxlblz_aZ(&mut self, mut v_l6018_h: f64, mut v_l6018_s: f64, mut v_l6018_v: f64) -> f64 {
        let mut v_l6018_f: f64 = f64::NAN;
        let mut v_l6018_i: f64 = f64::NAN;
        let mut v_l6018_p: f64 = f64::NAN;
        v_l6018_h = ((v_l6018_h) + (self.v___pxlblz_P));
        v_l6018_h = ((v_l6018_h) - (f64::floor(v_l6018_h)));
        v_l6018_i = f64::floor(((v_l6018_h) * (6.0)));
        v_l6018_f = (((v_l6018_h) * (6.0)) - (v_l6018_i));
        v_l6018_p = ((v_l6018_v) * ((1.0) - (v_l6018_s)));
        if pb::truth((if (v_l6018_i) == (0.0) { 1.0 } else { 0.0 })) {
            self.v___pxlblz_h = v_l6018_v;
            self.v___pxlblz_g = ((v_l6018_v) * ((1.0) - (((1.0) - (v_l6018_f)) * (v_l6018_s))));
            self.v___pxlblz_b = v_l6018_p;
        } else {
            if pb::truth((if (v_l6018_i) == (1.0) { 1.0 } else { 0.0 })) {
                self.v___pxlblz_h = ((v_l6018_v) * ((1.0) - ((v_l6018_f) * (v_l6018_s))));
                self.v___pxlblz_g = v_l6018_v;
                self.v___pxlblz_b = v_l6018_p;
            } else {
                if pb::truth((if (v_l6018_i) == (2.0) { 1.0 } else { 0.0 })) {
                    self.v___pxlblz_h = v_l6018_p;
                    self.v___pxlblz_g = v_l6018_v;
                    self.v___pxlblz_b =
                        ((v_l6018_v) * ((1.0) - (((1.0) - (v_l6018_f)) * (v_l6018_s))));
                } else {
                    if pb::truth((if (v_l6018_i) == (3.0) { 1.0 } else { 0.0 })) {
                        self.v___pxlblz_h = v_l6018_p;
                        self.v___pxlblz_g = ((v_l6018_v) * ((1.0) - ((v_l6018_f) * (v_l6018_s))));
                        self.v___pxlblz_b = v_l6018_v;
                    } else {
                        if pb::truth((if (v_l6018_i) == (4.0) { 1.0 } else { 0.0 })) {
                            self.v___pxlblz_h =
                                ((v_l6018_v) * ((1.0) - (((1.0) - (v_l6018_f)) * (v_l6018_s))));
                            self.v___pxlblz_g = v_l6018_p;
                            self.v___pxlblz_b = v_l6018_v;
                        } else {
                            self.v___pxlblz_h = v_l6018_v;
                            self.v___pxlblz_g = v_l6018_p;
                            self.v___pxlblz_b =
                                ((v_l6018_v) * ((1.0) - ((v_l6018_f) * (v_l6018_s))));
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f___pxlblz_ae(&mut self, mut v_l6742_delta: f64) -> f64 {
        let mut v_l6742_scaledDelta: f64 = f64::NAN;
        let _ = self.f___pxlblz_X();
        v_l6742_scaledDelta = ((v_l6742_delta) * (self.v___pxlblz_F));
        self.v___pxlblz_Q = ((self.v___pxlblz_Q) + (v_l6742_scaledDelta));
        self.v___pxlblz_G = ((self.v___pxlblz_G) + ((v_l6742_scaledDelta) / (1000.0)));
        let _ = ({
            let arg_0: f64 = v_l6742_scaledDelta;
            self.f___pxlblz_ap(arg_0)
        });
        f64::NAN
    }
    fn f___pxlblz_ao(
        &mut self,
        mut v_l6946_index: f64,
        mut v_l6946_x: f64,
        mut v_l6946_y: f64,
    ) -> f64 {
        let mut v_l6946_effectInside: f64 = f64::NAN;
        let mut v_l6946_effectX: f64 = f64::NAN;
        let mut v_l6946_effectY: f64 = f64::NAN;
        let mut v_l6946_mappedIndex: f64 = f64::NAN;
        let mut v_l6946_mappedX: f64 = f64::NAN;
        let mut v_l6946_mappedY: f64 = f64::NAN;
        v_l6946_mappedIndex = v_l6946_index;
        v_l6946_mappedX = v_l6946_x;
        v_l6946_mappedY = v_l6946_y;
        if pb::truth(
            (if (self.v___pxlblz_O) >= (0.5) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l6946_mappedIndex = (((self.v___pxlblz_C) - (1.0)) - (v_l6946_index));
            v_l6946_mappedX = ((1.0) - (v_l6946_x));
        }
        v_l6946_effectX = ((((self.v___pxlblz_ag) * (v_l6946_mappedX))
            + ((self.v___pxlblz_ai) * (v_l6946_mappedY)))
            + (self.v___pxlblz_am));
        v_l6946_effectY = ((((self.v___pxlblz_ah) * (v_l6946_mappedX))
            + ((self.v___pxlblz_aj) * (v_l6946_mappedY)))
            + (self.v___pxlblz_an));
        v_l6946_effectInside = ({
            let __lhs = ({
                let __lhs = ({
                    let __lhs = (if (v_l6946_effectX) >= (0.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (v_l6946_effectX) <= (1.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    (if (v_l6946_effectY) >= (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            });
            if pb::truth(__lhs) {
                (if (v_l6946_effectY) <= (1.0) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        });
        v_l6946_mappedX = pb::clamp(v_l6946_effectX, 0.0, 1.0);
        v_l6946_mappedY = pb::clamp(v_l6946_effectY, 0.0, 1.0);
        let _ = ({
            let arg_0: f64 = v_l6946_mappedIndex;
            let arg_1: f64 = ({
                let arg_0: f64 = v_l6946_mappedX;
                let arg_1: f64 = v_l6946_mappedY;
                self.f___pxlblz_as(arg_0, arg_1)
            });
            let arg_2: f64 = ({
                let arg_0: f64 = v_l6946_mappedX;
                let arg_1: f64 = v_l6946_mappedY;
                self.f___pxlblz_at(arg_0, arg_1)
            });
            self.f___pxlblz_ba(arg_0, arg_1, arg_2)
        });
        self.v___pxlblz_h = ((self.v___pxlblz_h) * (self.v___pxlblz_n));
        self.v___pxlblz_g = ((self.v___pxlblz_g) * (self.v___pxlblz_n));
        self.v___pxlblz_b = ((self.v___pxlblz_b) * (self.v___pxlblz_n));
        if pb::truth(
            (if !pb::truth(v_l6946_effectInside) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f___pxlblz_ar();
        }
        f64::NAN
    }
    fn f___pxlblz_ap(&mut self, mut v_l7987_delta: f64) -> f64 {
        self.v___pxlblz_be = self.f___pxlblz_Y(0.2);
        self.v___pxlblz_bc = ((self.f___pxlblz_Y(10.0)) * (256.0));
        self.v___pxlblz_bd = ((self.f___pxlblz_Y(8.0)) * (256.0));
        f64::NAN
    }
    fn f___pxlblz_ar(&mut self) -> f64 {
        self.v___pxlblz_h = 0.0;
        self.v___pxlblz_g = 0.0;
        self.v___pxlblz_b = 0.0;
        f64::NAN
    }
    fn f___pxlblz_as(&mut self, mut v_l5171_x: f64, mut v_l5171_y: f64) -> f64 {
        return ((((self.v___pxlblz_u) * (v_l5171_x)) + ((self.v___pxlblz_w) * (v_l5171_y)))
            + (self.v___pxlblz_y));
        f64::NAN
    }
    fn f___pxlblz_at(&mut self, mut v_l5256_x: f64, mut v_l5256_y: f64) -> f64 {
        return ((((self.v___pxlblz_v) * (v_l5256_x)) + ((self.v___pxlblz_x) * (v_l5256_y)))
            + (self.v___pxlblz_z));
        f64::NAN
    }
    fn f___pxlblz_au(
        &mut self,
        mut v_l5341_a: f64,
        mut v_l5341_b: f64,
        mut v_l5341_c: f64,
        mut v_l5341_d: f64,
        mut v_l5341_tx: f64,
        mut v_l5341_ty: f64,
    ) -> f64 {
        let mut v_l5341_nextA: f64 = f64::NAN;
        let mut v_l5341_nextB: f64 = f64::NAN;
        let mut v_l5341_nextC: f64 = f64::NAN;
        let mut v_l5341_nextD: f64 = f64::NAN;
        let mut v_l5341_nextTx: f64 = f64::NAN;
        let mut v_l5341_nextTy: f64 = f64::NAN;
        v_l5341_nextA = (((v_l5341_a) * (self.v___pxlblz_u)) + ((v_l5341_c) * (self.v___pxlblz_v)));
        v_l5341_nextB = (((v_l5341_b) * (self.v___pxlblz_u)) + ((v_l5341_d) * (self.v___pxlblz_v)));
        v_l5341_nextC = (((v_l5341_a) * (self.v___pxlblz_w)) + ((v_l5341_c) * (self.v___pxlblz_x)));
        v_l5341_nextD = (((v_l5341_b) * (self.v___pxlblz_w)) + ((v_l5341_d) * (self.v___pxlblz_x)));
        v_l5341_nextTx = ((((v_l5341_a) * (self.v___pxlblz_y))
            + ((v_l5341_c) * (self.v___pxlblz_z)))
            + (v_l5341_tx));
        v_l5341_nextTy = ((((v_l5341_b) * (self.v___pxlblz_y))
            + ((v_l5341_d) * (self.v___pxlblz_z)))
            + (v_l5341_ty));
        self.v___pxlblz_u = v_l5341_nextA;
        self.v___pxlblz_v = v_l5341_nextB;
        self.v___pxlblz_w = v_l5341_nextC;
        self.v___pxlblz_x = v_l5341_nextD;
        self.v___pxlblz_y = v_l5341_nextTx;
        self.v___pxlblz_z = v_l5341_nextTy;
        f64::NAN
    }
    fn f___pxlblz_ba(
        &mut self,
        mut v_l8162_index: f64,
        mut v_l8162_x: f64,
        mut v_l8162_y: f64,
    ) -> f64 {
        self.v___pxlblz_bf = hypot(v_l8162_x, v_l8162_y);
        v_l8162_x = atan2(v_l8162_y, v_l8162_x);
        v_l8162_y = self.v___pxlblz_bf;
        self.v___pxlblz_k = ((1.0)
            - ({
                let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) = (
                    v_l8162_x,
                    ((v_l8162_y) - (self.v___pxlblz_bd)),
                    self.v___pxlblz_bc,
                    1.5,
                    0.25,
                    3.0,
                );
                self.pb
                    .perlin_turbulence(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
            }));
        self.v___pxlblz_k = max(
            pb::smoothstep(0.675, 1.0, self.v___pxlblz_k),
            ((1.0)
                - ((((v_l8162_y) * (self.v___pxlblz_k)) - (self.v___pxlblz_aq))
                    / (self.v___pxlblz_af))),
        );
        self.v___pxlblz_k = (((self.v___pxlblz_k) * (self.v___pxlblz_k)) * (self.v___pxlblz_k));
        let _ = ({
            let arg_0: f64 = ((self.v___pxlblz_be) - ((0.125) * (self.v___pxlblz_k)));
            let arg_1: f64 = (((6.5) * (v_l8162_y)) - (self.v___pxlblz_k));
            let arg_2: f64 = self.v___pxlblz_k;
            self.f___pxlblz_aZ(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f___pxlblz_bb(&mut self, mut v_l5802_x: f64, mut v_l5802_y: f64) -> f64 {
        let _ = ({
            let arg_4: f64 = v_l5802_x;
            let arg_5: f64 = v_l5802_y;
            self.f___pxlblz_au(1.0, 0.0, 0.0, 1.0, arg_4, arg_5)
        });
        f64::NAN
    }
    fn f___pxlblz_bj(&mut self) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) =
                (self.v___pxlblz_h, self.v___pxlblz_g, self.v___pxlblz_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f___pxlblz_bk(&mut self, mut v_l5937_r: f64, mut v_l5937_g: f64, mut v_l5937_b: f64) -> f64 {
        self.v___pxlblz_h = v_l5937_r;
        self.v___pxlblz_g = v_l5937_g;
        self.v___pxlblz_b = v_l5937_b;
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l9016_delta: f64) -> f64 {
        let mut v_l9016___pxlblz_bg: f64 = f64::NAN;
        v_l9016___pxlblz_bg = (if ((self.v___pxlblz_a) + ((v_l9016_delta) / (1000.0))) >= (40.0) {
            1.0
        } else {
            0.0
        });
        self.v___pxlblz_a = (((self.v___pxlblz_a) + ((v_l9016_delta) / (1000.0))) % (40.0));
        if pb::truth(v_l9016___pxlblz_bg) {
            self.v___pxlblz_u = self.v___pxlblz_av;
            self.v___pxlblz_v = self.v___pxlblz_aw;
            self.v___pxlblz_w = self.v___pxlblz_ax;
            self.v___pxlblz_x = self.v___pxlblz_ay;
            self.v___pxlblz_y = self.v___pxlblz_az;
            self.v___pxlblz_z = self.v___pxlblz_aA;
            self.v___pxlblz_Q = 2450.0;
            self.v___pxlblz_G = 2.45;
            v_l9016_delta = ((self.v___pxlblz_a) * (1000.0));
        }
        self.v___pxlblz_aa = 0.0;
        if pb::truth(
            (if (self.v___pxlblz_a) < (8.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v___pxlblz_N = 0.0;
            self.v___pxlblz_bi = (-(1.0));
            self.v___pxlblz_bh = 0.0;
            self.v___pxlblz_C = 2000.0;
            self.v___pxlblz_o = 1.0;
            self.v___pxlblz_p = 1.0;
            self.v___pxlblz_m = 0.0;
            self.v___pxlblz_A = 0.0;
            self.v___pxlblz_B = 0.0;
            self.v___pxlblz_n = 1.0;
            self.v___pxlblz_F = 0.5;
            let _ = ({
                let arg_0: f64 = v_l9016_delta;
                self.f___pxlblz_ae(arg_0)
            });
        } else {
            if pb::truth(
                (if (self.v___pxlblz_a) < (40.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v___pxlblz_N = 1.0;
                self.v___pxlblz_bi = (-(1.0));
                self.v___pxlblz_bh = 0.0;
                self.v___pxlblz_C = 2000.0;
                self.v___pxlblz_o = 1.0;
                self.v___pxlblz_p = 1.0;
                self.v___pxlblz_m = 0.0;
                self.v___pxlblz_A = 0.0;
                self.v___pxlblz_B = 0.0;
                self.v___pxlblz_n = 1.0;
                self.v___pxlblz_F = 0.5;
                self.v___pxlblz_F = (if pb::truth(
                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    0.5
                } else {
                    (if pb::truth(
                        (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (4000.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        ((0.5)
                            + (((0.0)
                                * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) - (0.0)))
                                / (4000.0)))
                    } else {
                        (if pb::truth(
                            (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (16000.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            ((0.5)
                                + ((1.25)
                                    * ((((((((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                        + (0.0))
                                        - (4000.0))
                                        / (12000.0))
                                        * (((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                            + (0.0))
                                            - (4000.0)))
                                        / (12000.0))
                                        * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                            - (4000.0)))
                                        / (12000.0))))
                        } else {
                            (if pb::truth(
                                (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (20000.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                ((1.75)
                                    + (((0.0)
                                        * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                            - (16000.0)))
                                        / (4000.0)))
                            } else {
                                (if pb::truth(
                                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                        < (24000.0)
                                    {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    ((1.75)
                                        + ((-(1.75))
                                            * ((1.0)
                                                - ((((1.0)
                                                    - ((((((self.v___pxlblz_a) - (8.0))
                                                        * (1000.0))
                                                        + (0.0))
                                                        - (20000.0))
                                                        / (4000.0)))
                                                    * ((1.0)
                                                        - ((((((self.v___pxlblz_a)
                                                            - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            - (20000.0))
                                                            / (4000.0))))
                                                    * ((1.0)
                                                        - ((((((self.v___pxlblz_a) - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            - (20000.0))
                                                            / (4000.0)))))))
                                } else {
                                    0.0
                                })
                            })
                        })
                    })
                });
                self.v___pxlblz_m = (if pb::truth(
                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    0.0
                } else {
                    (if pb::truth(
                        (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (16000.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        ((0.0)
                            + ((0.75)
                                * ((((((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                    - (0.0))
                                    / (16000.0))
                                    * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                        - (0.0)))
                                    / (16000.0))))
                    } else {
                        (if pb::truth(
                            (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (20000.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            ((0.75)
                                + (((0.375)
                                    * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                        - (16000.0)))
                                    / (4000.0)))
                        } else {
                            (if pb::truth(
                                (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (24000.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                ((1.125)
                                    + ((0.125)
                                        * ((1.0)
                                            - ((((1.0)
                                                - ((((((self.v___pxlblz_a) - (8.0))
                                                    * (1000.0))
                                                    + (0.0))
                                                    - (20000.0))
                                                    / (4000.0)))
                                                * ((1.0)
                                                    - ((((((self.v___pxlblz_a) - (8.0))
                                                        * (1000.0))
                                                        + (0.0))
                                                        - (20000.0))
                                                        / (4000.0))))
                                                * ((1.0)
                                                    - ((((((self.v___pxlblz_a) - (8.0))
                                                        * (1000.0))
                                                        + (0.0))
                                                        - (20000.0))
                                                        / (4000.0)))))))
                            } else {
                                1.25
                            })
                        })
                    })
                });
                self.v___pxlblz_o = (if pb::truth(
                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    1.0
                } else {
                    (if pb::truth(
                        (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (4000.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        ((1.0)
                            + ((0.44999999999999996)
                                * ((((((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                    - (0.0))
                                    / (4000.0))
                                    * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                        - (0.0)))
                                    / (4000.0))))
                    } else {
                        1.45
                    })
                });
                self.v___pxlblz_p = (if pb::truth(
                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    1.0
                } else {
                    (if pb::truth(
                        (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (4000.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        ((1.0)
                            + ((0.44999999999999996)
                                * ((((((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                    - (0.0))
                                    / (4000.0))
                                    * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                        - (0.0)))
                                    / (4000.0))))
                    } else {
                        1.45
                    })
                });
                let _ = ({
                    let arg_0: f64 = v_l9016_delta;
                    self.f___pxlblz_ae(arg_0)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l11775_index: f64,
        mut v_l11775_x: f64,
        mut v_l11775_y: f64,
    ) -> f64 {
        let mut v_l11775___pxlblz_D: f64 = f64::NAN;
        let mut v_l11775___pxlblz_E: f64 = f64::NAN;
        let mut v_l11775___pxlblz_Z: f64 = f64::NAN;
        let mut v_l11775___pxlblz_ab: f64 = f64::NAN;
        let mut v_l11775___pxlblz_ac: f64 = f64::NAN;
        let mut v_l11775___pxlblz_ad: f64 = f64::NAN;
        let mut v_l11775___pxlblz_q: f64 = f64::NAN;
        let mut v_l11775___pxlblz_r: f64 = f64::NAN;
        let mut v_l11775___pxlblz_s: f64 = f64::NAN;
        let mut v_l11775___pxlblz_t: f64 = f64::NAN;
        if pb::truth(
            (if (self.v___pxlblz_N) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth(
                (if (self.v___pxlblz_aa) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                v_l11775___pxlblz_Z = 0.0;
                v_l11775___pxlblz_ac = pb::clamp(v_l11775_x, 0.0, 1.0);
                v_l11775___pxlblz_ad = pb::clamp(v_l11775_y, 0.0, 1.0);
                if pb::truth(
                    (if (v_l11775___pxlblz_Z) == (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l11775___pxlblz_t = f64::ceil(f64::sqrt(132.0));
                    v_l11775___pxlblz_D = v_l11775___pxlblz_ac;
                    v_l11775___pxlblz_E = v_l11775___pxlblz_ad;
                    v_l11775___pxlblz_ab = min(
                        ((132.0) - (1.0)),
                        (((f64::floor(((v_l11775___pxlblz_E) * (v_l11775___pxlblz_t))))
                            * (v_l11775___pxlblz_t))
                            + (f64::floor(((v_l11775___pxlblz_D) * (v_l11775___pxlblz_t))))),
                    );
                    v_l11775___pxlblz_s = 0.0;
                    v_l11775___pxlblz_r = 0.0;
                    v_l11775___pxlblz_q = 0.0;
                    self.v___pxlblz_n = 1.0;
                    self.v___pxlblz_P = 0.0;
                    self.v___pxlblz_O = 0.0;
                    self.v___pxlblz_o = 1.0;
                    self.v___pxlblz_p = 1.0;
                    self.v___pxlblz_m = 0.0;
                    self.v___pxlblz_A = 0.0;
                    self.v___pxlblz_B = 0.0;
                    let _ = self.f___pxlblz_X();
                    self.v___pxlblz_C = 132.0;
                    let _ = ({
                        let arg_0: f64 = v_l11775___pxlblz_ab;
                        let arg_1: f64 = v_l11775___pxlblz_D;
                        let arg_2: f64 = v_l11775___pxlblz_E;
                        self.f___pxlblz_ao(arg_0, arg_1, arg_2)
                    });
                    v_l11775___pxlblz_s =
                        (((self.v___pxlblz_h) * (1.0)) + ((v_l11775___pxlblz_s) * ((1.0) - (1.0))));
                    v_l11775___pxlblz_r =
                        (((self.v___pxlblz_g) * (1.0)) + ((v_l11775___pxlblz_r) * ((1.0) - (1.0))));
                    v_l11775___pxlblz_q =
                        (((self.v___pxlblz_b) * (1.0)) + ((v_l11775___pxlblz_q) * ((1.0) - (1.0))));
                    let _ = ({
                        self.pb.rgb(
                            v_l11775___pxlblz_s,
                            v_l11775___pxlblz_r,
                            v_l11775___pxlblz_q,
                        );
                        f64::NAN
                    });
                    return f64::NAN;
                }
            }
        } else {
            if pb::truth(
                (if (self.v___pxlblz_N) == (1.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                if pb::truth(
                    (if (self.v___pxlblz_aa) == (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l11775___pxlblz_Z = 0.0;
                    v_l11775___pxlblz_ac = pb::clamp(v_l11775_x, 0.0, 1.0);
                    v_l11775___pxlblz_ad = pb::clamp(v_l11775_y, 0.0, 1.0);
                    if pb::truth(
                        (if (v_l11775___pxlblz_Z) == (0.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l11775___pxlblz_t = f64::ceil(f64::sqrt(132.0));
                        v_l11775___pxlblz_D = v_l11775___pxlblz_ac;
                        v_l11775___pxlblz_E = v_l11775___pxlblz_ad;
                        v_l11775___pxlblz_ab = min(
                            ((132.0) - (1.0)),
                            (((f64::floor(((v_l11775___pxlblz_E) * (v_l11775___pxlblz_t))))
                                * (v_l11775___pxlblz_t))
                                + (f64::floor(((v_l11775___pxlblz_D) * (v_l11775___pxlblz_t))))),
                        );
                        v_l11775___pxlblz_s = 0.0;
                        v_l11775___pxlblz_r = 0.0;
                        v_l11775___pxlblz_q = 0.0;
                        self.v___pxlblz_n = (if pb::truth(
                            (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            1.0
                        } else {
                            (if pb::truth(
                                (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (15900.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                ((1.0)
                                    + (((0.0)
                                        * (((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                            - (0.0)))
                                        / (15900.0)))
                            } else {
                                (if pb::truth(
                                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                        < (16000.0)
                                    {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    ((1.0)
                                        + ((-(0.95))
                                            * ((1.0)
                                                - ((((1.0)
                                                    - ((((((self.v___pxlblz_a) - (8.0))
                                                        * (1000.0))
                                                        + (0.0))
                                                        - (15900.0))
                                                        / (100.0)))
                                                    * ((1.0)
                                                        - ((((((self.v___pxlblz_a)
                                                            - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            - (15900.0))
                                                            / (100.0))))
                                                    * ((1.0)
                                                        - ((((((self.v___pxlblz_a) - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            - (15900.0))
                                                            / (100.0)))))))
                                } else {
                                    (if pb::truth(
                                        (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                            < (16150.0)
                                        {
                                            1.0
                                        } else {
                                            0.0
                                        }),
                                    ) {
                                        ((0.05)
                                            + (((0.0)
                                                * (((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                                    + (0.0))
                                                    - (16000.0)))
                                                / (150.0)))
                                    } else {
                                        (if pb::truth(
                                            (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                                < (16650.0)
                                            {
                                                1.0
                                            } else {
                                                0.0
                                            }),
                                        ) {
                                            ((0.05)
                                                + ((0.95)
                                                    * (if pb::truth(
                                                        (if ((((((self.v___pxlblz_a) - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            - (16150.0))
                                                            / (500.0))
                                                            < (0.5)
                                                        {
                                                            1.0
                                                        } else {
                                                            0.0
                                                        }),
                                                    ) {
                                                        ((0.5)
                                                            * ((1.0)
                                                                - (f64::cos(
                                                                    (((((2.0)
                                                                        * (((((self
                                                                            .v___pxlblz_a)
                                                                            - (8.0))
                                                                            * (1000.0))
                                                                            + (0.0))
                                                                            - (16150.0)))
                                                                        / (500.0))
                                                                        * (PI))
                                                                        / (2.0)),
                                                                ))))
                                                    } else {
                                                        ((1.0)
                                                            - ((0.5)
                                                                * ((1.0)
                                                                    - (f64::cos(
                                                                        ((((2.0)
                                                                            * ((1.0)
                                                                                - ((((((self
                                                                                    .v___pxlblz_a)
                                                                                    - (8.0))
                                                                                    * (1000.0))
                                                                                    + (0.0))
                                                                                    - (16150.0))
                                                                                    / (500.0))))
                                                                            * (PI))
                                                                            / (2.0)),
                                                                    )))))
                                                    })))
                                        } else {
                                            (if pb::truth(
                                                (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                                    + (0.0))
                                                    < (16900.0)
                                                {
                                                    1.0
                                                } else {
                                                    0.0
                                                }),
                                            ) {
                                                ((1.0)
                                                    + (((0.0)
                                                        * (((((self.v___pxlblz_a) - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            - (16650.0)))
                                                        / (250.0)))
                                            } else {
                                                (if pb::truth(
                                                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                                        + (0.0))
                                                        < (17000.0)
                                                    {
                                                        1.0
                                                    } else {
                                                        0.0
                                                    }),
                                                ) {
                                                    ((1.0)
                                                        + ((-(0.95))
                                                            * ((1.0)
                                                                - ((((1.0)
                                                                    - ((((((self
                                                                        .v___pxlblz_a)
                                                                        - (8.0))
                                                                        * (1000.0))
                                                                        + (0.0))
                                                                        - (16900.0))
                                                                        / (100.0)))
                                                                    * ((1.0)
                                                                        - ((((((self.v___pxlblz_a)
                                                                            - (8.0))
                                                                            * (1000.0))
                                                                            + (0.0))
                                                                            - (16900.0))
                                                                            / (100.0))))
                                                                    * ((1.0)
                                                                        - ((((((self
                                                                            .v___pxlblz_a)
                                                                            - (8.0))
                                                                            * (1000.0))
                                                                            + (0.0))
                                                                            - (16900.0))
                                                                            / (100.0)))))))
                                                } else {
                                                    (if pb::truth(
                                                        (if ((((self.v___pxlblz_a) - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            < (17150.0)
                                                        {
                                                            1.0
                                                        } else {
                                                            0.0
                                                        }),
                                                    ) {
                                                        ((0.05)
                                                            + (((0.0)
                                                                * (((((self.v___pxlblz_a)
                                                                    - (8.0))
                                                                    * (1000.0))
                                                                    + (0.0))
                                                                    - (17000.0)))
                                                                / (150.0)))
                                                    } else {
                                                        (if pb::truth(
                                                            (if ((((self.v___pxlblz_a) - (8.0))
                                                                * (1000.0))
                                                                + (0.0))
                                                                < (17650.0)
                                                            {
                                                                1.0
                                                            } else {
                                                                0.0
                                                            }),
                                                        ) {
                                                            ((0.05)
                                                                + ((0.95)
                                                                    * (if pb::truth(
                                                                        (if ((((((self
                                                                            .v___pxlblz_a)
                                                                            - (8.0))
                                                                            * (1000.0))
                                                                            + (0.0))
                                                                            - (17150.0))
                                                                            / (500.0))
                                                                            < (0.5)
                                                                        {
                                                                            1.0
                                                                        } else {
                                                                            0.0
                                                                        }),
                                                                    ) {
                                                                        ((0.5) * (((1.0) - (f64::cos(((((((((2.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (17150.0))))) / (500.0))) * (PI))) / (2.0)))))))
                                                                    } else {
                                                                        ((1.0) - (((0.5) * (((1.0) - (f64::cos(((((((2.0) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (17150.0))) / (500.0))))))) * (PI))) / (2.0)))))))))
                                                                    })))
                                                        } else {
                                                            (if pb::truth(
                                                                (if ((((self.v___pxlblz_a)
                                                                    - (8.0))
                                                                    * (1000.0))
                                                                    + (0.0))
                                                                    < (17900.0)
                                                                {
                                                                    1.0
                                                                } else {
                                                                    0.0
                                                                }),
                                                            ) {
                                                                ((1.0)
                                                                    + (((0.0)
                                                                        * (((((self
                                                                            .v___pxlblz_a)
                                                                            - (8.0))
                                                                            * (1000.0))
                                                                            + (0.0))
                                                                            - (17650.0)))
                                                                        / (250.0)))
                                                            } else {
                                                                (if pb::truth(
                                                                    (if ((((self.v___pxlblz_a)
                                                                        - (8.0))
                                                                        * (1000.0))
                                                                        + (0.0))
                                                                        < (18000.0)
                                                                    {
                                                                        1.0
                                                                    } else {
                                                                        0.0
                                                                    }),
                                                                ) {
                                                                    ((1.0) + ((((-(0.95))) * (((1.0) - (((((((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (17900.0))) / (100.0))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (17900.0))) / (100.0))))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (17900.0))) / (100.0))))))))))))
                                                                } else {
                                                                    (if pb::truth(
                                                                        (if ((((self
                                                                            .v___pxlblz_a)
                                                                            - (8.0))
                                                                            * (1000.0))
                                                                            + (0.0))
                                                                            < (18150.0)
                                                                        {
                                                                            1.0
                                                                        } else {
                                                                            0.0
                                                                        }),
                                                                    ) {
                                                                        ((0.05)
                                                                            + (((0.0)
                                                                                * (((((self
                                                                                    .v___pxlblz_a)
                                                                                    - (8.0))
                                                                                    * (1000.0))
                                                                                    + (0.0))
                                                                                    - (18000.0)))
                                                                                / (150.0)))
                                                                    } else {
                                                                        (if pb::truth(
                                                                            (if ((((self
                                                                                .v___pxlblz_a)
                                                                                - (8.0))
                                                                                * (1000.0))
                                                                                + (0.0))
                                                                                < (18650.0)
                                                                            {
                                                                                1.0
                                                                            } else {
                                                                                0.0
                                                                            }),
                                                                        ) {
                                                                            ((0.05) + (((0.95) * ((if pb::truth((if (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (18150.0))) / (500.0))) < (0.5) { 1.0 } else { 0.0 })){((0.5) * (((1.0) - (f64::cos(((((((((2.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (18150.0))))) / (500.0))) * (PI))) / (2.0)))))))}else{((1.0) - (((0.5) * (((1.0) - (f64::cos(((((((2.0) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (18150.0))) / (500.0))))))) * (PI))) / (2.0)))))))))})))))
                                                                        } else {
                                                                            (if pb::truth(
                                                                                (if ((((self
                                                                                    .v___pxlblz_a)
                                                                                    - (8.0))
                                                                                    * (1000.0))
                                                                                    + (0.0))
                                                                                    < (18900.0)
                                                                                {
                                                                                    1.0
                                                                                } else {
                                                                                    0.0
                                                                                }),
                                                                            ) {
                                                                                ((1.0) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (18650.0))))) / (250.0))))
                                                                            } else {
                                                                                (if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (19000.0) { 1.0 } else { 0.0 })){((1.0) + ((((-(0.95))) * (((1.0) - (((((((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (18900.0))) / (100.0))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (18900.0))) / (100.0))))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (18900.0))) / (100.0))))))))))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (19150.0) { 1.0 } else { 0.0 })){((0.05) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19000.0))))) / (150.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (19650.0) { 1.0 } else { 0.0 })){((0.05) + (((0.95) * ((if pb::truth((if (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19150.0))) / (500.0))) < (0.5) { 1.0 } else { 0.0 })){((0.5) * (((1.0) - (f64::cos(((((((((2.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19150.0))))) / (500.0))) * (PI))) / (2.0)))))))}else{((1.0) - (((0.5) * (((1.0) - (f64::cos(((((((2.0) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19150.0))) / (500.0))))))) * (PI))) / (2.0)))))))))})))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (19900.0) { 1.0 } else { 0.0 })){((1.0) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19650.0))))) / (250.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (20000.0) { 1.0 } else { 0.0 })){((1.0) + ((((-(0.95))) * (((1.0) - (((((((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19900.0))) / (100.0))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19900.0))) / (100.0))))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (19900.0))) / (100.0))))))))))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (20150.0) { 1.0 } else { 0.0 })){((0.05) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20000.0))))) / (150.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (20650.0) { 1.0 } else { 0.0 })){((0.05) + (((0.95) * ((if pb::truth((if (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20150.0))) / (500.0))) < (0.5) { 1.0 } else { 0.0 })){((0.5) * (((1.0) - (f64::cos(((((((((2.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20150.0))))) / (500.0))) * (PI))) / (2.0)))))))}else{((1.0) - (((0.5) * (((1.0) - (f64::cos(((((((2.0) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20150.0))) / (500.0))))))) * (PI))) / (2.0)))))))))})))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (20900.0) { 1.0 } else { 0.0 })){((1.0) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20650.0))))) / (250.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (21000.0) { 1.0 } else { 0.0 })){((1.0) + ((((-(0.85))) * (((1.0) - (((((((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20900.0))) / (100.0))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20900.0))) / (100.0))))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (20900.0))) / (100.0))))))))))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (21150.0) { 1.0 } else { 0.0 })){((0.15) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (21000.0))))) / (150.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (21650.0) { 1.0 } else { 0.0 })){((0.15) + (((0.85) * ((if pb::truth((if (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (21150.0))) / (500.0))) < (0.5) { 1.0 } else { 0.0 })){((0.5) * (((1.0) - (f64::cos(((((((((2.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (21150.0))))) / (500.0))) * (PI))) / (2.0)))))))}else{((1.0) - (((0.5) * (((1.0) - (f64::cos(((((((2.0) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (21150.0))) / (500.0))))))) * (PI))) / (2.0)))))))))})))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (22100.0) { 1.0 } else { 0.0 })){((1.0) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (21650.0))))) / (450.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (22200.0) { 1.0 } else { 0.0 })){((1.0) + ((((-(0.7))) * (((1.0) - (((((((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22100.0))) / (100.0))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22100.0))) / (100.0))))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22100.0))) / (100.0))))))))))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (22350.0) { 1.0 } else { 0.0 })){((0.3) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22200.0))))) / (150.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (22850.0) { 1.0 } else { 0.0 })){((0.3) + (((0.7) * ((if pb::truth((if (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22350.0))) / (500.0))) < (0.5) { 1.0 } else { 0.0 })){((0.5) * (((1.0) - (f64::cos(((((((((2.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22350.0))))) / (500.0))) * (PI))) / (2.0)))))))}else{((1.0) - (((0.5) * (((1.0) - (f64::cos(((((((2.0) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22350.0))) / (500.0))))))) * (PI))) / (2.0)))))))))})))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (23400.0) { 1.0 } else { 0.0 })){((1.0) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (22850.0))))) / (550.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (23500.0) { 1.0 } else { 0.0 })){((1.0) + ((((-(0.5))) * (((1.0) - (((((((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (23400.0))) / (100.0))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (23400.0))) / (100.0))))))) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (23400.0))) / (100.0))))))))))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (23600.0) { 1.0 } else { 0.0 })){((0.5) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (23500.0))))) / (100.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (24000.0) { 1.0 } else { 0.0 })){((0.5) + (((0.5) * ((if pb::truth((if (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (23600.0))) / (400.0))) < (0.5) { 1.0 } else { 0.0 })){((0.5) * (((1.0) - (f64::cos(((((((((2.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (23600.0))))) / (400.0))) * (PI))) / (2.0)))))))}else{((1.0) - (((0.5) * (((1.0) - (f64::cos(((((((2.0) * (((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (23600.0))) / (400.0))))))) * (PI))) / (2.0)))))))))})))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (27000.0) { 1.0 } else { 0.0 })){((1.0) + (((((0.0) * (((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (24000.0))))) / (3000.0))))}else{(if pb::truth((if (((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) < (28000.0) { 1.0 } else { 0.0 })){((1.0) + ((((-(1.0))) * (((1.0) - (((1.0) - (f64::cos(((((((1.0) - (((((((((((self.v___pxlblz_a) - (8.0))) * (1000.0))) + (0.0))) - (27000.0))) / (1000.0))))) * (PI))) / (2.0)))))))))))}else{0.0})})})})})})})})})})})})})})})})})})})})})
                                                                            })
                                                                        })
                                                                    })
                                                                })
                                                            })
                                                        })
                                                    })
                                                })
                                            })
                                        })
                                    })
                                })
                            })
                        });
                        self.v___pxlblz_P = 0.0;
                        self.v___pxlblz_O = 0.0;
                        self.v___pxlblz_o = 1.0;
                        self.v___pxlblz_p = 1.0;
                        self.v___pxlblz_m = 0.0;
                        self.v___pxlblz_A = 0.0;
                        self.v___pxlblz_B = 0.0;
                        self.v___pxlblz_m = (if pb::truth(
                            (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            0.0
                        } else {
                            (if pb::truth(
                                (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (16000.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                ((0.0)
                                    + ((0.75)
                                        * ((((((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                            + (0.0))
                                            - (0.0))
                                            / (16000.0))
                                            * (((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                                + (0.0))
                                                - (0.0)))
                                            / (16000.0))))
                            } else {
                                (if pb::truth(
                                    (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                        < (20000.0)
                                    {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    ((0.75)
                                        + (((0.375)
                                            * (((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                                + (0.0))
                                                - (16000.0)))
                                            / (4000.0)))
                                } else {
                                    (if pb::truth(
                                        (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0))
                                            < (24000.0)
                                        {
                                            1.0
                                        } else {
                                            0.0
                                        }),
                                    ) {
                                        ((1.125)
                                            + ((0.125)
                                                * ((1.0)
                                                    - ((((1.0)
                                                        - ((((((self.v___pxlblz_a)
                                                            - (8.0))
                                                            * (1000.0))
                                                            + (0.0))
                                                            - (20000.0))
                                                            / (4000.0)))
                                                        * ((1.0)
                                                            - ((((((self.v___pxlblz_a)
                                                                - (8.0))
                                                                * (1000.0))
                                                                + (0.0))
                                                                - (20000.0))
                                                                / (4000.0))))
                                                        * ((1.0)
                                                            - ((((((self.v___pxlblz_a)
                                                                - (8.0))
                                                                * (1000.0))
                                                                + (0.0))
                                                                - (20000.0))
                                                                / (4000.0)))))))
                                    } else {
                                        1.25
                                    })
                                })
                            })
                        });
                        self.v___pxlblz_o = (if pb::truth(
                            (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            1.0
                        } else {
                            (if pb::truth(
                                (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (4000.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                ((1.0)
                                    + ((0.44999999999999996)
                                        * ((((((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                            + (0.0))
                                            - (0.0))
                                            / (4000.0))
                                            * (((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                                + (0.0))
                                                - (0.0)))
                                            / (4000.0))))
                            } else {
                                1.45
                            })
                        });
                        self.v___pxlblz_p = (if pb::truth(
                            (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) <= (0.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            1.0
                        } else {
                            (if pb::truth(
                                (if ((((self.v___pxlblz_a) - (8.0)) * (1000.0)) + (0.0)) < (4000.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                ((1.0)
                                    + ((0.44999999999999996)
                                        * ((((((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                            + (0.0))
                                            - (0.0))
                                            / (4000.0))
                                            * (((((self.v___pxlblz_a) - (8.0)) * (1000.0))
                                                + (0.0))
                                                - (0.0)))
                                            / (4000.0))))
                            } else {
                                1.45
                            })
                        });
                        let _ = self.f___pxlblz_X();
                        self.v___pxlblz_C = 132.0;
                        let _ = ({
                            let arg_0: f64 = v_l11775___pxlblz_ab;
                            let arg_1: f64 = v_l11775___pxlblz_D;
                            let arg_2: f64 = v_l11775___pxlblz_E;
                            self.f___pxlblz_ao(arg_0, arg_1, arg_2)
                        });
                        v_l11775___pxlblz_s = (((self.v___pxlblz_h) * (1.0))
                            + ((v_l11775___pxlblz_s) * ((1.0) - (1.0))));
                        v_l11775___pxlblz_r = (((self.v___pxlblz_g) * (1.0))
                            + ((v_l11775___pxlblz_r) * ((1.0) - (1.0))));
                        v_l11775___pxlblz_q = (((self.v___pxlblz_b) * (1.0))
                            + ((v_l11775___pxlblz_q) * ((1.0) - (1.0))));
                        let _ = ({
                            self.pb.rgb(
                                v_l11775___pxlblz_s,
                                v_l11775___pxlblz_r,
                                v_l11775___pxlblz_q,
                            );
                            f64::NAN
                        });
                        return f64::NAN;
                    }
                }
            }
        }
        let _ = ({
            self.pb.rgb(0.0, 0.0, 0.0);
            f64::NAN
        });
        f64::NAN
    }
}
