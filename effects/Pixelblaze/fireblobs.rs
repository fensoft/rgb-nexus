// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/wqyWAxFkD3RHBndoJ
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 12b434d63bba72c18dc19226292c5d8851ceef287776bb81de33fe7459d1f1dc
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
    id: "pixelblaze:12b434d63bba72c18dc19226292c5d8851ceef287776bb81de33fe7459d1f1dc",
    name: "fireblobs",
    source: "Pixelblaze",
    sha256: Some("aa78fe3cbade4f57a2e6d13dd1cd53d00ec11d4528c196476add8647890e1f65"),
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
    v_livecount: f64,
    v_maxpos: f64,
    v_minpos: f64,
    v_ppos: f64,
    v_pulser_22_birth: Buffer,
    v_pulser_22_live: Buffer,
    v_pulser_22_livecount: f64,
    v_pulser_22_nextstart: f64,
    v_pulser_22_pos_randflat_24: Buffer,
    v_pulser_22_vector: Buffer,
    v_pulser_8_birth: Buffer,
    v_pulser_8_live: Buffer,
    v_pulser_8_livecount: f64,
    v_pulser_8_nextstart: f64,
    v_pulser_8_pos_randflat_10: Buffer,
    v_pulser_8_vector: Buffer,
    v_pwidth: f64,
    v_randflat_10_val_diff: f64,
    v_randflat_10_val_min: f64,
    v_randflat_24_val_diff: f64,
    v_randflat_24_val_min: f64,
    v_relage: f64,
    v_relpos: f64,
    v_secondcolor: f64,
    v_spaceval: f64,
    v_sum_0_vector_b: Buffer,
    v_sum_0_vector_g: Buffer,
    v_sum_0_vector_r: Buffer,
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
        self.v_pulser_22_livecount = f64::NAN;
        self.v_pulser_22_nextstart = f64::NAN;
        self.v_pulser_8_livecount = f64::NAN;
        self.v_pulser_8_nextstart = f64::NAN;
        self.v_pwidth = f64::NAN;
        self.v_randflat_10_val_diff = f64::NAN;
        self.v_randflat_10_val_min = f64::NAN;
        self.v_randflat_24_val_diff = f64::NAN;
        self.v_randflat_24_val_min = f64::NAN;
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
        self.v_pulser_22_live = Buffer::zeros(10.0);
        self.v_pulser_22_birth = Buffer::zeros(10.0);
        self.v_pulser_22_livecount = 0.0;
        self.v_pulser_22_nextstart = 0.0;
        self.v_pulser_22_pos_randflat_24 = Buffer::zeros(10.0);
        self.v_pulser_8_live = Buffer::zeros(10.0);
        self.v_pulser_8_birth = Buffer::zeros(10.0);
        self.v_pulser_8_livecount = 0.0;
        self.v_pulser_8_nextstart = 0.0;
        self.v_pulser_8_pos_randflat_10 = Buffer::zeros(10.0);
        self.v_pulser_22_vector = Buffer::zeros(132.0);
        self.v_pulser_8_vector = Buffer::zeros(132.0);
        self.v_sum_0_vector_r = Buffer::zeros(132.0);
        self.v_sum_0_vector_g = Buffer::zeros(132.0);
        self.v_sum_0_vector_b = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l1293_delta: f64) -> f64 {
        let mut v_l1293_ix: f64 = f64::NAN;
        let mut v_l1293_mul_15_val_common: f64 = f64::NAN;
        let mut v_l1293_mul_1_val_common: f64 = f64::NAN;
        let mut v_l1293_px: f64 = f64::NAN;
        self.v_clock = ((self.v_clock) + ((v_l1293_delta) / (1000.0)));
        v_l1293_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1293_ix;
                        v_l1293_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1293_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_22_vector.clone();
                    let key = f64::trunc(v_l1293_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_22_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_22_livecount) < (10.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1293_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1293_px;
                            v_l1293_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1293_px) < (10.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_22_live.clone()).get(f64::trunc(v_l1293_px)))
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
            if pb::truth((if (v_l1293_px) < (10.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_22_live.clone();
                    let key = f64::trunc(v_l1293_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_24_val_min = 0.0;
                self.v_randflat_24_val_diff = ((1.0) - (self.v_randflat_24_val_min));
                let _ = ({
                    let buf = self.v_pulser_22_pos_randflat_24.clone();
                    let key = f64::trunc(v_l1293_px);
                    let val = (({
                        let (__arg0,) = (self.v_randflat_24_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_24_val_min));
                    buf.set(key, val)
                });
                self.v_pulser_22_nextstart = ((self.v_clock) + (0.4));
                let _ = ({
                    let buf = self.v_pulser_22_birth.clone();
                    let key = f64::trunc(v_l1293_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1293_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1293_px;
                        v_l1293_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1293_px) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_22_live.clone()).get(f64::trunc(v_l1293_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_22_birth.clone()).get(f64::trunc(v_l1293_px))));
                self.v_relage = ((self.v_age) / (4.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_22_live.clone();
                        let key = f64::trunc(v_l1293_px);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = pb::triangle(self.v_relage);
                self.v_ppos =
                    (self.v_pulser_22_pos_randflat_24.clone()).get(f64::trunc(v_l1293_px));
                self.v_pwidth = 0.2;
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l1293_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1293_ix;
                                v_l1293_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1293_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1293_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_22_vector.clone();
                            let key = f64::trunc(v_l1293_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1293_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1293_ix;
                        v_l1293_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1293_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_8_vector.clone();
                    let key = f64::trunc(v_l1293_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_8_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_8_livecount) < (10.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1293_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1293_px;
                            v_l1293_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1293_px) < (10.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_8_live.clone()).get(f64::trunc(v_l1293_px))) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l1293_px) < (10.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_8_live.clone();
                    let key = f64::trunc(v_l1293_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_10_val_min = 0.0;
                self.v_randflat_10_val_diff = ((1.0) - (self.v_randflat_10_val_min));
                let _ = ({
                    let buf = self.v_pulser_8_pos_randflat_10.clone();
                    let key = f64::trunc(v_l1293_px);
                    let val = (({
                        let (__arg0,) = (self.v_randflat_10_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_10_val_min));
                    buf.set(key, val)
                });
                self.v_pulser_8_nextstart = ((self.v_clock) + (0.5));
                let _ = ({
                    let buf = self.v_pulser_8_birth.clone();
                    let key = f64::trunc(v_l1293_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1293_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1293_px;
                        v_l1293_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1293_px) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_8_live.clone()).get(f64::trunc(v_l1293_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_8_birth.clone()).get(f64::trunc(v_l1293_px))));
                self.v_relage = ((self.v_age) / (3.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_8_live.clone();
                        let key = f64::trunc(v_l1293_px);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = pb::triangle(self.v_relage);
                self.v_ppos = (self.v_pulser_8_pos_randflat_10.clone()).get(f64::trunc(v_l1293_px));
                self.v_pwidth = 0.2;
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l1293_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1293_ix;
                                v_l1293_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1293_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1293_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_8_vector.clone();
                            let key = f64::trunc(v_l1293_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1293_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1293_ix;
                        v_l1293_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1293_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1293_mul_1_val_common = ((2.0)
                    * (pb::clamp(
                        (self.v_pulser_8_vector.clone()).get(f64::trunc(v_l1293_ix)),
                        0.0,
                        0.5,
                    )));
                v_l1293_mul_15_val_common = ((2.0)
                    * (pb::clamp(
                        (self.v_pulser_22_vector.clone()).get(f64::trunc(v_l1293_ix)),
                        0.0,
                        0.5,
                    )));
                let _ = ({
                    let buf = self.v_sum_0_vector_r.clone();
                    let key = f64::trunc(v_l1293_ix);
                    let val = (((1.0) * (v_l1293_mul_1_val_common))
                        + ((0.5333333333333333) * (v_l1293_mul_15_val_common)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sum_0_vector_g.clone();
                    let key = f64::trunc(v_l1293_ix);
                    let val = (((0.5333333333333333) * (v_l1293_mul_1_val_common))
                        + ((0.13333333333333333) * (v_l1293_mul_15_val_common)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sum_0_vector_b.clone();
                    let key = f64::trunc(v_l1293_ix);
                    let val = (((0.0) * (v_l1293_mul_1_val_common))
                        + ((0.13333333333333333) * (v_l1293_mul_15_val_common)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l4498_index: f64) -> f64 {
        let mut v_l4498_valb: f64 = f64::NAN;
        let mut v_l4498_valg: f64 = f64::NAN;
        let mut v_l4498_valr: f64 = f64::NAN;
        v_l4498_valr = (self.v_sum_0_vector_r.clone()).get(f64::trunc(v_l4498_index));
        v_l4498_valg = (self.v_sum_0_vector_g.clone()).get(f64::trunc(v_l4498_index));
        v_l4498_valb = (self.v_sum_0_vector_b.clone()).get(f64::trunc(v_l4498_index));
        let _ = ({
            self.pb.rgb(
                ((v_l4498_valr) * (v_l4498_valr)),
                ((v_l4498_valg) * (v_l4498_valg)),
                ((v_l4498_valb) * (v_l4498_valb)),
            );
            f64::NAN
        });
        f64::NAN
    }
}
