// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/6hMdH2Mo5jTS7ZF4L
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e420c062cda2c666e8b37f5b807087bdf22a976ce620e81d4c07fb755891aa49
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
    id: "pixelblaze:e420c062cda2c666e8b37f5b807087bdf22a976ce620e81d4c07fb755891aa49",
    name: "Iran - Solidarity",
    source: "Pixelblaze",
    sha256: Some("e420c062cda2c666e8b37f5b807087bdf22a976ce620e81d4c07fb755891aa49"),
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
    v_activeVoidThreshold: f64,
    v_clearAdd: f64,
    v_clearCenterAngle: f64,
    v_clearWidth: f64,
    v_glitchDensity: f64,
    v_gloom: f64,
    v_lionHeartMorph: f64,
    v_lionHeartOffset: f64,
    v_lionHeartPulseSpeed: f64,
    v_lionHeartPulseStr: f64,
    v_lionHeartShape: f64,
    v_lionHeartSize: f64,
    v_pulsePhase: f64,
    v_pulseSpeedMult: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_trailSize: f64,
    v_voidDim: f64,
    v_voidPulseSpeed: f64,
    v_voidSpeed: f64,
    v_waveSpeed: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_activeVoidThreshold = f64::NAN;
        self.v_clearAdd = f64::NAN;
        self.v_clearCenterAngle = f64::NAN;
        self.v_clearWidth = f64::NAN;
        self.v_glitchDensity = f64::NAN;
        self.v_gloom = f64::NAN;
        self.v_lionHeartMorph = f64::NAN;
        self.v_lionHeartOffset = f64::NAN;
        self.v_lionHeartPulseSpeed = f64::NAN;
        self.v_lionHeartPulseStr = f64::NAN;
        self.v_lionHeartShape = f64::NAN;
        self.v_lionHeartSize = f64::NAN;
        self.v_pulsePhase = f64::NAN;
        self.v_pulseSpeedMult = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_trailSize = f64::NAN;
        self.v_voidDim = f64::NAN;
        self.v_voidPulseSpeed = f64::NAN;
        self.v_voidSpeed = f64::NAN;
        self.v_waveSpeed = f64::NAN;
        self.v_waveSpeed = 0.2;
        self.v_voidSpeed = 0.15;
        self.v_voidPulseSpeed = 0.3;
        self.v_trailSize = 0.0;
        self.v_gloom = 0.8;
        self.v_glitchDensity = 0.9;
        self.v_voidDim = 0.8;
        self.v_clearWidth = 0.02;
        self.v_clearAdd = 0.1;
        self.v_lionHeartMorph = 0.0;
        self.v_lionHeartSize = 0.4;
        self.v_lionHeartOffset = 0.0;
        self.v_lionHeartShape = 0.0;
        self.v_lionHeartPulseSpeed = 0.3;
        self.v_pulseSpeedMult = 1.0;
        self.v_lionHeartPulseStr = 1.0;
        self.v_t1 = 0.0;
        self.v_t2 = 0.0;
        self.v_t3 = 0.0;
        self.v_activeVoidThreshold = 0.0;
        self.v_clearCenterAngle = 0.0;
        self.v_pulsePhase = 0.0;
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
            let arg_3: f64 = z;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l2138_delta: f64) -> f64 {
        let mut v_l2138_currentClearWidth: f64 = f64::NAN;
        let mut v_l2138_currentVoidWidth: f64 = f64::NAN;
        let mut v_l2138_dt: f64 = f64::NAN;
        let mut v_l2138_effectiveSpeed: f64 = f64::NAN;
        let mut v_l2138_pulse: f64 = f64::NAN;
        let mut v_l2138_voidAngle: f64 = f64::NAN;
        v_l2138_dt = ((v_l2138_delta) / (1000.0));
        if pb::truth((if (self.v_waveSpeed) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_t1 = ((self.v_t1) + ((v_l2138_dt) * (self.v_waveSpeed)));
        }
        if pb::truth(
            (if (f64::abs(self.v_voidSpeed)) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_t2 = ((self.v_t2) + ((v_l2138_dt) * (self.v_voidSpeed)));
        }
        if pb::truth(
            (if (self.v_voidPulseSpeed) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_t3 = ((self.v_t3) + ((v_l2138_dt) * (self.v_voidPulseSpeed)));
        }
        v_l2138_effectiveSpeed = ((self.v_lionHeartPulseSpeed) * (self.v_pulseSpeedMult));
        if pb::truth(
            (if (v_l2138_effectiveSpeed) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_pulsePhase = ((self.v_pulsePhase) + ((v_l2138_dt) * (v_l2138_effectiveSpeed)));
        }
        v_l2138_pulse = (((f64::sin(((self.v_t3) * (TAU)))) + (1.0)) / (2.0));
        v_l2138_currentClearWidth = ((self.v_clearWidth) + ((v_l2138_pulse) * (self.v_clearAdd)));
        v_l2138_currentClearWidth = pb::clamp(v_l2138_currentClearWidth, 0.0, 1.0);
        v_l2138_currentVoidWidth = ((1.0) - (v_l2138_currentClearWidth));
        self.v_activeVoidThreshold = ((1.0) - ((v_l2138_currentVoidWidth) * (2.0)));
        v_l2138_voidAngle = ((self.v_t2) * (TAU));
        self.v_clearCenterAngle =
            (((v_l2138_voidAngle) - ((PI) / (2.0))) + ((self.v_lionHeartOffset) * (PI)));
        if pb::truth(
            (if (self.v_clearCenterAngle) > (TAU) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_clearCenterAngle = ((self.v_clearCenterAngle) - (TAU));
        }
        if pb::truth(
            (if (self.v_clearCenterAngle) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_clearCenterAngle = ((self.v_clearCenterAngle) + (TAU));
        }
        f64::NAN
    }
    fn f_mix(&mut self, mut v_l8115_x: f64, mut v_l8115_y: f64, mut v_l8115_a: f64) -> f64 {
        return (((v_l8115_x) * ((1.0) - (v_l8115_a))) + ((v_l8115_y) * (v_l8115_a)));
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l3268_index: f64,
        mut v_l3268_x: f64,
        mut v_l3268_y: f64,
        mut v_l3268_z: f64,
    ) -> f64 {
        let mut v_l3268_absDiff: f64 = f64::NAN;
        let mut v_l3268_angDiff: f64 = f64::NAN;
        let mut v_l3268_b: f64 = f64::NAN;
        let mut v_l3268_bA: f64 = f64::NAN;
        let mut v_l3268_bB: f64 = f64::NAN;
        let mut v_l3268_bSym: f64 = f64::NAN;
        let mut v_l3268_breath: f64 = f64::NAN;
        let mut v_l3268_brightness: f64 = f64::NAN;
        let mut v_l3268_currentSize: f64 = f64::NAN;
        let mut v_l3268_cut1: f64 = f64::NAN;
        let mut v_l3268_cut2: f64 = f64::NAN;
        let mut v_l3268_diff: f64 = f64::NAN;
        let mut v_l3268_dist: f64 = f64::NAN;
        let mut v_l3268_distX: f64 = f64::NAN;
        let mut v_l3268_distZ: f64 = f64::NAN;
        let mut v_l3268_dx: f64 = f64::NAN;
        let mut v_l3268_dy: f64 = f64::NAN;
        let mut v_l3268_finalAlpha: f64 = f64::NAN;
        let mut v_l3268_g: f64 = f64::NAN;
        let mut v_l3268_gA: f64 = f64::NAN;
        let mut v_l3268_gB: f64 = f64::NAN;
        let mut v_l3268_gSym: f64 = f64::NAN;
        let mut v_l3268_h_pos: f64 = f64::NAN;
        let mut v_l3268_heartZ: f64 = f64::NAN;
        let mut v_l3268_inTrail: f64 = f64::NAN;
        let mut v_l3268_isGreen: f64 = f64::NAN;
        let mut v_l3268_isRed: f64 = f64::NAN;
        let mut v_l3268_isWhite: f64 = f64::NAN;
        let mut v_l3268_mask: f64 = f64::NAN;
        let mut v_l3268_opacity: f64 = f64::NAN;
        let mut v_l3268_px: f64 = f64::NAN;
        let mut v_l3268_py: f64 = f64::NAN;
        let mut v_l3268_r: f64 = f64::NAN;
        let mut v_l3268_rA: f64 = f64::NAN;
        let mut v_l3268_rB: f64 = f64::NAN;
        let mut v_l3268_rSym: f64 = f64::NAN;
        let mut v_l3268_scanAngle: f64 = f64::NAN;
        let mut v_l3268_theta: f64 = f64::NAN;
        let mut v_l3268_trailRad: f64 = f64::NAN;
        let mut v_l3268_tx: f64 = f64::NAN;
        let mut v_l3268_ty: f64 = f64::NAN;
        let mut v_l3268_wave: f64 = f64::NAN;
        let mut v_l3268_zoneVal: f64 = f64::NAN;
        v_l3268_dx = ((v_l3268_x) - (0.5));
        v_l3268_dy = ((v_l3268_y) - (0.5));
        v_l3268_theta = atan2(v_l3268_dy, v_l3268_dx);
        v_l3268_wave = ((f64::sin((((v_l3268_theta) * (2.0)) + ((self.v_t1) * (TAU))))) * (0.1));
        v_l3268_h_pos = ((v_l3268_z) + (v_l3268_wave));
        v_l3268_cut1 = ({
            let arg_2: f64 = v_l3268_h_pos;
            self.f_smoothstep(0.28, 0.38, arg_2)
        });
        v_l3268_cut2 = ({
            let arg_2: f64 = v_l3268_h_pos;
            self.f_smoothstep(0.61, 0.71, arg_2)
        });
        v_l3268_isGreen = v_l3268_cut2;
        v_l3268_isRed = ((1.0) - (v_l3268_cut1));
        v_l3268_isWhite = ((v_l3268_cut1) - (v_l3268_cut2));
        v_l3268_r = 0.0;
        v_l3268_g = 0.0;
        v_l3268_b = 0.0;
        v_l3268_r = ((v_l3268_r) + ((0.0) * (v_l3268_isGreen)));
        v_l3268_g = ((v_l3268_g) + ((0.6) * (v_l3268_isGreen)));
        v_l3268_b = ((v_l3268_b) + ((0.1) * (v_l3268_isGreen)));
        v_l3268_r = ((v_l3268_r) + ((0.7) * (v_l3268_isWhite)));
        v_l3268_g = ((v_l3268_g) + ((0.7) * (v_l3268_isWhite)));
        v_l3268_b = ((v_l3268_b) + ((0.8) * (v_l3268_isWhite)));
        v_l3268_r = ((v_l3268_r) + ((0.8) * (v_l3268_isRed)));
        v_l3268_g = ((v_l3268_g) + ((0.0) * (v_l3268_isRed)));
        v_l3268_b = ((v_l3268_b) + ((0.0) * (v_l3268_isRed)));
        if pb::truth((if (v_l3268_isWhite) > (0.5) { 1.0 } else { 0.0 })) {
            v_l3268_distZ = ((v_l3268_h_pos) - (0.5));
            v_l3268_px = f64::cos(v_l3268_theta);
            v_l3268_py = f64::sin(v_l3268_theta);
            v_l3268_tx = f64::cos(self.v_clearCenterAngle);
            v_l3268_ty = f64::sin(self.v_clearCenterAngle);
            v_l3268_angDiff =
                f64::acos((((v_l3268_px) * (v_l3268_tx)) + ((v_l3268_py) * (v_l3268_ty))));
            v_l3268_distX = ((v_l3268_angDiff) * (0.5));
            v_l3268_dist = 0.0;
            if pb::truth(
                (if (self.v_lionHeartShape) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                v_l3268_dist = f64::sqrt(
                    (((v_l3268_distX) * (v_l3268_distX)) + ((v_l3268_distZ) * (v_l3268_distZ))),
                );
            } else {
                v_l3268_heartZ = ((v_l3268_distZ) - ((0.5) * (f64::sqrt(f64::abs(v_l3268_distX)))));
                v_l3268_dist = f64::sqrt(
                    (((v_l3268_distX) * (v_l3268_distX)) + ((v_l3268_heartZ) * (v_l3268_heartZ))),
                );
                v_l3268_dist = ((v_l3268_dist) * (0.85));
            }
            v_l3268_currentSize =
                ((self.v_lionHeartSize) * ((0.9) + ((self.v_lionHeartMorph) * (0.1))));
            v_l3268_mask = ((1.0)
                - ({
                    let arg_0: f64 = ((v_l3268_currentSize) - (0.02));
                    let arg_1: f64 = ((v_l3268_currentSize) + (0.02));
                    let arg_2: f64 = v_l3268_dist;
                    self.f_smoothstep(arg_0, arg_1, arg_2)
                }));
            if pb::truth((if (v_l3268_mask) > (0.0) { 1.0 } else { 0.0 })) {
                v_l3268_breath = (((f64::sin(((self.v_pulsePhase) * (TAU)))) + (1.0)) / (2.0));
                v_l3268_opacity = ((1.0) - ((v_l3268_breath) * (self.v_lionHeartPulseStr)));
                if pb::truth((if (v_l3268_opacity) < (0.0) { 1.0 } else { 0.0 })) {
                    v_l3268_opacity = 0.0;
                }
                v_l3268_rA = 0.05;
                v_l3268_gA = 0.05;
                v_l3268_bA = 0.05;
                v_l3268_rB = 1.0;
                v_l3268_gB = 0.8;
                v_l3268_bB = 0.0;
                v_l3268_rSym = ({
                    let arg_0: f64 = v_l3268_rA;
                    let arg_1: f64 = v_l3268_rB;
                    let arg_2: f64 = self.v_lionHeartMorph;
                    self.f_mix(arg_0, arg_1, arg_2)
                });
                v_l3268_gSym = ({
                    let arg_0: f64 = v_l3268_gA;
                    let arg_1: f64 = v_l3268_gB;
                    let arg_2: f64 = self.v_lionHeartMorph;
                    self.f_mix(arg_0, arg_1, arg_2)
                });
                v_l3268_bSym = ({
                    let arg_0: f64 = v_l3268_bA;
                    let arg_1: f64 = v_l3268_bB;
                    let arg_2: f64 = self.v_lionHeartMorph;
                    self.f_mix(arg_0, arg_1, arg_2)
                });
                v_l3268_mask = ((v_l3268_mask) * (v_l3268_opacity));
                v_l3268_r = ({
                    let arg_0: f64 = v_l3268_r;
                    let arg_1: f64 = v_l3268_rSym;
                    let arg_2: f64 = v_l3268_mask;
                    self.f_mix(arg_0, arg_1, arg_2)
                });
                v_l3268_g = ({
                    let arg_0: f64 = v_l3268_g;
                    let arg_1: f64 = v_l3268_gSym;
                    let arg_2: f64 = v_l3268_mask;
                    self.f_mix(arg_0, arg_1, arg_2)
                });
                v_l3268_b = ({
                    let arg_0: f64 = v_l3268_b;
                    let arg_1: f64 = v_l3268_bSym;
                    let arg_2: f64 = v_l3268_mask;
                    self.f_mix(arg_0, arg_1, arg_2)
                });
            }
        }
        v_l3268_scanAngle = ((self.v_t2) * (TAU));
        v_l3268_zoneVal = f64::sin(((v_l3268_theta) - (v_l3268_scanAngle)));
        if pb::truth(
            (if (v_l3268_zoneVal) > ((self.v_activeVoidThreshold) - (0.001)) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l3268_finalAlpha = 0.0;
            if pb::truth(
                ({
                    let __lhs = (if (self.v_trailSize) > (0.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (f64::abs(self.v_voidSpeed)) > (0.0) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                v_l3268_diff = ((v_l3268_theta) - (self.v_clearCenterAngle));
                if pb::truth((if (v_l3268_diff) > (PI) { 1.0 } else { 0.0 })) {
                    v_l3268_diff = ((v_l3268_diff) - (TAU));
                }
                if pb::truth((if (v_l3268_diff) < (-(PI)) { 1.0 } else { 0.0 })) {
                    v_l3268_diff = ((v_l3268_diff) + (TAU));
                }
                v_l3268_inTrail = 0.0;
                if pb::truth(
                    ({
                        let __lhs = (if (self.v_voidSpeed) > (0.0) { 1.0 } else { 0.0 });
                        if pb::truth(__lhs) {
                            (if (v_l3268_diff) < (0.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    v_l3268_inTrail = 1.0;
                }
                if pb::truth(
                    ({
                        let __lhs = (if (self.v_voidSpeed) < (0.0) { 1.0 } else { 0.0 });
                        if pb::truth(__lhs) {
                            (if (v_l3268_diff) > (0.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    v_l3268_inTrail = 1.0;
                }
                if pb::truth(v_l3268_inTrail) {
                    v_l3268_absDiff = f64::abs(v_l3268_diff);
                    v_l3268_trailRad = ((self.v_trailSize) * (PI));
                    if pb::truth(
                        (if (v_l3268_absDiff) < (v_l3268_trailRad) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l3268_finalAlpha = ((1.0) - ((v_l3268_absDiff) / (v_l3268_trailRad)));
                        v_l3268_finalAlpha = ((v_l3268_finalAlpha) * (v_l3268_finalAlpha));
                    }
                }
            }
            if pb::truth(
                (if (v_l3268_finalAlpha) > (0.01) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                v_l3268_r = ((v_l3268_r) * (v_l3268_finalAlpha));
                v_l3268_g = ((v_l3268_g) * (v_l3268_finalAlpha));
                v_l3268_b = ((v_l3268_b) * (v_l3268_finalAlpha));
            } else {
                if pb::truth(
                    (if (self.pb.random(1.0)) < (self.v_glitchDensity) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l3268_r = 0.0;
                    v_l3268_g = 0.0;
                    v_l3268_b = 0.0;
                } else {
                    v_l3268_r = ((v_l3268_r) * (self.v_voidDim));
                    v_l3268_g = ((v_l3268_g) * (self.v_voidDim));
                    v_l3268_b = ((v_l3268_b) * (self.v_voidDim));
                }
            }
        }
        v_l3268_brightness = ((1.0) - (self.v_gloom));
        if pb::truth(
            (if (v_l3268_brightness) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l3268_brightness = 0.0;
        }
        let _ = ({
            self.pb.rgb(
                ((v_l3268_r) * (v_l3268_brightness)),
                ((v_l3268_g) * (v_l3268_brightness)),
                ((v_l3268_b) * (v_l3268_brightness)),
            );
            f64::NAN
        });
        f64::NAN
    }
    fn f_smoothstep(
        &mut self,
        mut v_l8003_e0: f64,
        mut v_l8003_e1: f64,
        mut v_l8003_x: f64,
    ) -> f64 {
        v_l8003_x = pb::clamp(
            (((v_l8003_x) - (v_l8003_e0)) / ((v_l8003_e1) - (v_l8003_e0))),
            0.0,
            1.0,
        );
        return (((v_l8003_x) * (v_l8003_x)) * ((3.0) - ((2.0) * (v_l8003_x))));
        f64::NAN
    }
}
