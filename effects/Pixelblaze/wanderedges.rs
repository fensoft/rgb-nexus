// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/GhHsivqRwd88Wvhfy
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 157da79c39ab5efea058bd47947a6e8c2269d6713987cf32a177fb463866b980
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
    id: "pixelblaze:157da79c39ab5efea058bd47947a6e8c2269d6713987cf32a177fb463866b980",
    name: "wanderedges",
    source: "Pixelblaze",
    sha256: Some("b8bd9119274f2fb16c696b5daa82fbcf028b01271b89507ba94299a5027c96f5"),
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
    v_gradient_0_grad_b: Buffer,
    v_gradient_0_grad_g: Buffer,
    v_gradient_0_grad_pos: Buffer,
    v_gradient_0_grad_r: Buffer,
    v_gradient_0_vector_b: Buffer,
    v_gradient_0_vector_g: Buffer,
    v_gradient_0_vector_r: Buffer,
    v_livecount: f64,
    v_maxpos: f64,
    v_minpos: f64,
    v_ppos: f64,
    v_pulser_13_birth: Buffer,
    v_pulser_13_live: Buffer,
    v_pulser_13_livecount: f64,
    v_pulser_13_nextstart: f64,
    v_pulser_13_pos_randflat_15: Buffer,
    v_pulser_13_vector: Buffer,
    v_pwidth: f64,
    v_randflat_15_val_diff: f64,
    v_randflat_15_val_min: f64,
    v_relage: f64,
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
        self.v_pulser_13_livecount = f64::NAN;
        self.v_pulser_13_nextstart = f64::NAN;
        self.v_pwidth = f64::NAN;
        self.v_randflat_15_val_diff = f64::NAN;
        self.v_randflat_15_val_min = f64::NAN;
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
        self.v_pulser_13_live = Buffer::zeros(10.0);
        self.v_pulser_13_birth = Buffer::zeros(10.0);
        self.v_pulser_13_livecount = 0.0;
        self.v_pulser_13_nextstart = 0.0;
        self.v_pulser_13_pos_randflat_15 = Buffer::zeros(10.0);
        self.v_gradient_0_grad_pos = Buffer::from_vec(vec![0.0, 0.2, 0.3, 0.5, 0.7, 0.8, 1.0]);
        self.v_gradient_0_grad_r = Buffer::from_vec(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        self.v_gradient_0_grad_g = Buffer::from_vec(vec![
            0.0,
            0.0,
            0.26666666666666666,
            1.0,
            0.26666666666666666,
            0.0,
            0.0,
        ]);
        self.v_gradient_0_grad_b = Buffer::from_vec(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        self.v_pulser_13_vector = Buffer::zeros(132.0);
        self.v_gradient_0_vector_r = Buffer::zeros(132.0);
        self.v_gradient_0_vector_g = Buffer::zeros(132.0);
        self.v_gradient_0_vector_b = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l1751_delta: f64) -> f64 {
        let mut v_l1751_ix: f64 = f64::NAN;
        let mut v_l1751_px: f64 = f64::NAN;
        self.v_clock = ((self.v_clock) + ((v_l1751_delta) / (1000.0)));
        v_l1751_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1751_ix;
                        v_l1751_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1751_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_13_vector.clone();
                    let key = f64::trunc(v_l1751_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_13_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_13_livecount) < (10.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1751_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1751_px;
                            v_l1751_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1751_px) < (10.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_13_live.clone()).get(f64::trunc(v_l1751_px)))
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
            if pb::truth((if (v_l1751_px) < (10.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_13_live.clone();
                    let key = f64::trunc(v_l1751_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                self.v_randflat_15_val_min = 0.0;
                self.v_randflat_15_val_diff = ((1.0) - (self.v_randflat_15_val_min));
                let _ = ({
                    let buf = self.v_pulser_13_pos_randflat_15.clone();
                    let key = f64::trunc(v_l1751_px);
                    let val = (({
                        let (__arg0,) = (self.v_randflat_15_val_diff,);
                        self.pb.random(__arg0)
                    }) + (self.v_randflat_15_val_min));
                    buf.set(key, val)
                });
                self.v_pulser_13_nextstart = ((self.v_clock) + (0.4));
                let _ = ({
                    let buf = self.v_pulser_13_birth.clone();
                    let key = f64::trunc(v_l1751_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1751_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1751_px;
                        v_l1751_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1751_px) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_13_live.clone()).get(f64::trunc(v_l1751_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_13_birth.clone()).get(f64::trunc(v_l1751_px))));
                self.v_relage = ((self.v_age) / (4.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_13_live.clone();
                        let key = f64::trunc(v_l1751_px);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = f64::sin(((self.v_relage) * (PI)));
                self.v_ppos =
                    (self.v_pulser_13_pos_randflat_15.clone()).get(f64::trunc(v_l1751_px));
                self.v_pwidth = 0.2;
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l1751_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1751_ix;
                                v_l1751_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1751_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1751_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = pb::triangle(self.v_relpos);
                        let _ = ({
                            let buf = self.v_pulser_13_vector.clone();
                            let key = f64::trunc(v_l1751_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1751_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1751_ix;
                        v_l1751_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1751_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_gradient_0_vector_r.clone();
                    let key = f64::trunc(v_l1751_ix);
                    let val = ({
                        let arg_0: f64 = ((1.5)
                            * (pb::clamp(
                                (self.v_pulser_13_vector.clone()).get(f64::trunc(v_l1751_ix)),
                                0.0,
                                0.6666,
                            )));
                        let arg_1: Buffer = self.v_gradient_0_grad_pos.clone();
                        let arg_2: Buffer = self.v_gradient_0_grad_r.clone();
                        self.f_evalGradient(arg_0, arg_1, arg_2, 7.0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_gradient_0_vector_g.clone();
                    let key = f64::trunc(v_l1751_ix);
                    let val = ({
                        let arg_0: f64 = ((1.5)
                            * (pb::clamp(
                                (self.v_pulser_13_vector.clone()).get(f64::trunc(v_l1751_ix)),
                                0.0,
                                0.6666,
                            )));
                        let arg_1: Buffer = self.v_gradient_0_grad_pos.clone();
                        let arg_2: Buffer = self.v_gradient_0_grad_g.clone();
                        self.f_evalGradient(arg_0, arg_1, arg_2, 7.0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_gradient_0_vector_b.clone();
                    let key = f64::trunc(v_l1751_ix);
                    let val = ({
                        let arg_0: f64 = ((1.5)
                            * (pb::clamp(
                                (self.v_pulser_13_vector.clone()).get(f64::trunc(v_l1751_ix)),
                                0.0,
                                0.6666,
                            )));
                        let arg_1: Buffer = self.v_gradient_0_grad_pos.clone();
                        let arg_2: Buffer = self.v_gradient_0_grad_b.clone();
                        self.f_evalGradient(arg_0, arg_1, arg_2, 7.0)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_evalGradient(
        &mut self,
        mut v_l806_val: f64,
        mut v_l806_posls: Buffer,
        mut v_l806_colls: Buffer,
        mut v_l806_count: f64,
    ) -> f64 {
        let mut v_l806_ix: f64 = f64::NAN;
        if pb::truth(
            (if (v_l806_val) <= ((v_l806_posls.clone()).get(0.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (v_l806_colls.clone()).get(0.0);
        }
        if pb::truth(
            (if (v_l806_val) >= ((v_l806_posls.clone()).get(f64::trunc(((v_l806_count) - (1.0))))) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (v_l806_colls.clone()).get(f64::trunc(((v_l806_count) - (1.0))));
        }
        v_l806_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l806_ix;
                        v_l806_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l806_ix) < ((v_l806_count) - (1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if (v_l806_val)
                        < ((v_l806_posls.clone()).get(f64::trunc(((v_l806_ix) + (1.0)))))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    return pb::mix(
                        (v_l806_colls.clone()).get(f64::trunc(v_l806_ix)),
                        (v_l806_colls.clone()).get(f64::trunc(((v_l806_ix) + (1.0)))),
                        (((v_l806_val) - ((v_l806_posls.clone()).get(f64::trunc(v_l806_ix))))
                            / (((v_l806_posls.clone()).get(f64::trunc(((v_l806_ix) + (1.0)))))
                                - ((v_l806_posls.clone()).get(f64::trunc(v_l806_ix))))),
                    );
                }
            }
        }
        return (v_l806_colls.clone()).get(f64::trunc(((v_l806_count) - (1.0))));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3627_index: f64) -> f64 {
        let mut v_l3627_valb: f64 = f64::NAN;
        let mut v_l3627_valg: f64 = f64::NAN;
        let mut v_l3627_valr: f64 = f64::NAN;
        v_l3627_valr = (self.v_gradient_0_vector_r.clone()).get(f64::trunc(v_l3627_index));
        v_l3627_valg = (self.v_gradient_0_vector_g.clone()).get(f64::trunc(v_l3627_index));
        v_l3627_valb = (self.v_gradient_0_vector_b.clone()).get(f64::trunc(v_l3627_index));
        let _ = ({
            self.pb.rgb(
                ((v_l3627_valr) * (v_l3627_valr)),
                ((v_l3627_valg) * (v_l3627_valg)),
                ((v_l3627_valb) * (v_l3627_valb)),
            );
            f64::NAN
        });
        f64::NAN
    }
}
