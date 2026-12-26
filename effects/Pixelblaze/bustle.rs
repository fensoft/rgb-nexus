// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/btqgH98DPPhBRGd78
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: f395526d49698a8cbc8e8c96017fc37b65ed97c56f83a29612ef246b4be2cb87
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
    id: "pixelblaze:f395526d49698a8cbc8e8c96017fc37b65ed97c56f83a29612ef246b4be2cb87",
    name: "bustle",
    source: "Pixelblaze",
    sha256: Some("26c35e54efefcb4670dee81b8048542b23dc71a51b15b856b13ab022921da83e"),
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
    v_max_0_vector_b: Buffer,
    v_max_0_vector_g: Buffer,
    v_max_0_vector_r: Buffer,
    v_maxpos: f64,
    v_minpos: f64,
    v_ppos: f64,
    v_pulser_15_birth: Buffer,
    v_pulser_15_live: Buffer,
    v_pulser_15_livecount: f64,
    v_pulser_15_nextstart: f64,
    v_pulser_15_vector: Buffer,
    v_pulser_27_birth: Buffer,
    v_pulser_27_live: Buffer,
    v_pulser_27_livecount: f64,
    v_pulser_27_nextstart: f64,
    v_pulser_27_vector: Buffer,
    v_pulser_39_birth: Buffer,
    v_pulser_39_live: Buffer,
    v_pulser_39_livecount: f64,
    v_pulser_39_nextstart: f64,
    v_pulser_39_vector: Buffer,
    v_pulser_3_birth: Buffer,
    v_pulser_3_live: Buffer,
    v_pulser_3_livecount: f64,
    v_pulser_3_nextstart: f64,
    v_pulser_3_vector: Buffer,
    v_pwidth: f64,
    v_relpos: f64,
    v_secondcolor: f64,
    v_spaceval: f64,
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
        self.v_pulser_15_livecount = f64::NAN;
        self.v_pulser_15_nextstart = f64::NAN;
        self.v_pulser_27_livecount = f64::NAN;
        self.v_pulser_27_nextstart = f64::NAN;
        self.v_pulser_39_livecount = f64::NAN;
        self.v_pulser_39_nextstart = f64::NAN;
        self.v_pulser_3_livecount = f64::NAN;
        self.v_pulser_3_nextstart = f64::NAN;
        self.v_pwidth = f64::NAN;
        self.v_relpos = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_spaceval = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_timeval = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_clock = 0.0;
        self.v_pulser_39_live = Buffer::zeros(10.0);
        self.v_pulser_39_birth = Buffer::zeros(10.0);
        self.v_pulser_39_livecount = 0.0;
        self.v_pulser_39_nextstart = 0.0;
        self.v_pulser_27_live = Buffer::zeros(10.0);
        self.v_pulser_27_birth = Buffer::zeros(10.0);
        self.v_pulser_27_livecount = 0.0;
        self.v_pulser_27_nextstart = 0.0;
        self.v_pulser_15_live = Buffer::zeros(10.0);
        self.v_pulser_15_birth = Buffer::zeros(10.0);
        self.v_pulser_15_livecount = 0.0;
        self.v_pulser_15_nextstart = 0.0;
        self.v_pulser_3_live = Buffer::zeros(10.0);
        self.v_pulser_3_birth = Buffer::zeros(10.0);
        self.v_pulser_3_livecount = 0.0;
        self.v_pulser_3_nextstart = 0.0;
        self.v_pulser_39_vector = Buffer::zeros(132.0);
        self.v_pulser_27_vector = Buffer::zeros(132.0);
        self.v_pulser_15_vector = Buffer::zeros(132.0);
        self.v_pulser_3_vector = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l1748_delta: f64) -> f64 {
        let mut v_l1748_ix: f64 = f64::NAN;
        let mut v_l1748_mul_13_val_common: f64 = f64::NAN;
        let mut v_l1748_mul_1_val_common: f64 = f64::NAN;
        let mut v_l1748_mul_25_val_common: f64 = f64::NAN;
        let mut v_l1748_mul_37_val_common: f64 = f64::NAN;
        let mut v_l1748_px: f64 = f64::NAN;
        self.v_clock = ((self.v_clock) + ((v_l1748_delta) / (1000.0)));
        v_l1748_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_ix;
                        v_l1748_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_39_vector.clone();
                    let key = v_l1748_ix;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_39_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_39_livecount) < (10.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1748_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1748_px;
                            v_l1748_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_39_live.clone()).get(v_l1748_px)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_39_live.clone();
                    let key = v_l1748_px;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_39_nextstart = ((self.v_clock)
                    + (((((((self.pb.random(1.0)) + (self.pb.random(1.0)))
                        + (self.pb.random(1.0)))
                        - (1.5))
                        * (0.15))
                        / (0.522))
                        + (1.0)));
                let _ = ({
                    let buf = self.v_pulser_39_birth.clone();
                    let key = v_l1748_px;
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1748_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_px;
                        v_l1748_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_39_live.clone()).get(v_l1748_px)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock) - ((self.v_pulser_39_birth.clone()).get(v_l1748_px)));
                self.v_timeval = 1.0;
                self.v_ppos = ((1.2) + ((self.v_age) * (-(0.3))));
                self.v_pwidth = 0.1;
                if pb::truth(
                    (if ((self.v_ppos) + ((self.v_pwidth) / (2.0))) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_39_live.clone();
                        let key = v_l1748_px;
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
                v_l1748_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1748_ix;
                                v_l1748_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1748_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1748_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = (((1.0) - (self.v_relpos)) * ((1.0) - (self.v_relpos)));
                        let _ = ({
                            let buf = self.v_pulser_39_vector.clone();
                            let key = v_l1748_ix;
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1748_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_ix;
                        v_l1748_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_27_vector.clone();
                    let key = v_l1748_ix;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_27_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_27_livecount) < (10.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1748_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1748_px;
                            v_l1748_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_27_live.clone()).get(v_l1748_px)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_27_live.clone();
                    let key = v_l1748_px;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_27_nextstart = ((self.v_clock)
                    + (((((((self.pb.random(1.0)) + (self.pb.random(1.0)))
                        + (self.pb.random(1.0)))
                        - (1.5))
                        * (0.15))
                        / (0.522))
                        + (1.0)));
                let _ = ({
                    let buf = self.v_pulser_27_birth.clone();
                    let key = v_l1748_px;
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1748_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_px;
                        v_l1748_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_27_live.clone()).get(v_l1748_px)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock) - ((self.v_pulser_27_birth.clone()).get(v_l1748_px)));
                self.v_timeval = 1.0;
                self.v_ppos = ((-(0.2)) + ((self.v_age) * (0.3)));
                self.v_pwidth = 0.1;
                if pb::truth(
                    (if ((self.v_ppos) - ((self.v_pwidth) / (2.0))) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_27_live.clone();
                        let key = v_l1748_px;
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
                v_l1748_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1748_ix;
                                v_l1748_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1748_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1748_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = ((self.v_relpos) * (self.v_relpos));
                        let _ = ({
                            let buf = self.v_pulser_27_vector.clone();
                            let key = v_l1748_ix;
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1748_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_ix;
                        v_l1748_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_15_vector.clone();
                    let key = v_l1748_ix;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_15_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_15_livecount) < (10.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1748_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1748_px;
                            v_l1748_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_15_live.clone()).get(v_l1748_px)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_15_live.clone();
                    let key = v_l1748_px;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_15_nextstart = ((self.v_clock)
                    + (((((((self.pb.random(1.0)) + (self.pb.random(1.0)))
                        + (self.pb.random(1.0)))
                        - (1.5))
                        * (0.2))
                        / (0.522))
                        + (1.5)));
                let _ = ({
                    let buf = self.v_pulser_15_birth.clone();
                    let key = v_l1748_px;
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1748_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_px;
                        v_l1748_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_15_live.clone()).get(v_l1748_px)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock) - ((self.v_pulser_15_birth.clone()).get(v_l1748_px)));
                self.v_timeval = 1.0;
                self.v_ppos = ((1.2) + ((self.v_age) * (-(0.6))));
                self.v_pwidth = 0.2;
                if pb::truth(
                    (if ((self.v_ppos) + ((self.v_pwidth) / (2.0))) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_15_live.clone();
                        let key = v_l1748_px;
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
                v_l1748_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1748_ix;
                                v_l1748_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1748_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1748_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = (((1.0) - (self.v_relpos)) * ((1.0) - (self.v_relpos)));
                        let _ = ({
                            let buf = self.v_pulser_15_vector.clone();
                            let key = v_l1748_ix;
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1748_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_ix;
                        v_l1748_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_3_vector.clone();
                    let key = v_l1748_ix;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_3_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_3_livecount) < (10.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1748_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1748_px;
                            v_l1748_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_3_live.clone()).get(v_l1748_px)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                }
            }
            if pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_3_live.clone();
                    let key = v_l1748_px;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_pulser_3_nextstart = ((self.v_clock)
                    + (((((((self.pb.random(1.0)) + (self.pb.random(1.0)))
                        + (self.pb.random(1.0)))
                        - (1.5))
                        * (0.2))
                        / (0.522))
                        + (1.5)));
                let _ = ({
                    let buf = self.v_pulser_3_birth.clone();
                    let key = v_l1748_px;
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1748_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_px;
                        v_l1748_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_px) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_3_live.clone()).get(v_l1748_px)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock) - ((self.v_pulser_3_birth.clone()).get(v_l1748_px)));
                self.v_timeval = 1.0;
                self.v_ppos = ((-(0.2)) + ((self.v_age) * (0.6)));
                self.v_pwidth = 0.2;
                if pb::truth(
                    (if ((self.v_ppos) - ((self.v_pwidth) / (2.0))) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pulser_3_live.clone();
                        let key = v_l1748_px;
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
                v_l1748_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1748_ix;
                                v_l1748_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1748_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1748_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = ((self.v_relpos) * (self.v_relpos));
                        let _ = ({
                            let buf = self.v_pulser_3_vector.clone();
                            let key = v_l1748_ix;
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1748_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1748_ix;
                        v_l1748_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1748_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1748_mul_1_val_common = (self.v_pulser_3_vector.clone()).get(v_l1748_ix);
                v_l1748_mul_13_val_common = (self.v_pulser_15_vector.clone()).get(v_l1748_ix);
                v_l1748_mul_25_val_common = (self.v_pulser_27_vector.clone()).get(v_l1748_ix);
                v_l1748_mul_37_val_common = (self.v_pulser_39_vector.clone()).get(v_l1748_ix);
                let _ = ({
                    let buf = self.v_max_0_vector_r.clone();
                    let key = v_l1748_ix;
                    let val = max(
                        max(
                            max(
                                ((1.0) * (v_l1748_mul_1_val_common)),
                                ((1.0) * (v_l1748_mul_13_val_common)),
                            ),
                            ((1.0) * (v_l1748_mul_25_val_common)),
                        ),
                        ((1.0) * (v_l1748_mul_37_val_common)),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_max_0_vector_g.clone();
                    let key = v_l1748_ix;
                    let val = max(
                        max(
                            max(
                                ((0.0) * (v_l1748_mul_1_val_common)),
                                ((0.0) * (v_l1748_mul_13_val_common)),
                            ),
                            ((0.0) * (v_l1748_mul_25_val_common)),
                        ),
                        ((0.0) * (v_l1748_mul_37_val_common)),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_max_0_vector_b.clone();
                    let key = v_l1748_ix;
                    let val = max(
                        max(
                            max(
                                ((0.8) * (v_l1748_mul_1_val_common)),
                                ((0.8) * (v_l1748_mul_13_val_common)),
                            ),
                            ((0.26666666666666666) * (v_l1748_mul_25_val_common)),
                        ),
                        ((0.26666666666666666) * (v_l1748_mul_37_val_common)),
                    );
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l6573_index: f64) -> f64 {
        let mut v_l6573_valb: f64 = f64::NAN;
        let mut v_l6573_valg: f64 = f64::NAN;
        let mut v_l6573_valr: f64 = f64::NAN;
        v_l6573_valr = (self.v_max_0_vector_r.clone()).get(v_l6573_index);
        v_l6573_valg = (self.v_max_0_vector_g.clone()).get(v_l6573_index);
        v_l6573_valb = (self.v_max_0_vector_b.clone()).get(v_l6573_index);
        let _ = ({
            self.pb.rgb(
                ((v_l6573_valr) * (v_l6573_valr)),
                ((v_l6573_valg) * (v_l6573_valg)),
                ((v_l6573_valb) * (v_l6573_valb)),
            );
            f64::NAN
        });
        f64::NAN
    }
}
