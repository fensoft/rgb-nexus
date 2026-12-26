// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/fPTCaBDjpCMX7uq4a
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d2b3ad3016a377340fd65f6e511cca93c55832a7fab069518adaa8ba89295c21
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
    id: "pixelblaze:d2b3ad3016a377340fd65f6e511cca93c55832a7fab069518adaa8ba89295c21",
    name: "amoeba",
    source: "Pixelblaze",
    sha256: Some("9a48a39a55bd565dcd6e2f12a3323f88c05235978c239378d1b3ae75a9e785b8"),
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
    v_age: f64,
    v_clock: f64,
    v_gradient_44_grad_b: Buffer,
    v_gradient_44_grad_g: Buffer,
    v_gradient_44_grad_pos: Buffer,
    v_gradient_44_grad_r: Buffer,
    v_livecount: f64,
    v_maxpos: f64,
    v_min_36_vector_b: Buffer,
    v_min_36_vector_g: Buffer,
    v_min_36_vector_r: Buffer,
    v_minpos: f64,
    v_ppos: f64,
    v_pulser_0_birth: Buffer,
    v_pulser_0_live: Buffer,
    v_pulser_0_livecount: f64,
    v_pulser_0_nextstart: f64,
    v_pulser_0_pos_randflat_6: Buffer,
    v_pulser_0_pos_randflat_9: Buffer,
    v_pulser_0_vector: Buffer,
    v_pulser_14_birth: Buffer,
    v_pulser_14_live: Buffer,
    v_pulser_14_livecount: f64,
    v_pulser_14_nextstart: f64,
    v_pulser_14_pos_randflat_20: Buffer,
    v_pulser_14_pos_randflat_23: Buffer,
    v_pulser_14_vector: Buffer,
    v_pulser_29_birth: Buffer,
    v_pulser_29_live: Buffer,
    v_pulser_29_livecount: f64,
    v_pulser_29_nextstart: f64,
    v_pulser_29_pos_randflat_31: Buffer,
    v_pulser_29_vector: Buffer,
    v_pwidth: f64,
    v_randflat_15_val_diff: f64,
    v_randflat_15_val_min: f64,
    v_randflat_1_val_diff: f64,
    v_randflat_1_val_min: f64,
    v_randflat_20_val_diff: f64,
    v_randflat_20_val_min: f64,
    v_randflat_23_val_diff: f64,
    v_randflat_23_val_min: f64,
    v_randflat_31_val_diff: f64,
    v_randflat_31_val_min: f64,
    v_randflat_6_val_diff: f64,
    v_randflat_6_val_min: f64,
    v_randflat_9_val_diff: f64,
    v_randflat_9_val_min: f64,
    v_relage: f64,
    v_relpos: f64,
    v_secondcolor: f64,
    v_spaceval: f64,
    v_sum_28_vector: Buffer,
    v_timer: f64,
    v_timeval: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_age = f64::NAN;
        self.v_clock = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxpos = f64::NAN;
        self.v_minpos = f64::NAN;
        self.v_ppos = f64::NAN;
        self.v_pulser_0_livecount = f64::NAN;
        self.v_pulser_0_nextstart = f64::NAN;
        self.v_pulser_14_livecount = f64::NAN;
        self.v_pulser_14_nextstart = f64::NAN;
        self.v_pulser_29_livecount = f64::NAN;
        self.v_pulser_29_nextstart = f64::NAN;
        self.v_pwidth = f64::NAN;
        self.v_randflat_15_val_diff = f64::NAN;
        self.v_randflat_15_val_min = f64::NAN;
        self.v_randflat_1_val_diff = f64::NAN;
        self.v_randflat_1_val_min = f64::NAN;
        self.v_randflat_20_val_diff = f64::NAN;
        self.v_randflat_20_val_min = f64::NAN;
        self.v_randflat_23_val_diff = f64::NAN;
        self.v_randflat_23_val_min = f64::NAN;
        self.v_randflat_31_val_diff = f64::NAN;
        self.v_randflat_31_val_min = f64::NAN;
        self.v_randflat_6_val_diff = f64::NAN;
        self.v_randflat_6_val_min = f64::NAN;
        self.v_randflat_9_val_diff = f64::NAN;
        self.v_randflat_9_val_min = f64::NAN;
        self.v_relage = f64::NAN;
        self.v_relpos = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_spaceval = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_timeval = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_clock = 0.0;
        self.v_pulser_14_live = Buffer::zeros(8.0);
        self.v_pulser_14_birth = Buffer::zeros(8.0);
        self.v_pulser_14_livecount = 0.0;
        self.v_pulser_14_nextstart = 0.0;
        self.v_pulser_14_pos_randflat_20 = Buffer::zeros(8.0);
        self.v_pulser_14_pos_randflat_23 = Buffer::zeros(8.0);
        self.v_pulser_0_live = Buffer::zeros(8.0);
        self.v_pulser_0_birth = Buffer::zeros(8.0);
        self.v_pulser_0_livecount = 0.0;
        self.v_pulser_0_nextstart = 0.0;
        self.v_pulser_0_pos_randflat_6 = Buffer::zeros(8.0);
        self.v_pulser_0_pos_randflat_9 = Buffer::zeros(8.0);
        self.v_gradient_44_grad_pos = Buffer::from_vec(vec![0.0, 1.0]);
        self.v_gradient_44_grad_r = Buffer::from_vec(vec![0.5333333333333333, 0.0]);
        self.v_gradient_44_grad_g = Buffer::from_vec(vec![0.0, 0.0]);
        self.v_gradient_44_grad_b = Buffer::from_vec(vec![0.5333333333333333, 1.0]);
        self.v_pulser_29_live = Buffer::zeros(8.0);
        self.v_pulser_29_birth = Buffer::zeros(8.0);
        self.v_pulser_29_livecount = 0.0;
        self.v_pulser_29_nextstart = 0.0;
        self.v_pulser_29_pos_randflat_31 = Buffer::zeros(8.0);
        self.v_pulser_14_vector = Buffer::zeros(132.0);
        self.v_pulser_0_vector = Buffer::zeros(132.0);
        self.v_sum_28_vector = Buffer::zeros(132.0);
        self.v_pulser_29_vector = Buffer::zeros(132.0);
        self.v_min_36_vector_r = Buffer::zeros(132.0);
        self.v_min_36_vector_g = Buffer::zeros(132.0);
        self.v_min_36_vector_b = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l2451_delta: f64) -> f64 {
        let mut v_l2451_ix: f64 = f64::NAN;
        let mut v_l2451_min_36_val_common: f64 = f64::NAN;
        let mut v_l2451_px: f64 = f64::NAN;
        self.v_clock = ((self.v_clock) + ((v_l2451_delta) / (1000.0)));
        v_l2451_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_ix;
                        v_l2451_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_14_vector.clone();
                    let key = v_l2451_ix;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_14_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_14_livecount) < (8.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l2451_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2451_px;
                            v_l2451_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_14_live.clone()).get(v_l2451_px)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_14_live.clone();
                    let key = v_l2451_px;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_20_val_min = 0.0;
                self.v_randflat_20_val_diff = ((1.0) - (self.v_randflat_20_val_min));
                let _ = ({
                    let buf = self.v_pulser_14_pos_randflat_20.clone();
                    let key = v_l2451_px;
                    let val = (({
                        let (__arg0,) = (self.v_randflat_20_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_20_val_min));
                    buf.set(key, val)
                });
                self.v_randflat_23_val_min = (-(0.04));
                self.v_randflat_23_val_diff = ((-(0.02)) - (self.v_randflat_23_val_min));
                let _ = ({
                    let buf = self.v_pulser_14_pos_randflat_23.clone();
                    let key = v_l2451_px;
                    let val = (({
                        let (__arg0,) = (self.v_randflat_23_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_23_val_min));
                    buf.set(key, val)
                });
                self.v_randflat_15_val_min = 0.8;
                self.v_randflat_15_val_diff = ((1.2) - (self.v_randflat_15_val_min));
                self.v_pulser_14_nextstart = ((self.v_clock)
                    + (({
                        let (__arg0,) = (self.v_randflat_15_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_15_val_min)));
                let _ = ({
                    let buf = self.v_pulser_14_birth.clone();
                    let key = v_l2451_px;
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l2451_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_px;
                        v_l2451_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_14_live.clone()).get(v_l2451_px)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock) - ((self.v_pulser_14_birth.clone()).get(v_l2451_px)));
                self.v_relage = ((self.v_age) / (3.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_14_live.clone();
                        let key = v_l2451_px;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = pb::triangle(self.v_relage);
                self.v_ppos = (((self.v_pulser_14_pos_randflat_20.clone()).get(v_l2451_px))
                    + ((self.v_age)
                        * ((self.v_pulser_14_pos_randflat_23.clone()).get(v_l2451_px))));
                self.v_pwidth = 0.2;
                if pb::truth(
                    (if ((self.v_ppos) + ((self.v_pwidth) / (2.0))) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_14_live.clone();
                        let key = v_l2451_px;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l2451_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2451_ix;
                                v_l2451_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2451_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l2451_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_14_vector.clone();
                            let key = v_l2451_ix;
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l2451_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_ix;
                        v_l2451_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_0_vector.clone();
                    let key = v_l2451_ix;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_0_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_0_livecount) < (8.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l2451_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2451_px;
                            v_l2451_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_0_live.clone()).get(v_l2451_px)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_0_live.clone();
                    let key = v_l2451_px;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_6_val_min = 0.0;
                self.v_randflat_6_val_diff = ((1.0) - (self.v_randflat_6_val_min));
                let _ = ({
                    let buf = self.v_pulser_0_pos_randflat_6.clone();
                    let key = v_l2451_px;
                    let val = (({
                        let (__arg0,) = (self.v_randflat_6_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_6_val_min));
                    buf.set(key, val)
                });
                self.v_randflat_9_val_min = 0.02;
                self.v_randflat_9_val_diff = ((0.04) - (self.v_randflat_9_val_min));
                let _ = ({
                    let buf = self.v_pulser_0_pos_randflat_9.clone();
                    let key = v_l2451_px;
                    let val = (({
                        let (__arg0,) = (self.v_randflat_9_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_9_val_min));
                    buf.set(key, val)
                });
                self.v_randflat_1_val_min = 0.8;
                self.v_randflat_1_val_diff = ((1.2) - (self.v_randflat_1_val_min));
                self.v_pulser_0_nextstart = ((self.v_clock)
                    + (({
                        let (__arg0,) = (self.v_randflat_1_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_1_val_min)));
                let _ = ({
                    let buf = self.v_pulser_0_birth.clone();
                    let key = v_l2451_px;
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l2451_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_px;
                        v_l2451_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_0_live.clone()).get(v_l2451_px)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock) - ((self.v_pulser_0_birth.clone()).get(v_l2451_px)));
                self.v_relage = ((self.v_age) / (3.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_0_live.clone();
                        let key = v_l2451_px;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = pb::triangle(self.v_relage);
                self.v_ppos = (((self.v_pulser_0_pos_randflat_6.clone()).get(v_l2451_px))
                    + ((self.v_age) * ((self.v_pulser_0_pos_randflat_9.clone()).get(v_l2451_px))));
                self.v_pwidth = 0.2;
                if pb::truth(
                    (if ((self.v_ppos) - ((self.v_pwidth) / (2.0))) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_0_live.clone();
                        let key = v_l2451_px;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l2451_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2451_ix;
                                v_l2451_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2451_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l2451_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_0_vector.clone();
                            let key = v_l2451_ix;
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l2451_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_ix;
                        v_l2451_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_sum_28_vector.clone();
                    let key = v_l2451_ix;
                    let val = (((self.v_pulser_0_vector.clone()).get(v_l2451_ix))
                        + ((self.v_pulser_14_vector.clone()).get(v_l2451_ix)));
                    buf.set(key, val)
                });
            }
        }
        v_l2451_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_ix;
                        v_l2451_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_29_vector.clone();
                    let key = v_l2451_ix;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_29_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_29_livecount) < (8.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l2451_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2451_px;
                            v_l2451_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_29_live.clone()).get(v_l2451_px)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_29_live.clone();
                    let key = v_l2451_px;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_31_val_min = 0.0;
                self.v_randflat_31_val_diff = ((1.0) - (self.v_randflat_31_val_min));
                let _ = ({
                    let buf = self.v_pulser_29_pos_randflat_31.clone();
                    let key = v_l2451_px;
                    let val = (({
                        let (__arg0,) = (self.v_randflat_31_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_31_val_min));
                    buf.set(key, val)
                });
                self.v_pulser_29_nextstart = ((self.v_clock) + (0.25));
                let _ = ({
                    let buf = self.v_pulser_29_birth.clone();
                    let key = v_l2451_px;
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l2451_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_px;
                        v_l2451_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_px) < (8.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_29_live.clone()).get(v_l2451_px)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock) - ((self.v_pulser_29_birth.clone()).get(v_l2451_px)));
                self.v_relage = ((self.v_age) / (1.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_29_live.clone();
                        let key = v_l2451_px;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = pb::triangle(self.v_relage);
                self.v_ppos = (self.v_pulser_29_pos_randflat_31.clone()).get(v_l2451_px);
                self.v_pwidth = 0.2;
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l2451_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2451_ix;
                                v_l2451_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2451_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l2451_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_29_vector.clone();
                            let key = v_l2451_ix;
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l2451_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2451_ix;
                        v_l2451_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2451_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l2451_min_36_val_common = ((1.0)
                    + ((pb::clamp((self.v_pulser_29_vector.clone()).get(v_l2451_ix), 0.0, 1.0))
                        * (-(0.85))));
                let _ = ({
                    let buf = self.v_min_36_vector_r.clone();
                    let key = v_l2451_ix;
                    let val = min(
                        v_l2451_min_36_val_common,
                        ({
                            let arg_0: f64 = (self.v_sum_28_vector.clone()).get(v_l2451_ix);
                            let arg_1: Buffer = self.v_gradient_44_grad_pos.clone();
                            let arg_2: Buffer = self.v_gradient_44_grad_r.clone();
                            self.f_evalGradient(arg_0, arg_1, arg_2, 2.0)
                        }),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_min_36_vector_g.clone();
                    let key = v_l2451_ix;
                    let val = min(
                        v_l2451_min_36_val_common,
                        ({
                            let arg_0: f64 = (self.v_sum_28_vector.clone()).get(v_l2451_ix);
                            let arg_1: Buffer = self.v_gradient_44_grad_pos.clone();
                            let arg_2: Buffer = self.v_gradient_44_grad_g.clone();
                            self.f_evalGradient(arg_0, arg_1, arg_2, 2.0)
                        }),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_min_36_vector_b.clone();
                    let key = v_l2451_ix;
                    let val = min(
                        v_l2451_min_36_val_common,
                        ({
                            let arg_0: f64 = (self.v_sum_28_vector.clone()).get(v_l2451_ix);
                            let arg_1: Buffer = self.v_gradient_44_grad_pos.clone();
                            let arg_2: Buffer = self.v_gradient_44_grad_b.clone();
                            self.f_evalGradient(arg_0, arg_1, arg_2, 2.0)
                        }),
                    );
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_evalGradient(
        &mut self,
        mut v_l1447_val: f64,
        mut v_l1447_posls: Buffer,
        mut v_l1447_colls: Buffer,
        mut v_l1447_count: f64,
    ) -> f64 {
        let mut v_l1447_ix: f64 = f64::NAN;
        if pb::truth(
            (if (v_l1447_val) <= ((v_l1447_posls.clone()).get(0.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (v_l1447_colls.clone()).get(0.0);
        }
        if pb::truth(
            (if (v_l1447_val) >= ((v_l1447_posls.clone()).get(((v_l1447_count) - (1.0)))) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (v_l1447_colls.clone()).get(((v_l1447_count) - (1.0)));
        }
        v_l1447_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1447_ix;
                        v_l1447_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1447_ix) < ((v_l1447_count) - (1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if (v_l1447_val) < ((v_l1447_posls.clone()).get(((v_l1447_ix) + (1.0)))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    return pb::mix(
                        (v_l1447_colls.clone()).get(v_l1447_ix),
                        (v_l1447_colls.clone()).get(((v_l1447_ix) + (1.0))),
                        (((v_l1447_val) - ((v_l1447_posls.clone()).get(v_l1447_ix)))
                            / (((v_l1447_posls.clone()).get(((v_l1447_ix) + (1.0))))
                                - ((v_l1447_posls.clone()).get(v_l1447_ix)))),
                    );
                }
            }
        }
        return (v_l1447_colls.clone()).get(((v_l1447_count) - (1.0)));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l7518_index: f64) -> f64 {
        let mut v_l7518_valb: f64 = f64::NAN;
        let mut v_l7518_valg: f64 = f64::NAN;
        let mut v_l7518_valr: f64 = f64::NAN;
        v_l7518_valr = (self.v_min_36_vector_r.clone()).get(v_l7518_index);
        v_l7518_valg = (self.v_min_36_vector_g.clone()).get(v_l7518_index);
        v_l7518_valb = (self.v_min_36_vector_b.clone()).get(v_l7518_index);
        let _ = ({
            self.pb.rgb(
                ((v_l7518_valr) * (v_l7518_valr)),
                ((v_l7518_valg) * (v_l7518_valg)),
                ((v_l7518_valb) * (v_l7518_valb)),
            );
            f64::NAN
        });
        f64::NAN
    }
}
