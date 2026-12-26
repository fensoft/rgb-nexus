// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/WM5MrfsWzjGP2rYbH
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 5c3bca5fbcd2adc20f1e78e3fb5e1562266da277eab3b9517cfbed999814e701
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
    id: "pixelblaze:5c3bca5fbcd2adc20f1e78e3fb5e1562266da277eab3b9517cfbed999814e701",
    name: "portal",
    source: "Pixelblaze",
    sha256: Some("fb66a5ce131ddfda3174a8aa836562318523f3f7e831936f4f9f924da4325d08"),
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
    v_pulser_11_birth: Buffer,
    v_pulser_11_live: Buffer,
    v_pulser_11_livecount: f64,
    v_pulser_11_nextstart: f64,
    v_pulser_11_pos_randnorm_13: Buffer,
    v_pulser_11_vector: Buffer,
    v_pwidth: f64,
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
        self.v_pulser_11_livecount = f64::NAN;
        self.v_pulser_11_nextstart = f64::NAN;
        self.v_pwidth = f64::NAN;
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
        self.v_pulser_11_live = Buffer::zeros(4.0);
        self.v_pulser_11_birth = Buffer::zeros(4.0);
        self.v_pulser_11_livecount = 0.0;
        self.v_pulser_11_nextstart = 0.0;
        self.v_pulser_11_pos_randnorm_13 = Buffer::zeros(4.0);
        self.v_gradient_0_grad_pos =
            Buffer::from_vec(vec![0.0, 0.08, 0.1, 0.18, 0.2, 0.28, 0.3, 0.38, 0.4, 1.0]);
        self.v_gradient_0_grad_r = Buffer::from_vec(vec![
            0.0,
            1.0,
            0.26666666666666666,
            1.0,
            0.26666666666666666,
            1.0,
            0.26666666666666666,
            1.0,
            0.0,
            0.26666666666666666,
        ]);
        self.v_gradient_0_grad_g = Buffer::from_vec(vec![
            0.0,
            0.0,
            0.0,
            0.13333333333333333,
            0.0,
            0.26666666666666666,
            0.0,
            0.4,
            0.0,
            0.0,
        ]);
        self.v_gradient_0_grad_b = Buffer::from_vec(vec![
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.5333333333333333,
        ]);
        self.v_pulser_11_vector = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l1825_delta: f64) -> f64 {
        let mut v_l1825_ix: f64 = f64::NAN;
        let mut v_l1825_px: f64 = f64::NAN;
        self.v_clock = ((self.v_clock) + ((v_l1825_delta) / (1000.0)));
        v_l1825_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1825_ix;
                        v_l1825_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1825_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pulser_11_vector.clone();
                    let key = f64::trunc(v_l1825_ix);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_clock) >= (self.v_pulser_11_nextstart) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_pulser_11_livecount) < (4.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1825_px = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l1825_px;
                            v_l1825_px += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l1825_px) < (4.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        (if !pb::truth((self.v_pulser_11_live.clone()).get(f64::trunc(v_l1825_px)))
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
            if pb::truth((if (v_l1825_px) < (4.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_pulser_11_live.clone();
                    let key = f64::trunc(v_l1825_px);
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_livecount = ((self.v_livecount) + (1.0));
                let _ = ({
                    let buf = self.v_pulser_11_pos_randnorm_13.clone();
                    let key = f64::trunc(v_l1825_px);
                    let val = (((((((self.pb.random(1.0)) + (self.pb.random(1.0)))
                        + (self.pb.random(1.0)))
                        - (1.5))
                        * (0.075))
                        / (0.522))
                        + (0.5));
                    buf.set(key, val)
                });
                self.v_pulser_11_nextstart = ((self.v_clock) + (2.0));
                let _ = ({
                    let buf = self.v_pulser_11_birth.clone();
                    let key = f64::trunc(v_l1825_px);
                    let val = self.v_clock;
                    buf.set(key, val)
                });
            }
        }
        v_l1825_px = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1825_px;
                        v_l1825_px += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1825_px) < (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_pulser_11_live.clone()).get(f64::trunc(v_l1825_px))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_age = ((self.v_clock)
                    - ((self.v_pulser_11_birth.clone()).get(f64::trunc(v_l1825_px))));
                self.v_relage = ((self.v_age) / (4.0));
                if pb::truth((if (self.v_relage) > (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_pulser_11_live.clone();
                        let key = f64::trunc(v_l1825_px);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    self.v_livecount = ((self.v_livecount) - (1.0));
                    continue;
                }
                self.v_timeval = ((1.0) - (self.v_relage));
                self.v_ppos =
                    (self.v_pulser_11_pos_randnorm_13.clone()).get(f64::trunc(v_l1825_px));
                self.v_pwidth = ((0.1) + ((self.v_age) * (0.3)));
                self.v_minpos = max(0.0, ((132.0) * ((self.v_ppos) - ((self.v_pwidth) / (2.0)))));
                self.v_maxpos = min(
                    132.0,
                    ((132.0) * ((self.v_ppos) + ((self.v_pwidth) / (2.0)))),
                );
                v_l1825_ix = self.v_minpos;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1825_ix;
                                v_l1825_ix += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1825_ix) < (self.v_maxpos) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_relpos = ((((v_l1825_ix) / (132.0))
                            - ((self.v_ppos) - ((self.v_pwidth) / (2.0))))
                            / (self.v_pwidth));
                        self.v_spaceval = f64::sin(((self.v_relpos) * (PI)));
                        let _ = ({
                            let buf = self.v_pulser_11_vector.clone();
                            let key = f64::trunc(v_l1825_ix);
                            let val = ((buf.get(key)) + ((self.v_timeval) * (self.v_spaceval)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l1825_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1825_ix;
                        v_l1825_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1825_ix) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_gradient_0_vector_r.clone();
                    let key = f64::trunc(v_l1825_ix);
                    let val = ({
                        let arg_0: f64 =
                            (self.v_pulser_11_vector.clone()).get(f64::trunc(v_l1825_ix));
                        let arg_1: Buffer = self.v_gradient_0_grad_pos.clone();
                        let arg_2: Buffer = self.v_gradient_0_grad_r.clone();
                        self.f_evalGradient(arg_0, arg_1, arg_2, 10.0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_gradient_0_vector_g.clone();
                    let key = f64::trunc(v_l1825_ix);
                    let val = ({
                        let arg_0: f64 =
                            (self.v_pulser_11_vector.clone()).get(f64::trunc(v_l1825_ix));
                        let arg_1: Buffer = self.v_gradient_0_grad_pos.clone();
                        let arg_2: Buffer = self.v_gradient_0_grad_g.clone();
                        self.f_evalGradient(arg_0, arg_1, arg_2, 10.0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_gradient_0_vector_b.clone();
                    let key = f64::trunc(v_l1825_ix);
                    let val = ({
                        let arg_0: f64 =
                            (self.v_pulser_11_vector.clone()).get(f64::trunc(v_l1825_ix));
                        let arg_1: Buffer = self.v_gradient_0_grad_pos.clone();
                        let arg_2: Buffer = self.v_gradient_0_grad_b.clone();
                        self.f_evalGradient(arg_0, arg_1, arg_2, 10.0)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_evalGradient(
        &mut self,
        mut v_l737_val: f64,
        mut v_l737_posls: Buffer,
        mut v_l737_colls: Buffer,
        mut v_l737_count: f64,
    ) -> f64 {
        let mut v_l737_ix: f64 = f64::NAN;
        if pb::truth(
            (if (v_l737_val) <= ((v_l737_posls.clone()).get(0.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (v_l737_colls.clone()).get(0.0);
        }
        if pb::truth(
            (if (v_l737_val) >= ((v_l737_posls.clone()).get(f64::trunc(((v_l737_count) - (1.0))))) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (v_l737_colls.clone()).get(f64::trunc(((v_l737_count) - (1.0))));
        }
        v_l737_ix = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l737_ix;
                        v_l737_ix += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l737_ix) < ((v_l737_count) - (1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if (v_l737_val)
                        < ((v_l737_posls.clone()).get(f64::trunc(((v_l737_ix) + (1.0)))))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    return pb::mix(
                        (v_l737_colls.clone()).get(f64::trunc(v_l737_ix)),
                        (v_l737_colls.clone()).get(f64::trunc(((v_l737_ix) + (1.0)))),
                        (((v_l737_val) - ((v_l737_posls.clone()).get(f64::trunc(v_l737_ix))))
                            / (((v_l737_posls.clone()).get(f64::trunc(((v_l737_ix) + (1.0)))))
                                - ((v_l737_posls.clone()).get(f64::trunc(v_l737_ix))))),
                    );
                }
            }
        }
        return (v_l737_colls.clone()).get(f64::trunc(((v_l737_count) - (1.0))));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3542_index: f64) -> f64 {
        let mut v_l3542_valb: f64 = f64::NAN;
        let mut v_l3542_valg: f64 = f64::NAN;
        let mut v_l3542_valr: f64 = f64::NAN;
        v_l3542_valr = (self.v_gradient_0_vector_r.clone()).get(f64::trunc(v_l3542_index));
        v_l3542_valg = (self.v_gradient_0_vector_g.clone()).get(f64::trunc(v_l3542_index));
        v_l3542_valb = (self.v_gradient_0_vector_b.clone()).get(f64::trunc(v_l3542_index));
        let _ = ({
            self.pb.rgb(
                ((v_l3542_valr) * (v_l3542_valr)),
                ((v_l3542_valg) * (v_l3542_valg)),
                ((v_l3542_valb) * (v_l3542_valb)),
            );
            f64::NAN
        });
        f64::NAN
    }
}
