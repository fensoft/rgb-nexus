// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/JQd3rFSF9waCn843M
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: efc7e4ca1b60e977fae4c95c898ff0c631b6faf788e19e03c3ad59b6a76f107c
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
    id: "pixelblaze:efc7e4ca1b60e977fae4c95c898ff0c631b6faf788e19e03c3ad59b6a76f107c",
    name: "Bouncy Boxes",
    source: "Pixelblaze",
    sha256: Some("efc7e4ca1b60e977fae4c95c898ff0c631b6faf788e19e03c3ad59b6a76f107c"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Glitch Rate", "number", 0, 100, 50),
        Parameter::new("pb1", "Glitch Brightness", "number", 0, 100, 50),
        Parameter::new("pb2", "Glitch Sat", "number", 0, 100, 50),
        Parameter::new("pb3", "Tear Chance", "number", 0, 100, 50),
        Parameter::new("pb4", "Tear Frames Per Sec", "number", 0, 100, 50),
        Parameter::new("pb5", "Tear Brightness", "number", 0, 100, 50),
        Parameter::new("pb6", "Tear Sat", "number", 0, 100, 50),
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
    v_A: f64,
    v_S: f64,
    v_W: f64,
    v_adx: f64,
    v_ady: f64,
    v_around: f64,
    v_ax: f64,
    v_ax0: f64,
    v_ax1: f64,
    v_ax2: f64,
    v_ax3: f64,
    v_axi: f64,
    v_axj: f64,
    v_bestV: f64,
    v_bottom: f64,
    v_corr: f64,
    v_cx: f64,
    v_cxi: f64,
    v_cxj: f64,
    v_cy: f64,
    v_cyi: f64,
    v_cyj: f64,
    v_d: f64,
    v_dist: f64,
    v_dt: f64,
    v_dx: f64,
    v_dxs: f64,
    v_dxw: f64,
    v_dy: f64,
    v_gAmt: f64,
    v_gFrame: f64,
    v_gHue: f64,
    v_glitchRate: f64,
    v_glitchSat: f64,
    v_glitchVal: f64,
    v_h: f64,
    v_h0: f64,
    v_h1: f64,
    v_h2: f64,
    v_h3: f64,
    v_hue: f64,
    v_hy: f64,
    v_hy0: f64,
    v_hy1: f64,
    v_hy2: f64,
    v_hy3: f64,
    v_hyi: f64,
    v_hyj: f64,
    v_ix: f64,
    v_iy: f64,
    v_jImp: f64,
    v_k: f64,
    v_left: f64,
    v_maxH: f64,
    v_nx: f64,
    v_ny: f64,
    v_pen: f64,
    v_posPercent: f64,
    v_posSlop: f64,
    v_px: f64,
    v_pxBase: f64,
    v_pxx: f64,
    v_py: f64,
    v_r: f64,
    v_r0: f64,
    v_r1: f64,
    v_r2: f64,
    v_rMax: f64,
    v_restitution: f64,
    v_right: f64,
    v_rowPick: f64,
    v_rr: f64,
    v_rs: f64,
    v_rvx: f64,
    v_rvy: f64,
    v_s: f64,
    v_soft: f64,
    v_solverIters: f64,
    v_sp: f64,
    v_sparkle: f64,
    v_streak: f64,
    v_streakCenter: f64,
    v_t: f64,
    v_targetSpeed: f64,
    v_tearAmt: f64,
    v_tearChance: f64,
    v_tearFrame: f64,
    v_tearFramesPerSec: f64,
    v_tearHue: f64,
    v_tearHue0: f64,
    v_tearHue1: f64,
    v_tearHue2: f64,
    v_tearMaxShift: f64,
    v_tearOn: f64,
    v_tearOn0: f64,
    v_tearOn1: f64,
    v_tearOn2: f64,
    v_tearRow0: f64,
    v_tearRow1: f64,
    v_tearRow2: f64,
    v_tearSat: f64,
    v_tearShift: f64,
    v_tearShift0: f64,
    v_tearShift1: f64,
    v_tearShift2: f64,
    v_tearVal: f64,
    v_top: f64,
    v_total: f64,
    v_v0: f64,
    v_v1: f64,
    v_v2: f64,
    v_v3: f64,
    v_val: f64,
    v_velN: f64,
    v_vx: f64,
    v_vx0: f64,
    v_vx1: f64,
    v_vx2: f64,
    v_vx3: f64,
    v_vxi: f64,
    v_vxj: f64,
    v_vy: f64,
    v_vy0: f64,
    v_vy1: f64,
    v_vy2: f64,
    v_vy3: f64,
    v_vyi: f64,
    v_vyj: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_A = f64::NAN;
        self.v_S = f64::NAN;
        self.v_W = f64::NAN;
        self.v_adx = f64::NAN;
        self.v_ady = f64::NAN;
        self.v_around = f64::NAN;
        self.v_ax = f64::NAN;
        self.v_ax0 = f64::NAN;
        self.v_ax1 = f64::NAN;
        self.v_ax2 = f64::NAN;
        self.v_ax3 = f64::NAN;
        self.v_axi = f64::NAN;
        self.v_axj = f64::NAN;
        self.v_bestV = f64::NAN;
        self.v_bottom = f64::NAN;
        self.v_corr = f64::NAN;
        self.v_cx = f64::NAN;
        self.v_cxi = f64::NAN;
        self.v_cxj = f64::NAN;
        self.v_cy = f64::NAN;
        self.v_cyi = f64::NAN;
        self.v_cyj = f64::NAN;
        self.v_d = f64::NAN;
        self.v_dist = f64::NAN;
        self.v_dt = f64::NAN;
        self.v_dx = f64::NAN;
        self.v_dxs = f64::NAN;
        self.v_dxw = f64::NAN;
        self.v_dy = f64::NAN;
        self.v_gAmt = f64::NAN;
        self.v_gFrame = f64::NAN;
        self.v_gHue = f64::NAN;
        self.v_glitchRate = f64::NAN;
        self.v_glitchSat = f64::NAN;
        self.v_glitchVal = f64::NAN;
        self.v_h = f64::NAN;
        self.v_h0 = f64::NAN;
        self.v_h1 = f64::NAN;
        self.v_h2 = f64::NAN;
        self.v_h3 = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_hy = f64::NAN;
        self.v_hy0 = f64::NAN;
        self.v_hy1 = f64::NAN;
        self.v_hy2 = f64::NAN;
        self.v_hy3 = f64::NAN;
        self.v_hyi = f64::NAN;
        self.v_hyj = f64::NAN;
        self.v_ix = f64::NAN;
        self.v_iy = f64::NAN;
        self.v_jImp = f64::NAN;
        self.v_k = f64::NAN;
        self.v_left = f64::NAN;
        self.v_maxH = f64::NAN;
        self.v_nx = f64::NAN;
        self.v_ny = f64::NAN;
        self.v_pen = f64::NAN;
        self.v_posPercent = f64::NAN;
        self.v_posSlop = f64::NAN;
        self.v_px = f64::NAN;
        self.v_pxBase = f64::NAN;
        self.v_pxx = f64::NAN;
        self.v_py = f64::NAN;
        self.v_r = f64::NAN;
        self.v_r0 = f64::NAN;
        self.v_r1 = f64::NAN;
        self.v_r2 = f64::NAN;
        self.v_rMax = f64::NAN;
        self.v_restitution = f64::NAN;
        self.v_right = f64::NAN;
        self.v_rowPick = f64::NAN;
        self.v_rr = f64::NAN;
        self.v_rs = f64::NAN;
        self.v_rvx = f64::NAN;
        self.v_rvy = f64::NAN;
        self.v_s = f64::NAN;
        self.v_soft = f64::NAN;
        self.v_solverIters = f64::NAN;
        self.v_sp = f64::NAN;
        self.v_sparkle = f64::NAN;
        self.v_streak = f64::NAN;
        self.v_streakCenter = f64::NAN;
        self.v_t = f64::NAN;
        self.v_targetSpeed = f64::NAN;
        self.v_tearAmt = f64::NAN;
        self.v_tearChance = f64::NAN;
        self.v_tearFrame = f64::NAN;
        self.v_tearFramesPerSec = f64::NAN;
        self.v_tearHue = f64::NAN;
        self.v_tearHue0 = f64::NAN;
        self.v_tearHue1 = f64::NAN;
        self.v_tearHue2 = f64::NAN;
        self.v_tearMaxShift = f64::NAN;
        self.v_tearOn = f64::NAN;
        self.v_tearOn0 = f64::NAN;
        self.v_tearOn1 = f64::NAN;
        self.v_tearOn2 = f64::NAN;
        self.v_tearRow0 = f64::NAN;
        self.v_tearRow1 = f64::NAN;
        self.v_tearRow2 = f64::NAN;
        self.v_tearSat = f64::NAN;
        self.v_tearShift = f64::NAN;
        self.v_tearShift0 = f64::NAN;
        self.v_tearShift1 = f64::NAN;
        self.v_tearShift2 = f64::NAN;
        self.v_tearVal = f64::NAN;
        self.v_top = f64::NAN;
        self.v_total = f64::NAN;
        self.v_v0 = f64::NAN;
        self.v_v1 = f64::NAN;
        self.v_v2 = f64::NAN;
        self.v_v3 = f64::NAN;
        self.v_val = f64::NAN;
        self.v_velN = f64::NAN;
        self.v_vx = f64::NAN;
        self.v_vx0 = f64::NAN;
        self.v_vx1 = f64::NAN;
        self.v_vx2 = f64::NAN;
        self.v_vx3 = f64::NAN;
        self.v_vxi = f64::NAN;
        self.v_vxj = f64::NAN;
        self.v_vy = f64::NAN;
        self.v_vy0 = f64::NAN;
        self.v_vy1 = f64::NAN;
        self.v_vy2 = f64::NAN;
        self.v_vy3 = f64::NAN;
        self.v_vyi = f64::NAN;
        self.v_vyj = f64::NAN;
        self.v_W = 8.0;
        self.v_A = 32.0;
        self.v_S = 4.0;
        self.v_maxH = ((self.v_W) - (self.v_S));
        self.v_ax0 = 2.0;
        self.v_hy0 = 1.0;
        self.v_vx0 = 4.2;
        self.v_vy0 = 2.1;
        self.v_ax1 = 10.0;
        self.v_hy1 = 3.0;
        self.v_vx1 = (-(3.6));
        self.v_vy1 = 1.8;
        self.v_ax2 = 18.0;
        self.v_hy2 = 0.5;
        self.v_vx2 = 3.0;
        self.v_vy2 = (-(2.4));
        self.v_ax3 = 26.0;
        self.v_hy3 = 2.0;
        self.v_vx3 = (-(4.8));
        self.v_vy3 = (-(1.6));
        self.v_restitution = 1.0;
        self.v_posSlop = 0.01;
        self.v_posPercent = 0.7;
        self.v_solverIters = 6.0;
        self.v_targetSpeed = 5.0;
        self.v_h0 = 0.0;
        self.v_h1 = 0.25;
        self.v_h2 = 0.5;
        self.v_h3 = 0.75;
        self.v_glitchRate = 0.0;
        self.v_glitchVal = 0.0;
        self.v_glitchSat = 1.0;
        self.v_tearChance = 0.06;
        self.v_tearFramesPerSec = 10.0;
        self.v_tearMaxShift = 10.0;
        self.v_tearVal = 0.5;
        self.v_tearSat = 0.05;
        self.v_tearRow0 = 0.0;
        self.v_tearRow1 = 0.0;
        self.v_tearRow2 = 0.0;
        self.v_tearShift0 = 0.0;
        self.v_tearShift1 = 0.0;
        self.v_tearShift2 = 0.0;
        self.v_tearOn0 = 0.0;
        self.v_tearOn1 = 0.0;
        self.v_tearOn2 = 0.0;
        self.v_tearHue0 = 0.0;
        self.v_tearHue1 = 0.0;
        self.v_tearHue2 = 0.0;
        self.v_gFrame = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderGlitchRate(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderGlitchBrightness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderGlitchSat(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderTearChance(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderTearFramesPerSec(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderTearBrightness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderTearSat(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l5572_delta: f64) -> f64 {
        self.v_dt = min(((v_l5572_delta) / (1000.0)), 0.05);
        self.v_ax0 = ({
            let arg_0: f64 = ((self.v_ax0) + ((self.v_vx0) * (self.v_dt)));
            self.f_wrapA(arg_0)
        });
        self.v_hy0 = ((self.v_hy0) + ((self.v_vy0) * (self.v_dt)));
        self.v_ax1 = ({
            let arg_0: f64 = ((self.v_ax1) + ((self.v_vx1) * (self.v_dt)));
            self.f_wrapA(arg_0)
        });
        self.v_hy1 = ((self.v_hy1) + ((self.v_vy1) * (self.v_dt)));
        self.v_ax2 = ({
            let arg_0: f64 = ((self.v_ax2) + ((self.v_vx2) * (self.v_dt)));
            self.f_wrapA(arg_0)
        });
        self.v_hy2 = ((self.v_hy2) + ((self.v_vy2) * (self.v_dt)));
        self.v_ax3 = ({
            let arg_0: f64 = ((self.v_ax3) + ((self.v_vx3) * (self.v_dt)));
            self.f_wrapA(arg_0)
        });
        self.v_hy3 = ((self.v_hy3) + ((self.v_vy3) * (self.v_dt)));
        let _ = self.f_clampYAndBounce(0.0);
        let _ = self.f_clampYAndBounce(1.0);
        let _ = self.f_clampYAndBounce(2.0);
        let _ = self.f_clampYAndBounce(3.0);
        let _ = ({
            self.v_k = 0.0;
            self.v_k
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_k;
                        self.v_k += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_k) < (self.v_solverIters) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = self.f_collide(0.0, 1.0);
                let _ = self.f_collide(0.0, 2.0);
                let _ = self.f_collide(0.0, 3.0);
                let _ = self.f_collide(1.0, 2.0);
                let _ = self.f_collide(1.0, 3.0);
                let _ = self.f_collide(2.0, 3.0);
            }
        }
        let _ = ({
            let arg_1: f64 = self.v_targetSpeed;
            self.f_keepSpeed(0.0, arg_1)
        });
        let _ = ({
            let arg_1: f64 = self.v_targetSpeed;
            self.f_keepSpeed(1.0, arg_1)
        });
        let _ = ({
            let arg_1: f64 = self.v_targetSpeed;
            self.f_keepSpeed(2.0, arg_1)
        });
        let _ = ({
            let arg_1: f64 = self.v_targetSpeed;
            self.f_keepSpeed(3.0, arg_1)
        });
        self.v_t = self.pb.time(((12.0) / (65.536)));
        self.v_h0 = ({
            let arg_0: f64 = ((self.v_t) + (0.0));
            self.f_wrap01(arg_0)
        });
        self.v_h1 = ({
            let arg_0: f64 = ((self.v_t) + (0.25));
            self.f_wrap01(arg_0)
        });
        self.v_h2 = ({
            let arg_0: f64 = ((self.v_t) + (0.5));
            self.f_wrap01(arg_0)
        });
        self.v_h3 = ({
            let arg_0: f64 = ((self.v_t) + (0.75));
            self.f_wrap01(arg_0)
        });
        self.v_gFrame = f64::floor(((self.pb.time(((18.0) / (65.536)))) * (1000.0)));
        self.v_tearFrame = f64::floor(
            (({
                let (__arg0,) = ((((1.0) / (self.v_tearFramesPerSec)) / (65.536)),);
                self.pb.time(__arg0)
            }) * (100000.0)),
        );
        self.v_r0 = ({
            let arg_0: f64 = (((self.v_tearFrame) * (31.0)) + (1.0));
            self.f_hash01(arg_0)
        });
        self.v_r1 = ({
            let arg_0: f64 = (((self.v_tearFrame) * (37.0)) + (2.0));
            self.f_hash01(arg_0)
        });
        self.v_r2 = ({
            let arg_0: f64 = (((self.v_tearFrame) * (41.0)) + (3.0));
            self.f_hash01(arg_0)
        });
        self.v_tearRow0 = f64::floor(
            (({
                let arg_0: f64 = (((self.v_tearFrame) * (53.0)) + (4.0));
                self.f_hash01(arg_0)
            }) * (self.v_W)),
        );
        self.v_tearRow1 = f64::floor(
            (({
                let arg_0: f64 = (((self.v_tearFrame) * (59.0)) + (5.0));
                self.f_hash01(arg_0)
            }) * (self.v_W)),
        );
        self.v_tearRow2 = f64::floor(
            (({
                let arg_0: f64 = (((self.v_tearFrame) * (61.0)) + (6.0));
                self.f_hash01(arg_0)
            }) * (self.v_W)),
        );
        self.v_tearShift0 = f64::floor(
            (((({
                let arg_0: f64 = (((self.v_tearFrame) * (67.0)) + (7.0));
                self.f_hash01(arg_0)
            }) * (2.0))
                - (1.0))
                * (self.v_tearMaxShift)),
        );
        self.v_tearShift1 = f64::floor(
            (((({
                let arg_0: f64 = (((self.v_tearFrame) * (71.0)) + (8.0));
                self.f_hash01(arg_0)
            }) * (2.0))
                - (1.0))
                * (self.v_tearMaxShift)),
        );
        self.v_tearShift2 = f64::floor(
            (((({
                let arg_0: f64 = (((self.v_tearFrame) * (73.0)) + (9.0));
                self.f_hash01(arg_0)
            }) * (2.0))
                - (1.0))
                * (self.v_tearMaxShift)),
        );
        self.v_tearOn0 = (if pb::truth(
            (if (self.v_r0) < (self.v_tearChance) {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.0
        });
        self.v_tearOn1 = (if pb::truth(
            (if (self.v_r1) < (self.v_tearChance) {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.0
        });
        self.v_tearOn2 = (if pb::truth(
            (if (self.v_r2) < (self.v_tearChance) {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.0
        });
        self.v_tearHue0 = ({
            let arg_0: f64 = (((self.v_tearFrame) * (79.0)) + (10.0));
            self.f_hash01(arg_0)
        });
        self.v_tearHue1 = ({
            let arg_0: f64 = (((self.v_tearFrame) * (83.0)) + (11.0));
            self.f_hash01(arg_0)
        });
        self.v_tearHue2 = ({
            let arg_0: f64 = (((self.v_tearFrame) * (89.0)) + (12.0));
            self.f_hash01(arg_0)
        });
        f64::NAN
    }
    fn f_clampYAndBounce(&mut self, mut v_l2386_i: f64) -> f64 {
        if pb::truth((if (v_l2386_i) == (0.0) { 1.0 } else { 0.0 })) {
            if pb::truth((if (self.v_hy0) < (0.0) { 1.0 } else { 0.0 })) {
                self.v_hy0 = (-(self.v_hy0));
                self.v_vy0 = (-(self.v_vy0));
            }
            if pb::truth(
                (if (self.v_hy0) > (self.v_maxH) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_hy0 = (((2.0) * (self.v_maxH)) - (self.v_hy0));
                self.v_vy0 = (-(self.v_vy0));
            }
        } else {
            if pb::truth((if (v_l2386_i) == (1.0) { 1.0 } else { 0.0 })) {
                if pb::truth((if (self.v_hy1) < (0.0) { 1.0 } else { 0.0 })) {
                    self.v_hy1 = (-(self.v_hy1));
                    self.v_vy1 = (-(self.v_vy1));
                }
                if pb::truth(
                    (if (self.v_hy1) > (self.v_maxH) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_hy1 = (((2.0) * (self.v_maxH)) - (self.v_hy1));
                    self.v_vy1 = (-(self.v_vy1));
                }
            } else {
                if pb::truth((if (v_l2386_i) == (2.0) { 1.0 } else { 0.0 })) {
                    if pb::truth((if (self.v_hy2) < (0.0) { 1.0 } else { 0.0 })) {
                        self.v_hy2 = (-(self.v_hy2));
                        self.v_vy2 = (-(self.v_vy2));
                    }
                    if pb::truth(
                        (if (self.v_hy2) > (self.v_maxH) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_hy2 = (((2.0) * (self.v_maxH)) - (self.v_hy2));
                        self.v_vy2 = (-(self.v_vy2));
                    }
                } else {
                    if pb::truth((if (self.v_hy3) < (0.0) { 1.0 } else { 0.0 })) {
                        self.v_hy3 = (-(self.v_hy3));
                        self.v_vy3 = (-(self.v_vy3));
                    }
                    if pb::truth(
                        (if (self.v_hy3) > (self.v_maxH) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_hy3 = (((2.0) * (self.v_maxH)) - (self.v_hy3));
                        self.v_vy3 = (-(self.v_vy3));
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_collide(&mut self, mut v_l3543_i: f64, mut v_l3543_j: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3543_i;
            self.f_get(arg_0)
        });
        self.v_axi = self.v_ax;
        self.v_hyi = self.v_hy;
        self.v_vxi = self.v_vx;
        self.v_vyi = self.v_vy;
        let _ = ({
            let arg_0: f64 = v_l3543_j;
            self.f_get(arg_0)
        });
        self.v_axj = self.v_ax;
        self.v_hyj = self.v_hy;
        self.v_vxj = self.v_vx;
        self.v_vyj = self.v_vy;
        self.v_cxi = ((self.v_axi) + ((self.v_S) * (0.5)));
        self.v_cyi = ((self.v_hyi) + ((self.v_S) * (0.5)));
        self.v_cxj = ((self.v_axj) + ((self.v_S) * (0.5)));
        self.v_cyj = ((self.v_hyj) + ((self.v_S) * (0.5)));
        self.v_dx = ({
            let arg_0: f64 = self.v_cxi;
            let arg_1: f64 = self.v_cxj;
            self.f_wrapDxSigned(arg_0, arg_1)
        });
        self.v_dy = ((self.v_cyi) - (self.v_cyj));
        self.v_adx = f64::abs(self.v_dx);
        self.v_ady = f64::abs(self.v_dy);
        if pb::truth(
            ({
                let __lhs = (if (self.v_adx) < (self.v_S) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_ady) < (self.v_S) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_px = ((self.v_S) - (self.v_adx));
            self.v_py = ((self.v_S) - (self.v_ady));
            if pb::truth((if (self.v_px) < (self.v_py) { 1.0 } else { 0.0 })) {
                self.v_nx = (if pb::truth((if (self.v_dx) >= (0.0) { 1.0 } else { 0.0 })) {
                    1.0
                } else {
                    (-(1.0))
                });
                self.v_ny = 0.0;
                self.v_pen = self.v_px;
            } else {
                self.v_nx = 0.0;
                self.v_ny = (if pb::truth((if (self.v_dy) >= (0.0) { 1.0 } else { 0.0 })) {
                    1.0
                } else {
                    (-(1.0))
                });
                self.v_pen = self.v_py;
            }
            self.v_corr =
                (((self.v_posPercent) * (max(((self.v_pen) - (self.v_posSlop)), 0.0))) * (0.5));
            self.v_axi = ((self.v_axi) + ((self.v_nx) * (self.v_corr)));
            self.v_hyi = ((self.v_hyi) + ((self.v_ny) * (self.v_corr)));
            self.v_axj = ((self.v_axj) - ((self.v_nx) * (self.v_corr)));
            self.v_hyj = ((self.v_hyj) - ((self.v_ny) * (self.v_corr)));
            self.v_axi = ({
                let arg_0: f64 = self.v_axi;
                self.f_wrapA(arg_0)
            });
            self.v_axj = ({
                let arg_0: f64 = self.v_axj;
                self.f_wrapA(arg_0)
            });
            let _ = ({
                let arg_0: f64 = v_l3543_i;
                let arg_1: f64 = self.v_axi;
                let arg_2: f64 = self.v_hyi;
                let arg_3: f64 = self.v_vxi;
                let arg_4: f64 = self.v_vyi;
                self.f_set(arg_0, arg_1, arg_2, arg_3, arg_4)
            });
            let _ = ({
                let arg_0: f64 = v_l3543_i;
                self.f_clampYAndBounce(arg_0)
            });
            let _ = ({
                let arg_0: f64 = v_l3543_i;
                self.f_get(arg_0)
            });
            self.v_axi = self.v_ax;
            self.v_hyi = self.v_hy;
            self.v_vxi = self.v_vx;
            self.v_vyi = self.v_vy;
            let _ = ({
                let arg_0: f64 = v_l3543_j;
                let arg_1: f64 = self.v_axj;
                let arg_2: f64 = self.v_hyj;
                let arg_3: f64 = self.v_vxj;
                let arg_4: f64 = self.v_vyj;
                self.f_set(arg_0, arg_1, arg_2, arg_3, arg_4)
            });
            let _ = ({
                let arg_0: f64 = v_l3543_j;
                self.f_clampYAndBounce(arg_0)
            });
            let _ = ({
                let arg_0: f64 = v_l3543_j;
                self.f_get(arg_0)
            });
            self.v_axj = self.v_ax;
            self.v_hyj = self.v_hy;
            self.v_vxj = self.v_vx;
            self.v_vyj = self.v_vy;
            self.v_rvx = ((self.v_vxi) - (self.v_vxj));
            self.v_rvy = ((self.v_vyi) - (self.v_vyj));
            self.v_velN = (((self.v_rvx) * (self.v_nx)) + ((self.v_rvy) * (self.v_ny)));
            if pb::truth((if (self.v_velN) < (0.0) { 1.0 } else { 0.0 })) {
                self.v_jImp = (((-((1.0) + (self.v_restitution))) * (self.v_velN)) / (2.0));
                self.v_ix = ((self.v_jImp) * (self.v_nx));
                self.v_iy = ((self.v_jImp) * (self.v_ny));
                self.v_vxi = ((self.v_vxi) + (self.v_ix));
                self.v_vyi = ((self.v_vyi) + (self.v_iy));
                self.v_vxj = ((self.v_vxj) - (self.v_ix));
                self.v_vyj = ((self.v_vyj) - (self.v_iy));
            }
            let _ = ({
                let arg_0: f64 = v_l3543_i;
                let arg_1: f64 = self.v_axi;
                let arg_2: f64 = self.v_hyi;
                let arg_3: f64 = self.v_vxi;
                let arg_4: f64 = self.v_vyi;
                self.f_set(arg_0, arg_1, arg_2, arg_3, arg_4)
            });
            let _ = ({
                let arg_0: f64 = v_l3543_j;
                let arg_1: f64 = self.v_axj;
                let arg_2: f64 = self.v_hyj;
                let arg_3: f64 = self.v_vxj;
                let arg_4: f64 = self.v_vyj;
                self.f_set(arg_0, arg_1, arg_2, arg_3, arg_4)
            });
        }
        f64::NAN
    }
    fn f_get(&mut self, mut v_l2936_i: f64) -> f64 {
        if pb::truth((if (v_l2936_i) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_ax = self.v_ax0;
            self.v_hy = self.v_hy0;
            self.v_vx = self.v_vx0;
            self.v_vy = self.v_vy0;
        } else {
            if pb::truth((if (v_l2936_i) == (1.0) { 1.0 } else { 0.0 })) {
                self.v_ax = self.v_ax1;
                self.v_hy = self.v_hy1;
                self.v_vx = self.v_vx1;
                self.v_vy = self.v_vy1;
            } else {
                if pb::truth((if (v_l2936_i) == (2.0) { 1.0 } else { 0.0 })) {
                    self.v_ax = self.v_ax2;
                    self.v_hy = self.v_hy2;
                    self.v_vx = self.v_vx2;
                    self.v_vy = self.v_vy2;
                } else {
                    self.v_ax = self.v_ax3;
                    self.v_hy = self.v_hy3;
                    self.v_vx = self.v_vx3;
                    self.v_vy = self.v_vy3;
                }
            }
        }
        f64::NAN
    }
    fn f_hash01(&mut self, mut v_l5257_n: f64) -> f64 {
        return ({
            let arg_0: f64 = ((f64::sin((((v_l5257_n) * (12.9898)) + (78.233)))) * (43758.5453));
            self.f_wrap01(arg_0)
        });
        f64::NAN
    }
    fn f_keepSpeed(&mut self, mut v_l3392_i: f64, mut v_l3392_target: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3392_i;
            self.f_get(arg_0)
        });
        self.v_sp = f64::sqrt((((self.v_vx) * (self.v_vx)) + ((self.v_vy) * (self.v_vy))));
        if pb::truth((if (self.v_sp) > (0.0001) { 1.0 } else { 0.0 })) {
            self.v_s = ((v_l3392_target) / (self.v_sp));
            let _ = ({
                let arg_0: f64 = v_l3392_i;
                let arg_1: f64 = self.v_ax;
                let arg_2: f64 = self.v_hy;
                let arg_3: f64 = ((self.v_vx) * (self.v_s));
                let arg_4: f64 = ((self.v_vy) * (self.v_s));
                self.f_set(arg_0, arg_1, arg_2, arg_3, arg_4)
            });
        }
        f64::NAN
    }
    fn f_radialHue(
        &mut self,
        mut v_l4932_px: f64,
        mut v_l4932_py: f64,
        mut v_l4932_ax: f64,
        mut v_l4932_hy: f64,
        mut v_l4932_baseHue: f64,
    ) -> f64 {
        self.v_dxw = ({
            let arg_0: f64 = v_l4932_px;
            let arg_1: f64 = v_l4932_ax;
            self.f_wrapDxSigned(arg_0, arg_1)
        });
        self.v_pxx = ((v_l4932_ax) + (self.v_dxw));
        self.v_cx = ((v_l4932_ax) + ((self.v_S) * (0.5)));
        self.v_cy = ((v_l4932_hy) + ((self.v_S) * (0.5)));
        self.v_dx = ((self.v_pxx) - (self.v_cx));
        self.v_dy = ((v_l4932_py) - (self.v_cy));
        self.v_rMax = (((self.v_S) * (0.5)) * (1.4142));
        self.v_dist = ((f64::sqrt((((self.v_dx) * (self.v_dx)) + ((self.v_dy) * (self.v_dy)))))
            / (self.v_rMax));
        self.v_dist = pb::clamp(self.v_dist, 0.0, 1.0);
        return ({
            let arg_0: f64 = ((v_l4932_baseHue) + ((self.v_dist) * (0.6)));
            self.f_wrap01(arg_0)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l9867_index: f64) -> f64 {
        let _ = ({
            self.pb.hsv(0.0, 0.0, 0.0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l7450_index: f64,
        mut v_l7450_x: f64,
        mut v_l7450_y: f64,
    ) -> f64 {
        self.v_around = f64::floor(((v_l7450_index) / (self.v_W)));
        self.v_h = ((v_l7450_index) % (self.v_W));
        if pb::truth(
            (if ((self.v_around) % (2.0)) == (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_h = (((self.v_W) - (1.0)) - (self.v_h));
        }
        self.v_pxBase = ((self.v_around) + (0.5));
        self.v_py = ((self.v_h) + (0.5));
        self.v_tearShift = 0.0;
        self.v_tearHue = 0.0;
        self.v_tearOn = 0.0;
        if pb::truth(
            ({
                let __lhs = self.v_tearOn0;
                if pb::truth(__lhs) {
                    (if (self.v_h) == (self.v_tearRow0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_tearShift = self.v_tearShift0;
            self.v_tearHue = self.v_tearHue0;
            self.v_tearOn = 1.0;
        }
        if pb::truth(
            ({
                let __lhs = self.v_tearOn1;
                if pb::truth(__lhs) {
                    (if (self.v_h) == (self.v_tearRow1) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_tearShift = self.v_tearShift1;
            self.v_tearHue = self.v_tearHue1;
            self.v_tearOn = 1.0;
        }
        if pb::truth(
            ({
                let __lhs = self.v_tearOn2;
                if pb::truth(__lhs) {
                    (if (self.v_h) == (self.v_tearRow2) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_tearShift = self.v_tearShift2;
            self.v_tearHue = self.v_tearHue2;
            self.v_tearOn = 1.0;
        }
        self.v_px = ({
            let arg_0: f64 = ((self.v_pxBase) + (self.v_tearShift));
            self.f_wrapA(arg_0)
        });
        self.v_v0 = ({
            let arg_0: f64 = self.v_px;
            let arg_1: f64 = self.v_py;
            let arg_2: f64 = self.v_ax0;
            let arg_3: f64 = self.v_hy0;
            self.f_softBox(arg_0, arg_1, arg_2, arg_3)
        });
        self.v_v1 = ({
            let arg_0: f64 = self.v_px;
            let arg_1: f64 = self.v_py;
            let arg_2: f64 = self.v_ax1;
            let arg_3: f64 = self.v_hy1;
            self.f_softBox(arg_0, arg_1, arg_2, arg_3)
        });
        self.v_v2 = ({
            let arg_0: f64 = self.v_px;
            let arg_1: f64 = self.v_py;
            let arg_2: f64 = self.v_ax2;
            let arg_3: f64 = self.v_hy2;
            self.f_softBox(arg_0, arg_1, arg_2, arg_3)
        });
        self.v_v3 = ({
            let arg_0: f64 = self.v_px;
            let arg_1: f64 = self.v_py;
            let arg_2: f64 = self.v_ax3;
            let arg_3: f64 = self.v_hy3;
            self.f_softBox(arg_0, arg_1, arg_2, arg_3)
        });
        self.v_total = ((((self.v_v0) + (self.v_v1)) + (self.v_v2)) + (self.v_v3));
        self.v_r = ({
            let arg_0: f64 = ((v_l7450_index) + ((self.v_gFrame) * (97.0)));
            self.f_hash01(arg_0)
        });
        self.v_sparkle = (if pb::truth(
            (if (self.v_r) < (self.v_glitchRate) {
                1.0
            } else {
                0.0
            }),
        ) {
            1.0
        } else {
            0.0
        });
        self.v_gAmt = (if pb::truth(self.v_sparkle) {
            self.v_glitchVal
        } else {
            0.0
        });
        self.v_rr = ({
            let arg_0: f64 = (((self.v_gFrame) * (13.0)) + (5.0));
            self.f_hash01(arg_0)
        });
        self.v_rs = ({
            let arg_0: f64 = (((self.v_gFrame) * (17.0)) + (11.0));
            self.f_hash01(arg_0)
        });
        self.v_rowPick = f64::floor(((self.v_rr) * (self.v_W)));
        self.v_streakCenter = f64::floor(((self.v_rs) * (self.v_A)));
        self.v_dxs = f64::abs(
            ({
                let arg_0: f64 = self.v_around;
                let arg_1: f64 = self.v_streakCenter;
                self.f_wrapDxSigned(arg_0, arg_1)
            }),
        );
        self.v_streak = (if pb::truth(
            ({
                let __lhs = (if (self.v_h) == (self.v_rowPick) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_dxs) <= (2.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            1.0
        } else {
            0.0
        });
        if pb::truth(self.v_streak) {
            self.v_gAmt = max(self.v_gAmt, ((self.v_glitchVal) * (0.7)));
        }
        self.v_tearAmt = (if pb::truth(self.v_tearOn) {
            self.v_tearVal
        } else {
            0.0
        });
        if pb::truth((if (self.v_total) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_bestV = self.v_v0;
            self.v_hue = ({
                let arg_0: f64 = self.v_px;
                let arg_1: f64 = self.v_py;
                let arg_2: f64 = self.v_ax0;
                let arg_3: f64 = self.v_hy0;
                let arg_4: f64 = self.v_h0;
                self.f_radialHue(arg_0, arg_1, arg_2, arg_3, arg_4)
            });
            if pb::truth(
                (if (self.v_v1) > (self.v_bestV) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_bestV = self.v_v1;
                self.v_hue = ({
                    let arg_0: f64 = self.v_px;
                    let arg_1: f64 = self.v_py;
                    let arg_2: f64 = self.v_ax1;
                    let arg_3: f64 = self.v_hy1;
                    let arg_4: f64 = self.v_h1;
                    self.f_radialHue(arg_0, arg_1, arg_2, arg_3, arg_4)
                });
            }
            if pb::truth(
                (if (self.v_v2) > (self.v_bestV) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_bestV = self.v_v2;
                self.v_hue = ({
                    let arg_0: f64 = self.v_px;
                    let arg_1: f64 = self.v_py;
                    let arg_2: f64 = self.v_ax2;
                    let arg_3: f64 = self.v_hy2;
                    let arg_4: f64 = self.v_h2;
                    self.f_radialHue(arg_0, arg_1, arg_2, arg_3, arg_4)
                });
            }
            if pb::truth(
                (if (self.v_v3) > (self.v_bestV) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_bestV = self.v_v3;
                self.v_hue = ({
                    let arg_0: f64 = self.v_px;
                    let arg_1: f64 = self.v_py;
                    let arg_2: f64 = self.v_ax3;
                    let arg_3: f64 = self.v_hy3;
                    let arg_4: f64 = self.v_h3;
                    self.f_radialHue(arg_0, arg_1, arg_2, arg_3, arg_4)
                });
            }
            self.v_val = pb::clamp(((self.v_total) + ((self.v_tearAmt) * (0.15))), 0.0, 1.0);
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_hue, 1.0, self.v_val);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth((if (self.v_tearAmt) > (0.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (self.v_tearHue, self.v_tearSat, self.v_tearAmt);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                if pb::truth((if (self.v_gAmt) > (0.0) { 1.0 } else { 0.0 })) {
                    self.v_gHue = ({
                        let arg_0: f64 = (((v_l7450_index) * (3.0)) + ((self.v_gFrame) * (19.0)));
                        self.f_hash01(arg_0)
                    });
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (self.v_gHue, self.v_glitchSat, self.v_gAmt);
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                } else {
                    let _ = ({
                        self.pb.hsv(0.0, 0.0, 0.0);
                        f64::NAN
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_set(
        &mut self,
        mut v_l3156_i: f64,
        mut v_l3156_ax: f64,
        mut v_l3156_hy: f64,
        mut v_l3156_vx: f64,
        mut v_l3156_vy: f64,
    ) -> f64 {
        if pb::truth((if (v_l3156_i) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_ax0 = v_l3156_ax;
            self.v_hy0 = v_l3156_hy;
            self.v_vx0 = v_l3156_vx;
            self.v_vy0 = v_l3156_vy;
        } else {
            if pb::truth((if (v_l3156_i) == (1.0) { 1.0 } else { 0.0 })) {
                self.v_ax1 = v_l3156_ax;
                self.v_hy1 = v_l3156_hy;
                self.v_vx1 = v_l3156_vx;
                self.v_vy1 = v_l3156_vy;
            } else {
                if pb::truth((if (v_l3156_i) == (2.0) { 1.0 } else { 0.0 })) {
                    self.v_ax2 = v_l3156_ax;
                    self.v_hy2 = v_l3156_hy;
                    self.v_vx2 = v_l3156_vx;
                    self.v_vy2 = v_l3156_vy;
                } else {
                    self.v_ax3 = v_l3156_ax;
                    self.v_hy3 = v_l3156_hy;
                    self.v_vx3 = v_l3156_vx;
                    self.v_vy3 = v_l3156_vy;
                }
            }
        }
        f64::NAN
    }
    fn f_sliderGlitchBrightness(&mut self, mut v_l1182_v: f64) -> f64 {
        self.v_glitchVal = v_l1182_v;
        f64::NAN
    }
    fn f_sliderGlitchRate(&mut self, mut v_l1069_v: f64) -> f64 {
        self.v_glitchRate = v_l1069_v;
        f64::NAN
    }
    fn f_sliderGlitchSat(&mut self, mut v_l1300_v: f64) -> f64 {
        self.v_glitchSat = v_l1300_v;
        f64::NAN
    }
    fn f_sliderTearBrightness(&mut self, mut v_l1965_v: f64) -> f64 {
        self.v_tearVal = v_l1965_v;
        f64::NAN
    }
    fn f_sliderTearChance(&mut self, mut v_l1722_v: f64) -> f64 {
        self.v_tearChance = v_l1722_v;
        f64::NAN
    }
    fn f_sliderTearFramesPerSec(&mut self, mut v_l1835_v: f64) -> f64 {
        self.v_tearFramesPerSec = ((v_l1835_v) * (10.0));
        f64::NAN
    }
    fn f_sliderTearSat(&mut self, mut v_l2079_v: f64) -> f64 {
        self.v_tearSat = v_l2079_v;
        f64::NAN
    }
    fn f_softBox(
        &mut self,
        mut v_l4659_px: f64,
        mut v_l4659_py: f64,
        mut v_l4659_ax: f64,
        mut v_l4659_hy: f64,
    ) -> f64 {
        self.v_dx = ({
            let arg_0: f64 = v_l4659_px;
            let arg_1: f64 = v_l4659_ax;
            self.f_wrapDxSigned(arg_0, arg_1)
        });
        self.v_pxx = ((v_l4659_ax) + (self.v_dx));
        self.v_left = ((self.v_pxx) - (v_l4659_ax));
        self.v_right = (((v_l4659_ax) + (self.v_S)) - (self.v_pxx));
        self.v_top = ((v_l4659_py) - (v_l4659_hy));
        self.v_bottom = (((v_l4659_hy) + (self.v_S)) - (v_l4659_py));
        self.v_d = min(
            min(self.v_left, self.v_right),
            min(self.v_top, self.v_bottom),
        );
        self.v_soft = 0.8;
        return pb::clamp((((self.v_d) + (self.v_soft)) / (self.v_soft)), 0.0, 1.0);
        f64::NAN
    }
    fn f_wrap01(&mut self, mut v_l2187_v: f64) -> f64 {
        return ((v_l2187_v) - (f64::floor(v_l2187_v)));
        f64::NAN
    }
    fn f_wrapA(&mut self, mut v_l2230_v: f64) -> f64 {
        return ((((v_l2230_v) % (self.v_A)) + (self.v_A)) % (self.v_A));
        f64::NAN
    }
    fn f_wrapDxSigned(&mut self, mut v_l2276_a: f64, mut v_l2276_b: f64) -> f64 {
        self.v_d = ((v_l2276_a) - (v_l2276_b));
        if pb::truth(
            (if (self.v_d) > ((self.v_A) * (0.5)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_d = ((self.v_d) - (self.v_A));
        }
        if pb::truth(
            (if (self.v_d) < ((-(self.v_A)) * (0.5)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_d = ((self.v_d) + (self.v_A));
        }
        return self.v_d;
        f64::NAN
    }
}
