// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/AJxfoqDaC9avSPTH9
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: bc46f15b9bde3b95772b7511f45d2d2ca088ecd6afc23a98b2e29719e84347c0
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
    id: "pixelblaze:bc46f15b9bde3b95772b7511f45d2d2ca088ecd6afc23a98b2e29719e84347c0",
    name: "neutronorbit",
    source: "Pixelblaze",
    sha256: Some("f481b5c81db69ca38753d207ae9dd5d5f5a907c8a4c855269abea383b5d9b62e"),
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
    v_decay_16_vector: Buffer,
    v_decay_29_vector: Buffer,
    v_decay_3_vector: Buffer,
    v_livecount: f64,
    v_max_0_vector_b: Buffer,
    v_max_0_vector_g: Buffer,
    v_max_0_vector_r: Buffer,
    v_maxpos: f64,
    v_minpos: f64,
    v_ppos: f64,
    v_pulser_17_birth: Buffer,
    v_pulser_17_live: Buffer,
    v_pulser_17_livecount: f64,
    v_pulser_17_nextstart: f64,
    v_pulser_17_vector: Buffer,
    v_pulser_30_birth: Buffer,
    v_pulser_30_live: Buffer,
    v_pulser_30_livecount: f64,
    v_pulser_30_nextstart: f64,
    v_pulser_30_vector: Buffer,
    v_pulser_47_birth: Buffer,
    v_pulser_47_live: Buffer,
    v_pulser_47_livecount: f64,
    v_pulser_47_nextstart: f64,
    v_pulser_47_vector: Buffer,
    v_pulser_4_birth: Buffer,
    v_pulser_4_live: Buffer,
    v_pulser_4_livecount: f64,
    v_pulser_4_nextstart: f64,
    v_pulser_4_vector: Buffer,
    v_pwidth: f64,
    v_relpos: f64,
    v_secondcolor: f64,
    v_spaceval: f64,
    v_time_41_scalar: f64,
    v_timer: f64,
    v_timeval: f64,
    v_wave_19_val_hdiff: f64,
    v_wave_19_val_min: f64,
    v_wave_32_val_hdiff: f64,
    v_wave_32_val_min: f64,
    v_wave_49_val_hdiff: f64,
    v_wave_49_val_min: f64,
    v_wave_55_val_hdiff: f64,
    v_wave_55_val_min: f64,
    v_wave_6_val_hdiff: f64,
    v_wave_6_val_min: f64,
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
        self.v_pulser_17_livecount = f64::NAN;
        self.v_pulser_17_nextstart = f64::NAN;
        self.v_pulser_30_livecount = f64::NAN;
        self.v_pulser_30_nextstart = f64::NAN;
        self.v_pulser_47_livecount = f64::NAN;
        self.v_pulser_47_nextstart = f64::NAN;
        self.v_pulser_4_livecount = f64::NAN;
        self.v_pulser_4_nextstart = f64::NAN;
        self.v_pwidth = f64::NAN;
        self.v_relpos = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_spaceval = f64::NAN;
        self.v_time_41_scalar = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_timeval = f64::NAN;
        self.v_wave_19_val_hdiff = f64::NAN;
        self.v_wave_19_val_min = f64::NAN;
        self.v_wave_32_val_hdiff = f64::NAN;
        self.v_wave_32_val_min = f64::NAN;
        self.v_wave_49_val_hdiff = f64::NAN;
        self.v_wave_49_val_min = f64::NAN;
        self.v_wave_55_val_hdiff = f64::NAN;
        self.v_wave_55_val_min = f64::NAN;
        self.v_wave_6_val_hdiff = f64::NAN;
        self.v_wave_6_val_min = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_clock = 0.0;
        self.v_pulser_47_live = Buffer::zeros(1.0);
        self.v_pulser_47_birth = Buffer::zeros(1.0);
        self.v_pulser_47_livecount = 0.0;
        self.v_pulser_47_nextstart = 0.0;
        self.v_pulser_30_live = Buffer::zeros(1.0);
        self.v_pulser_30_birth = Buffer::zeros(1.0);
        self.v_pulser_30_livecount = 0.0;
        self.v_pulser_30_nextstart = 0.0;
        self.v_pulser_17_live = Buffer::zeros(1.0);
        self.v_pulser_17_birth = Buffer::zeros(1.0);
        self.v_pulser_17_livecount = 0.0;
        self.v_pulser_17_nextstart = 0.0;
        self.v_pulser_4_live = Buffer::zeros(1.0);
        self.v_pulser_4_birth = Buffer::zeros(1.0);
        self.v_pulser_4_livecount = 0.0;
        self.v_pulser_4_nextstart = 0.0;
        self.v_pulser_47_vector = Buffer::zeros(132.0);
        self.v_time_41_scalar = 0.0;
        self.v_pulser_30_vector = Buffer::zeros(132.0);
        self.v_decay_29_vector = Buffer::zeros(132.0);
        self.v_pulser_17_vector = Buffer::zeros(132.0);
        self.v_decay_16_vector = Buffer::zeros(132.0);
        self.v_pulser_4_vector = Buffer::zeros(132.0);
        self.v_decay_3_vector = Buffer::zeros(132.0);
        self.v_max_0_vector_r = Buffer::zeros(132.0);
        self.v_max_0_vector_g = Buffer::zeros(132.0);
        self.v_max_0_vector_b = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l2074_delta: f64) -> f64 {
        let mut v_l2074_ix: f64 = f64::NAN;
        let mut v_l2074_max_0_val_common: f64 = f64::NAN;
        let mut v_l2074_mul_14_val_common: f64 = f64::NAN;
        let mut v_l2074_mul_1_val_common: f64 = f64::NAN;
        let mut v_l2074_mul_27_val_common: f64 = f64::NAN;
        let mut v_l2074_px: f64 = f64::NAN;
        let mut v_l2074_wave_42_val_hdiff: f64 = f64::NAN;
        let mut v_l2074_wave_42_val_min: f64 = f64::NAN;
        self.v_clock = ((self.v_clock) + ((v_l2074_delta) / (1000.0)));
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_47_vector.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_47_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_47_livecount) < (1.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l2074_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2074_px;
                            v_l2074_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_47_live.clone()).get(f64::trunc(v_l2074_px)))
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
            if pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_47_live.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_47_nextstart = ((self.v_clock) + (1.0));
                let _ = ({
                    let buf = self.v_pulser_47_birth.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l2074_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_px;
                        v_l2074_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_47_live.clone()).get(f64::trunc(v_l2074_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_47_birth.clone()).get(f64::trunc(v_l2074_px))));
                self.v_timeval = 1.0;
                self.v_wave_49_val_min = 0.49;
                self.v_wave_49_val_hdiff = (((0.51) - (self.v_wave_49_val_min)) * (0.5));
                self.v_ppos = ((self.v_wave_49_val_min)
                    + ((self.v_wave_49_val_hdiff)
                        * ((1.0) - (f64::cos((((TAU) * (self.v_age)) / (6.0)))))));
                self.v_wave_55_val_min = 0.1;
                self.v_wave_55_val_hdiff = (((0.12) - (self.v_wave_55_val_min)) * (0.5));
                self.v_pwidth = ((self.v_wave_55_val_min)
                    + ((self.v_wave_55_val_hdiff)
                        * ((1.0) - (f64::cos((((TAU) * (self.v_age)) / (0.5)))))));
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l2074_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2074_ix;
                                v_l2074_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2074_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l2074_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = pb::triangle(self.v_relpos);
                        let _ = ({
                            let buf = self.v_pulser_47_vector.clone();
                            let key = f64::trunc(v_l2074_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l2074_wave_42_val_min = 0.7;
        v_l2074_wave_42_val_hdiff = (((0.9) - (v_l2074_wave_42_val_min)) * (0.5));
        self.v_time_41_scalar = ((v_l2074_wave_42_val_min)
            + ((v_l2074_wave_42_val_hdiff)
                * ((1.0) - (f64::cos((((TAU) * (self.v_clock)) / (0.63)))))));
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_30_vector.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_30_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_30_livecount) < (1.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l2074_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2074_px;
                            v_l2074_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_30_live.clone()).get(f64::trunc(v_l2074_px)))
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
            if pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_30_live.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_30_nextstart = ((self.v_clock) + (1.0));
                let _ = ({
                    let buf = self.v_pulser_30_birth.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l2074_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_px;
                        v_l2074_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_30_live.clone()).get(f64::trunc(v_l2074_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_30_birth.clone()).get(f64::trunc(v_l2074_px))));
                self.v_timeval = 1.0;
                self.v_wave_32_val_min = 0.1;
                self.v_wave_32_val_hdiff = (((0.9) - (self.v_wave_32_val_min)) * (0.5));
                self.v_ppos = ((self.v_wave_32_val_min)
                    + ((self.v_wave_32_val_hdiff)
                        * ((1.0) - (f64::cos((((TAU) * ((self.v_age) - (4.0))) / (6.0)))))));
                self.v_pwidth = 0.1;
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l2074_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2074_ix;
                                v_l2074_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2074_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l2074_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_30_vector.clone();
                            let key = f64::trunc(v_l2074_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_decay_29_vector.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = max(
                        (((self.v_decay_29_vector.clone()).get(f64::trunc(v_l2074_ix)))
                            * ({
                                let (__x, __y): (f64, f64) = (2.0, ((-(v_l2074_delta)) / (100.0)));
                                if __x.abs() == 1.0 && !__y.is_finite() {
                                    f64::NAN
                                } else {
                                    pow(__x, __y)
                                }
                            })),
                        (self.v_pulser_30_vector.clone()).get(f64::trunc(v_l2074_ix)),
                    );
                    buf.set(key, val)
                });
            }
        }
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_17_vector.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_17_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_17_livecount) < (1.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l2074_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2074_px;
                            v_l2074_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_17_live.clone()).get(f64::trunc(v_l2074_px)))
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
            if pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_17_live.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_17_nextstart = ((self.v_clock) + (1.0));
                let _ = ({
                    let buf = self.v_pulser_17_birth.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l2074_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_px;
                        v_l2074_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_17_live.clone()).get(f64::trunc(v_l2074_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_17_birth.clone()).get(f64::trunc(v_l2074_px))));
                self.v_timeval = 1.0;
                self.v_wave_19_val_min = 0.1;
                self.v_wave_19_val_hdiff = (((0.9) - (self.v_wave_19_val_min)) * (0.5));
                self.v_ppos = ((self.v_wave_19_val_min)
                    + ((self.v_wave_19_val_hdiff)
                        * ((1.0) - (f64::cos((((TAU) * ((self.v_age) - (2.0))) / (6.0)))))));
                self.v_pwidth = 0.1;
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l2074_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2074_ix;
                                v_l2074_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2074_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l2074_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_17_vector.clone();
                            let key = f64::trunc(v_l2074_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_decay_16_vector.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = max(
                        (((self.v_decay_16_vector.clone()).get(f64::trunc(v_l2074_ix)))
                            * ({
                                let (__x, __y): (f64, f64) = (2.0, ((-(v_l2074_delta)) / (100.0)));
                                if __x.abs() == 1.0 && !__y.is_finite() {
                                    f64::NAN
                                } else {
                                    pow(__x, __y)
                                }
                            })),
                        (self.v_pulser_17_vector.clone()).get(f64::trunc(v_l2074_ix)),
                    );
                    buf.set(key, val)
                });
            }
        }
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_4_vector.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_4_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_4_livecount) < (1.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l2074_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2074_px;
                            v_l2074_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_4_live.clone()).get(f64::trunc(v_l2074_px))) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_4_live.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_4_nextstart = ((self.v_clock) + (1.0));
                let _ = ({
                    let buf = self.v_pulser_4_birth.clone();
                    let key = f64::trunc(v_l2074_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l2074_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_px;
                        v_l2074_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_px) < (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_4_live.clone()).get(f64::trunc(v_l2074_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_4_birth.clone()).get(f64::trunc(v_l2074_px))));
                self.v_timeval = 1.0;
                self.v_wave_6_val_min = 0.1;
                self.v_wave_6_val_hdiff = (((0.9) - (self.v_wave_6_val_min)) * (0.5));
                self.v_ppos = ((self.v_wave_6_val_min)
                    + ((self.v_wave_6_val_hdiff)
                        * ((1.0) - (f64::cos((((TAU) * (self.v_age)) / (6.0)))))));
                self.v_pwidth = 0.1;
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l2074_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2074_ix;
                                v_l2074_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2074_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l2074_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_4_vector.clone();
                            let key = f64::trunc(v_l2074_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_decay_3_vector.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = max(
                        (((self.v_decay_3_vector.clone()).get(f64::trunc(v_l2074_ix)))
                            * ({
                                let (__x, __y): (f64, f64) = (2.0, ((-(v_l2074_delta)) / (100.0)));
                                if __x.abs() == 1.0 && !__y.is_finite() {
                                    f64::NAN
                                } else {
                                    pow(__x, __y)
                                }
                            })),
                        (self.v_pulser_4_vector.clone()).get(f64::trunc(v_l2074_ix)),
                    );
                    buf.set(key, val)
                });
            }
        }
        v_l2074_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2074_ix;
                        v_l2074_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2074_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l2074_mul_1_val_common =
                    (self.v_decay_3_vector.clone()).get(f64::trunc(v_l2074_ix));
                v_l2074_mul_14_val_common =
                    (self.v_decay_16_vector.clone()).get(f64::trunc(v_l2074_ix));
                v_l2074_mul_27_val_common =
                    (self.v_decay_29_vector.clone()).get(f64::trunc(v_l2074_ix));
                v_l2074_max_0_val_common = ((self.v_time_41_scalar)
                    * ((self.v_pulser_47_vector.clone()).get(f64::trunc(v_l2074_ix))));
                let _ = ({
                    let buf = self.v_max_0_vector_r.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = max(
                        max(
                            max(
                                ((1.0) * (v_l2074_mul_1_val_common)),
                                ((1.0) * (v_l2074_mul_14_val_common)),
                            ),
                            ((1.0) * (v_l2074_mul_27_val_common)),
                        ),
                        v_l2074_max_0_val_common,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_max_0_vector_g.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = max(
                        max(
                            max(
                                ((0.4) * (v_l2074_mul_1_val_common)),
                                ((0.0) * (v_l2074_mul_14_val_common)),
                            ),
                            ((0.26666666666666666) * (v_l2074_mul_27_val_common)),
                        ),
                        v_l2074_max_0_val_common,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_max_0_vector_b.clone();
                    let key = f64::trunc(v_l2074_ix);
                    let val = max(
                        max(
                            max(
                                ((0.0) * (v_l2074_mul_1_val_common)),
                                ((0.5333333333333333) * (v_l2074_mul_14_val_common)),
                            ),
                            ((0.26666666666666666) * (v_l2074_mul_27_val_common)),
                        ),
                        v_l2074_max_0_val_common,
                    );
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l8008_index: f64) -> f64 {
        let mut v_l8008_valb: f64 = f64::NAN;
        let mut v_l8008_valg: f64 = f64::NAN;
        let mut v_l8008_valr: f64 = f64::NAN;
        v_l8008_valr = (self.v_max_0_vector_r.clone()).get(f64::trunc(v_l8008_index));
        v_l8008_valg = (self.v_max_0_vector_g.clone()).get(f64::trunc(v_l8008_index));
        v_l8008_valb = (self.v_max_0_vector_b.clone()).get(f64::trunc(v_l8008_index));
        let _ = ({
            self.pb.rgb(
                ((v_l8008_valr) * (v_l8008_valr)),
                ((v_l8008_valg) * (v_l8008_valg)),
                ((v_l8008_valb) * (v_l8008_valb)),
            );
            f64::NAN
        });
        f64::NAN
    }
}
