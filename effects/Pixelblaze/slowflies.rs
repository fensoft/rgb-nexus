// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dC9GZCCeCRErJrp3i
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: c291bdc1e27d63e5b04dbc57b2e0c9f34b37ee9d82c74191f5aa56d4c712f733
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
    id: "pixelblaze:c291bdc1e27d63e5b04dbc57b2e0c9f34b37ee9d82c74191f5aa56d4c712f733",
    name: "slowflies",
    source: "Pixelblaze",
    sha256: Some("f4f21b68d08713f4065a1aa05cf9d0c5aa8a8c2442f56cffac993d932fac3fde"),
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
    v_decay_34_vector: Buffer,
    v_livecount: f64,
    v_max_29_vector_b: Buffer,
    v_max_29_vector_g: Buffer,
    v_max_29_vector_r: Buffer,
    v_maxpos: f64,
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
    v_pwidth: f64,
    v_randflat_15_val_diff: f64,
    v_randflat_15_val_min: f64,
    v_randflat_1_val_diff: f64,
    v_randflat_1_val_min: f64,
    v_randflat_20_val_diff: f64,
    v_randflat_20_val_min: f64,
    v_randflat_23_val_diff: f64,
    v_randflat_23_val_min: f64,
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
        self.v_pwidth = f64::NAN;
        self.v_randflat_15_val_diff = f64::NAN;
        self.v_randflat_15_val_min = f64::NAN;
        self.v_randflat_1_val_diff = f64::NAN;
        self.v_randflat_1_val_min = f64::NAN;
        self.v_randflat_20_val_diff = f64::NAN;
        self.v_randflat_20_val_min = f64::NAN;
        self.v_randflat_23_val_diff = f64::NAN;
        self.v_randflat_23_val_min = f64::NAN;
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
        self.v_decay_34_vector = Buffer::zeros(132.0);
        self.v_pulser_14_vector = Buffer::zeros(132.0);
        self.v_pulser_0_vector = Buffer::zeros(132.0);
        self.v_sum_28_vector = Buffer::zeros(132.0);
        self.v_max_29_vector_r = Buffer::zeros(132.0);
        self.v_max_29_vector_g = Buffer::zeros(132.0);
        self.v_max_29_vector_b = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l1554_delta: f64) -> f64 {
        let mut v_l1554_ix: f64 = f64::NAN;
        let mut v_l1554_mul_30_val_common: f64 = f64::NAN;
        let mut v_l1554_mul_32_val_common: f64 = f64::NAN;
        let mut v_l1554_px: f64 = f64::NAN;
        self.v_clock = ((self.v_clock) + ((v_l1554_delta) / (1000.0)));
        v_l1554_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1554_ix;
                        v_l1554_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1554_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_decay_34_vector.clone();
                    let key = f64::trunc(v_l1554_ix);
                    let val = max(
                        (((self.v_decay_34_vector.clone()).get(f64::trunc(v_l1554_ix)))
                            * ({
                                let (__x, __y): (f64, f64) = (2.0, ((-(v_l1554_delta)) / (4000.0)));
                                if __x.abs() == 1.0 && !__y.is_finite() {
                                    f64::NAN
                                } else {
                                    pow(__x, __y)
                                }
                            })),
                        (self.v_sum_28_vector.clone()).get(f64::trunc(v_l1554_ix)),
                    );
                    buf.set(key, val)
                });
            }
        }
        v_l1554_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1554_ix;
                        v_l1554_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1554_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_14_vector.clone();
                    let key = f64::trunc(v_l1554_ix);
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
            v_l1554_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1554_px;
                            v_l1554_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1554_px) < (8.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_14_live.clone()).get(f64::trunc(v_l1554_px)))
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l1554_px) < (8.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_14_live.clone();
                    let key = f64::trunc(v_l1554_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_20_val_min = 0.0;
                self.v_randflat_20_val_diff = ((1.0) - (self.v_randflat_20_val_min));
                let _ = ({
                    let buf = self.v_pulser_14_pos_randflat_20.clone();
                    let key = f64::trunc(v_l1554_px);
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
                    let key = f64::trunc(v_l1554_px);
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
                    let key = f64::trunc(v_l1554_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1554_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1554_px;
                        v_l1554_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1554_px) < (8.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_14_live.clone()).get(f64::trunc(v_l1554_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_14_birth.clone()).get(f64::trunc(v_l1554_px))));
                self.v_relage = ((self.v_age) / (3.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_14_live.clone();
                        let key = f64::trunc(v_l1554_px);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = pb::triangle(self.v_relage);
                self.v_ppos = (((self.v_pulser_14_pos_randflat_20.clone())
                    .get(f64::trunc(v_l1554_px)))
                    + ((self.v_age)
                        * ((self.v_pulser_14_pos_randflat_23.clone())
                            .get(f64::trunc(v_l1554_px)))));
                self.v_pwidth = 0.1;
                if pb::truth(
                    (if ((self.v_ppos) + ((self.v_pwidth) / (2.0))) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_14_live.clone();
                        let key = f64::trunc(v_l1554_px);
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
                v_l1554_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1554_ix;
                                v_l1554_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1554_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1554_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_14_vector.clone();
                            let key = f64::trunc(v_l1554_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1554_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1554_ix;
                        v_l1554_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1554_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_0_vector.clone();
                    let key = f64::trunc(v_l1554_ix);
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
            v_l1554_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1554_px;
                            v_l1554_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1554_px) < (8.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_0_live.clone()).get(f64::trunc(v_l1554_px))) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l1554_px) < (8.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_0_live.clone();
                    let key = f64::trunc(v_l1554_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_6_val_min = 0.0;
                self.v_randflat_6_val_diff = ((1.0) - (self.v_randflat_6_val_min));
                let _ = ({
                    let buf = self.v_pulser_0_pos_randflat_6.clone();
                    let key = f64::trunc(v_l1554_px);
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
                    let key = f64::trunc(v_l1554_px);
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
                    let key = f64::trunc(v_l1554_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1554_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1554_px;
                        v_l1554_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1554_px) < (8.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_0_live.clone()).get(f64::trunc(v_l1554_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_0_birth.clone()).get(f64::trunc(v_l1554_px))));
                self.v_relage = ((self.v_age) / (3.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_0_live.clone();
                        let key = f64::trunc(v_l1554_px);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = pb::triangle(self.v_relage);
                self.v_ppos = (((self.v_pulser_0_pos_randflat_6.clone())
                    .get(f64::trunc(v_l1554_px)))
                    + ((self.v_age)
                        * ((self.v_pulser_0_pos_randflat_9.clone()).get(f64::trunc(v_l1554_px)))));
                self.v_pwidth = 0.1;
                if pb::truth(
                    (if ((self.v_ppos) - ((self.v_pwidth) / (2.0))) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_0_live.clone();
                        let key = f64::trunc(v_l1554_px);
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
                v_l1554_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1554_ix;
                                v_l1554_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1554_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1554_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_0_vector.clone();
                            let key = f64::trunc(v_l1554_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1554_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1554_ix;
                        v_l1554_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1554_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_sum_28_vector.clone();
                    let key = f64::trunc(v_l1554_ix);
                    let val = (((self.v_pulser_0_vector.clone()).get(f64::trunc(v_l1554_ix)))
                        + ((self.v_pulser_14_vector.clone()).get(f64::trunc(v_l1554_ix))));
                    buf.set(key, val)
                });
            }
        }
        v_l1554_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1554_ix;
                        v_l1554_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1554_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1554_mul_30_val_common =
                    (self.v_sum_28_vector.clone()).get(f64::trunc(v_l1554_ix));
                v_l1554_mul_32_val_common =
                    (self.v_decay_34_vector.clone()).get(f64::trunc(v_l1554_ix));
                let _ = ({
                    let buf = self.v_max_29_vector_r.clone();
                    let key = f64::trunc(v_l1554_ix);
                    let val = max(
                        ((0.0) * (v_l1554_mul_30_val_common)),
                        ((0.0) * (v_l1554_mul_32_val_common)),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_max_29_vector_g.clone();
                    let key = f64::trunc(v_l1554_ix);
                    let val = max(
                        ((1.0) * (v_l1554_mul_30_val_common)),
                        ((0.13333333333333333) * (v_l1554_mul_32_val_common)),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_max_29_vector_b.clone();
                    let key = f64::trunc(v_l1554_ix);
                    let val = max(
                        ((0.0) * (v_l1554_mul_30_val_common)),
                        ((0.8) * (v_l1554_mul_32_val_common)),
                    );
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l5952_index: f64) -> f64 {
        let mut v_l5952_valb: f64 = f64::NAN;
        let mut v_l5952_valg: f64 = f64::NAN;
        let mut v_l5952_valr: f64 = f64::NAN;
        v_l5952_valr = (self.v_max_29_vector_r.clone()).get(f64::trunc(v_l5952_index));
        v_l5952_valg = (self.v_max_29_vector_g.clone()).get(f64::trunc(v_l5952_index));
        v_l5952_valb = (self.v_max_29_vector_b.clone()).get(f64::trunc(v_l5952_index));
        let _ = ({
            self.pb.rgb(
                ((v_l5952_valr) * (v_l5952_valr)),
                ((v_l5952_valg) * (v_l5952_valg)),
                ((v_l5952_valb) * (v_l5952_valb)),
            );
            f64::NAN
        });
        f64::NAN
    }
}
