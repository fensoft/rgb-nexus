// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/yfyrMr8XribsGinBf
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: c8f3a1a191b746098caad5ca8f4860767e75f8e2
// Source: https://github.com/zranger1/PixelblazePatterns/blob/c8f3a1a191b746098caad5ca8f4860767e75f8e2/multisegmentdemo.js
// Source SHA-256: adabb0536acdffb678b1e42a5567e46fc0659a9efd988594cd189354dca71df3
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
    id: "pixelblaze:adabb0536acdffb678b1e42a5567e46fc0659a9efd988594cd189354dca71df3",
    name: "Multisegment Demo",
    source: "Pixelblaze",
    sha256: Some("adabb0536acdffb678b1e42a5567e46fc0659a9efd988594cd189354dca71df3"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Active Segment", "number", 0, 100, 50),
        Parameter::new("pb1", "State", "number", 0, 100, 50),
        Parameter::new("pb2", "Effect", "number", 0, 100, 50),
        Parameter::new("pb3", "Speed", "number", 0, 100, 50),
        Parameter::new("pb4", "Size", "number", 0, 100, 50),
        Parameter::new("pb5", "Segments", "number", 0, 100, 50),
        Parameter::new("pb6", "Enable Web U I", "number", 0, 100, 50),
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
    v_P10: f64,
    v_P3: f64,
    v_P6: f64,
    v___boot: f64,
    v___bri: f64,
    v___dataCols: f64,
    v___effect: f64,
    v___hue: f64,
    v___max_segments: f64,
    v___n_effects: f64,
    v___n_locals: f64,
    v___n_segments: f64,
    v___sat: f64,
    v___size: f64,
    v___speed: f64,
    v___state: f64,
    v___ver: f64,
    v_activeSeg: f64,
    v_b: f64,
    v_fadeLength: f64,
    v_fadeLevel: f64,
    v_fadeTime: f64,
    v_lastColor: f64,
    v_lastEffect: f64,
    v_lastSeg: f64,
    v_lastSize: f64,
    v_lastSpeed: f64,
    v_lastState: f64,
    v_localStore: Buffer,
    v_r1: f64,
    v_r2: f64,
    v_r3: f64,
    v_rngState: f64,
    v_segBri: Buffer,
    v_segEnabled: Buffer,
    v_segNumber: f64,
    v_segPreRender: Buffer,
    v_segRender: Buffer,
    v_segStart: Buffer,
    v_segTable: Grid,
    v_state: f64,
    v_states: Buffer,
    v_v: f64,
    v_w2: f64,
    v_w3: f64,
    v_z_0: Buffer,
    v_z_1: Buffer,
    v_z_10: Buffer,
    v_z_11: Buffer,
    v_z_2: Buffer,
    v_z_3: Buffer,
    v_z_4: Buffer,
    v_z_5: Buffer,
    v_z_6: Buffer,
    v_z_7: Buffer,
    v_z_8: Buffer,
    v_z_9: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_P10 = f64::NAN;
        self.v_P3 = f64::NAN;
        self.v_P6 = f64::NAN;
        self.v___boot = f64::NAN;
        self.v___bri = f64::NAN;
        self.v___dataCols = f64::NAN;
        self.v___effect = f64::NAN;
        self.v___hue = f64::NAN;
        self.v___max_segments = f64::NAN;
        self.v___n_effects = f64::NAN;
        self.v___n_locals = f64::NAN;
        self.v___n_segments = f64::NAN;
        self.v___sat = f64::NAN;
        self.v___size = f64::NAN;
        self.v___speed = f64::NAN;
        self.v___state = f64::NAN;
        self.v___ver = f64::NAN;
        self.v_activeSeg = f64::NAN;
        self.v_b = f64::NAN;
        self.v_fadeLength = f64::NAN;
        self.v_fadeLevel = f64::NAN;
        self.v_fadeTime = f64::NAN;
        self.v_lastColor = f64::NAN;
        self.v_lastEffect = f64::NAN;
        self.v_lastSeg = f64::NAN;
        self.v_lastSize = f64::NAN;
        self.v_lastSpeed = f64::NAN;
        self.v_lastState = f64::NAN;
        self.v_r1 = f64::NAN;
        self.v_r2 = f64::NAN;
        self.v_r3 = f64::NAN;
        self.v_rngState = f64::NAN;
        self.v_segNumber = f64::NAN;
        self.v_state = f64::NAN;
        self.v_v = f64::NAN;
        self.v_w2 = f64::NAN;
        self.v_w3 = f64::NAN;
        self.v___state = 0.0;
        self.v___hue = 1.0;
        self.v___sat = 2.0;
        self.v___bri = 3.0;
        self.v___effect = 4.0;
        self.v___size = 5.0;
        self.v___speed = 6.0;
        self.v___max_segments = 12.0;
        self.v___dataCols = 7.0;
        self.v___n_effects = 19.0;
        self.v___n_locals = 3.0;
        self.v___ver = (-(1.0));
        self.v___n_segments = 4.0;
        self.v___boot = 0.0;
        self.v___state = 0.0;
        self.v_fadeTime = 0.0;
        self.v_fadeLength = 2000.0;
        self.v_fadeLevel = 0.0;
        self.v_segBri = Buffer::zeros(self.v___max_segments);
        self.v_states = Buffer::zeros(3.0);
        let _ = (self.v_states.clone()).set(0.0, 0.0);
        let _ = (self.v_states.clone()).set(1.0, 1.0);
        let _ = (self.v_states.clone()).set(2.0, 2.0);
        self.v_z_0 = Buffer::zeros(self.v___dataCols);
        self.v_z_1 = Buffer::zeros(self.v___dataCols);
        self.v_z_2 = Buffer::zeros(self.v___dataCols);
        self.v_z_3 = Buffer::zeros(self.v___dataCols);
        self.v_z_4 = Buffer::zeros(self.v___dataCols);
        self.v_z_5 = Buffer::zeros(self.v___dataCols);
        self.v_z_6 = Buffer::zeros(self.v___dataCols);
        self.v_z_7 = Buffer::zeros(self.v___dataCols);
        self.v_z_8 = Buffer::zeros(self.v___dataCols);
        self.v_z_9 = Buffer::zeros(self.v___dataCols);
        self.v_z_10 = Buffer::zeros(self.v___dataCols);
        self.v_z_11 = Buffer::zeros(self.v___dataCols);
        self.v_segTable = Grid::zeros(self.v___max_segments);
        self.v_segPreRender = Buffer::zeros(self.v___n_effects);
        self.v_segRender = Buffer::zeros(self.v___n_effects);
        self.v_segStart = Buffer::zeros(((self.v___max_segments) + (1.0)));
        let _ = ({
            let buf = self.v_segStart.clone();
            let key = self.v___max_segments;
            let val = 32765.0;
            buf.set(key, val)
        });
        self.v_segEnabled = Buffer::zeros(self.v___max_segments);
        self.v_localStore = Buffer::zeros(((self.v___n_locals) * (self.v___max_segments)));
        self.v_lastState = 0.0;
        self.v_lastColor = 0.0;
        self.v_lastEffect = 0.0;
        self.v_lastSpeed = 0.0;
        self.v_lastSize = 0.0;
        self.v_activeSeg = 0.0;
        self.v_rngState = self.pb.random(32761.0);
        self.v_segNumber = 0.0;
        let _ = self.f_Initialize();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderActiveSegment(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderState(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderEffect(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderSegments(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderEnableWebUI(arg_0)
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_GetVar(&mut self, mut v_l5861_z: f64, mut v_l5861_index: f64) -> f64 {
        return (self.v_localStore.clone())
            .get((((self.v___n_locals) * (v_l5861_z)) + (v_l5861_index)));
        f64::NAN
    }
    fn f_Initialize(&mut self) -> f64 {
        let mut v_l7114_def_segsize: f64 = f64::NAN;
        let mut v_l7114_i: f64 = f64::NAN;
        let _ = self.f_SetRenderer(0.0, 1.0, 1.0);
        let _ = self.f_SetRenderer(1.0, 2.0, 2.0);
        let _ = self.f_SetRenderer(2.0, 3.0, 3.0);
        let _ = self.f_SetRenderer(3.0, 4.0, 4.0);
        let _ = self.f_SetRenderer(4.0, 5.0, 5.0);
        let _ = self.f_SetRenderer(5.0, 6.0, 6.0);
        let _ = self.f_SetRenderer(6.0, 7.0, 7.0);
        let _ = self.f_SetRenderer(7.0, 8.0, 8.0);
        let _ = self.f_SetRenderer(8.0, 9.0, 9.0);
        let _ = self.f_SetRenderer(9.0, 10.0, 10.0);
        let _ = self.f_SetRenderer(10.0, 11.0, 11.0);
        let _ = self.f_SetRenderer(11.0, 12.0, 12.0);
        let _ = self.f_SetRenderer(12.0, 13.0, 13.0);
        let _ = self.f_SetRenderer(13.0, 14.0, 14.0);
        let _ = self.f_SetRenderer(14.0, 15.0, 15.0);
        let _ = self.f_SetRenderer(15.0, 16.0, 16.0);
        let _ = self.f_SetRenderer(16.0, 17.0, 17.0);
        let _ = self.f_SetRenderer(17.0, 18.0, 18.0);
        let _ = self.f_SetRenderer(18.0, 19.0, 19.0);
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 0.0;
            let val = self.v_z_0.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 1.0;
            let val = self.v_z_1.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 2.0;
            let val = self.v_z_2.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 3.0;
            let val = self.v_z_3.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 4.0;
            let val = self.v_z_4.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 5.0;
            let val = self.v_z_5.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 6.0;
            let val = self.v_z_6.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 7.0;
            let val = self.v_z_7.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 8.0;
            let val = self.v_z_8.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 9.0;
            let val = self.v_z_9.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 10.0;
            let val = self.v_z_10.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segTable.clone();
            let key = 11.0;
            let val = self.v_z_11.clone();
            buf.set(key, val)
        });
        v_l7114_def_segsize = f64::floor(((132.0) / (self.v___n_segments)));
        v_l7114_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l7114_i;
                        v_l7114_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l7114_i) < (self.v___n_segments) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let arg_0: f64 = v_l7114_i;
                    self.f_SetSegState(arg_0, 1.0)
                });
                let _ = ({
                    let arg_0: f64 = v_l7114_i;
                    self.f_SetSegEffect(arg_0, 0.0)
                });
                let _ = ({
                    let arg_0: f64 = v_l7114_i;
                    let arg_1: f64 = ((v_l7114_i) / (self.v___n_segments));
                    let arg_3: f64 = (if pb::truth(((v_l7114_i) % (2.0))) {
                        1.0
                    } else {
                        0.2
                    });
                    self.f_SetSegHSB(arg_0, arg_1, 1.0, arg_3)
                });
                let _ = ({
                    let arg_0: f64 = v_l7114_i;
                    self.f_SetSegSpeed(arg_0, 1.0)
                });
                let _ = ({
                    let arg_0: f64 = v_l7114_i;
                    let arg_1: f64 = v_l7114_def_segsize;
                    self.f_SetSegSize(arg_0, arg_1)
                });
            }
        }
        f64::NAN
    }
    fn f_SetRenderer(
        &mut self,
        mut v_l5774_n: f64,
        mut v_l5774_pre: f64,
        mut v_l5774_rend: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_segPreRender.clone();
            let key = v_l5774_n;
            let val = v_l5774_pre;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_segRender.clone();
            let key = v_l5774_n;
            let val = v_l5774_rend;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_SetSegEffect(&mut self, mut v_l6946_z: f64, mut v_l6946_effect: f64) -> f64 {
        let _ = ({
            let buf = (self.v_segTable.clone()).row(v_l6946_z);
            let key = self.v___effect;
            let val = v_l6946_effect;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_SetSegHSB(
        &mut self,
        mut v_l6651_z: f64,
        mut v_l6651_h: f64,
        mut v_l6651_s: f64,
        mut v_l6651_b: f64,
    ) -> f64 {
        let _ = ({
            let buf = (self.v_segTable.clone()).row(v_l6651_z);
            let key = self.v___hue;
            let val = v_l6651_h;
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_segTable.clone()).row(v_l6651_z);
            let key = self.v___sat;
            let val = v_l6651_s;
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_segTable.clone()).row(v_l6651_z);
            let key = self.v___bri;
            let val = v_l6651_b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_SetSegSize(&mut self, mut v_l6312_z: f64, mut v_l6312_nPixels: f64) -> f64 {
        let mut v_l6312_a: Buffer = Default::default();
        let mut v_l6312_i: f64 = f64::NAN;
        let mut v_l6312_usedPixels: f64 = f64::NAN;
        v_l6312_usedPixels = 0.0;
        v_l6312_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6312_i;
                        v_l6312_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6312_i) < (self.v___n_segments) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l6312_a = (self.v_segTable.clone()).row(v_l6312_i);
                if pb::truth((if (v_l6312_i) == (v_l6312_z) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = v_l6312_a.clone();
                        let key = self.v___size;
                        let val = v_l6312_nPixels;
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = v_l6312_a.clone();
                        let key = self.v___size;
                        let val = pb::clamp(
                            (v_l6312_a.clone()).get(self.v___size),
                            0.0,
                            ((132.0) - (v_l6312_usedPixels)),
                        );
                        buf.set(key, val)
                    });
                }
                v_l6312_usedPixels =
                    ((v_l6312_usedPixels) + ((v_l6312_a.clone()).get(self.v___size)));
            }
        }
        f64::NAN
    }
    fn f_SetSegSpeed(&mut self, mut v_l7047_z: f64, mut v_l7047_speed: f64) -> f64 {
        let _ = ({
            let buf = (self.v_segTable.clone()).row(v_l7047_z);
            let key = self.v___speed;
            let val = v_l7047_speed;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_SetSegState(&mut self, mut v_l6848_z: f64, mut v_l6848_state: f64) -> f64 {
        let _ = ({
            let buf = (self.v_segTable.clone()).row(v_l6848_z);
            let key = self.v___state;
            let val = v_l6848_state;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_SetVar(&mut self, mut v_l5936_z: f64, mut v_l5936_index: f64, mut v_l5936_v: f64) -> f64 {
        let _ = ({
            let buf = self.v_localStore.clone();
            let key = (((self.v___n_locals) * (v_l5936_z)) + (v_l5936_index));
            let val = v_l5936_v;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l15343_delta: f64) -> f64 {
        let mut v_l15343_a: Buffer = Default::default();
        let mut v_l15343_i: f64 = f64::NAN;
        let mut v_l15343_start: f64 = f64::NAN;
        v_l15343_start = 0.0;
        let _ = (match ((self.v_states.clone()).get(self.v___state)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l15343_delta;
                    self.f_fadeIn(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l15343_delta;
                    self.f_normalRun(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l15343_delta;
                    self.f_fadeOut(arg_0)
                })
            }
            _ => f64::NAN,
        });
        let _ = ({
            v_l15343_i = 0.0;
            v_l15343_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l15343_i;
                        v_l15343_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l15343_i) < (self.v___n_segments) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l15343_a = (self.v_segTable.clone()).row(v_l15343_i);
                let _ = ({
                    let buf = self.v_segStart.clone();
                    let key = v_l15343_i;
                    let val = v_l15343_start;
                    buf.set(key, val)
                });
                v_l15343_start = ((v_l15343_start) + ((v_l15343_a.clone()).get(self.v___size)));
                let _ = ({
                    let buf = self.v_segEnabled.clone();
                    let key = v_l15343_i;
                    let val = ({
                        let __lhs = ({
                            let __lhs = (v_l15343_a.clone()).get(self.v___state);
                            if pb::truth(__lhs) {
                                (if ((self.v_segStart.clone()).get(v_l15343_i)) < (132.0) {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if ((v_l15343_a.clone()).get(self.v___size)) > (0.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_segBri.clone();
                    let key = v_l15343_i;
                    let val = (((v_l15343_a.clone()).get(self.v___bri)) * (self.v_fadeLevel));
                    buf.set(key, val)
                });
                if pb::truth((self.v_segEnabled.clone()).get(v_l15343_i)) {
                    let _ = (match ((self.v_segPreRender.clone())
                        .get((v_l15343_a.clone()).get(self.v___effect)))
                        as usize
                    {
                        1 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preDefault(arg_0, arg_1, arg_2)
                            })
                        }
                        2 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preGlitter(arg_0, arg_1, arg_2)
                            })
                        }
                        3 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preRBounce(arg_0, arg_1, arg_2)
                            })
                        }
                        4 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preKITT(arg_0, arg_1, arg_2)
                            })
                        }
                        5 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preBreathe(arg_0, arg_1, arg_2)
                            })
                        }
                        6 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preSlowColor(arg_0, arg_1, arg_2)
                            })
                        }
                        7 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preSnow(arg_0, arg_1, arg_2)
                            })
                        }
                        8 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preChaserUp(arg_0, arg_1, arg_2)
                            })
                        }
                        9 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preChaserDn(arg_0, arg_1, arg_2)
                            })
                        }
                        10 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preStrobe(arg_0, arg_1, arg_2)
                            })
                        }
                        11 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preWipeUp(arg_0, arg_1, arg_2)
                            })
                        }
                        12 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preWipeDown(arg_0, arg_1, arg_2)
                            })
                        }
                        13 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preSpringyTheater(arg_0, arg_1, arg_2)
                            })
                        }
                        14 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preColorTwinkles(arg_0, arg_1, arg_2)
                            })
                        }
                        15 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_prePlasma(arg_0, arg_1, arg_2)
                            })
                        }
                        16 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preRipples(arg_0, arg_1, arg_2)
                            })
                        }
                        17 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preSpinCycle(arg_0, arg_1, arg_2)
                            })
                        }
                        18 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preRainbowUp(arg_0, arg_1, arg_2)
                            })
                        }
                        19 => {
                            ({
                                let arg_0: f64 = v_l15343_i;
                                let arg_1: Buffer = v_l15343_a.clone();
                                let arg_2: f64 = v_l15343_delta;
                                self.f_preRainbowDown(arg_0, arg_1, arg_2)
                            })
                        }
                        _ => f64::NAN,
                    });
                }
            }
        }
        let _ = ({
            let buf = self.v_segStart.clone();
            let key = v_l15343_i;
            let val = 32765.0;
            buf.set(key, val)
        });
        self.v_segNumber = 0.0;
        f64::NAN
    }
    fn f_fadeIn(&mut self, mut v_l14602_delta: f64) -> f64 {
        if pb::truth(self.v___boot) {
            self.v_fadeLevel = 0.0;
            self.v_fadeTime = 0.0;
            return f64::NAN;
        }
        self.v_fadeTime = ((self.v_fadeTime) + (v_l14602_delta));
        if pb::truth((if (self.v_fadeLevel) < (1.0) { 1.0 } else { 0.0 })) {
            self.v_fadeLevel = min(1.0, ((self.v_fadeTime) / (self.v_fadeLength)));
            self.v_fadeLevel = (((self.v_fadeLevel) * (self.v_fadeLevel)) * (self.v_fadeLevel));
        } else {
            self.v_state = 2.0;
            self.v_fadeTime = 0.0;
        }
        f64::NAN
    }
    fn f_fadeOut(&mut self, mut v_l14907_delta: f64) -> f64 {
        self.v_fadeTime = ((self.v_fadeTime) + (v_l14907_delta));
        if pb::truth((if (self.v_fadeLevel) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_fadeLevel = max(
                0.0,
                ((1.0) - (((2.0) * (self.v_fadeTime)) / (self.v_fadeLength))),
            );
            self.v_fadeLevel = (((self.v_fadeLevel) * (self.v_fadeLevel)) * (self.v_fadeLevel));
        } else {
            self.v_state = 0.0;
            self.v_fadeTime = 0.0;
        }
        f64::NAN
    }
    fn f_hsvPickerColor(
        &mut self,
        mut v_l5277_h: f64,
        mut v_l5277_s: f64,
        mut v_l5277_v: f64,
    ) -> f64 {
        if pb::truth((if (self.v___ver) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        if pb::truth(
            (if (self.v_lastColor) != (((v_l5277_h) + (v_l5277_s)) + (v_l5277_v)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = (self.v_segTable.clone()).row(self.v_activeSeg);
                let key = self.v___hue;
                let val = v_l5277_h;
                buf.set(key, val)
            });
            let _ = ({
                let buf = (self.v_segTable.clone()).row(self.v_activeSeg);
                let key = self.v___sat;
                let val = v_l5277_s;
                buf.set(key, val)
            });
            let _ = ({
                let buf = (self.v_segTable.clone()).row(self.v_activeSeg);
                let key = self.v___bri;
                let val = v_l5277_v;
                buf.set(key, val)
            });
            self.v_lastColor = (((v_l5277_h) + (v_l5277_s)) + (v_l5277_v));
        }
        f64::NAN
    }
    fn f_normalRun(&mut self, mut v_l15224_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_pRandom(&mut self, mut v_l9428_seed: f64) -> f64 {
        self.v_rngState = v_l9428_seed;
        return (((self.f_xorShift()) / (100.0)) % (1.0));
        f64::NAN
    }
    fn f_preBreathe(
        &mut self,
        mut v_l10399_z: f64,
        mut v_l10399_a: Buffer,
        mut v_l10399_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l10399_z;
            let arg_2: f64 = max(
                0.05,
                wave(
                    ({
                        let (__arg0,) = (((0.15) * ((v_l10399_a.clone()).get(self.v___speed))),);
                        self.pb.time(__arg0)
                    }),
                ),
            );
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preChaserDn(
        &mut self,
        mut v_l11234_z: f64,
        mut v_l11234_a: Buffer,
        mut v_l11234_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l11234_z;
            let arg_2: f64 = ((1.0)
                - ({
                    let (__arg0,) = (((0.44) * ((v_l11234_a.clone()).get(self.v___speed))),);
                    self.pb.time(__arg0)
                }));
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preChaserUp(
        &mut self,
        mut v_l11158_z: f64,
        mut v_l11158_a: Buffer,
        mut v_l11158_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l11158_z;
            let arg_2: f64 = ({
                let (__arg0,) = (((0.44) * ((v_l11158_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            });
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preColorTwinkles(
        &mut self,
        mut v_l12630_z: f64,
        mut v_l12630_a: Buffer,
        mut v_l12630_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l12630_z;
            let arg_2: f64 = (({
                let (__arg0,) = (((0.8) * ((v_l12630_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            }) * (TAU));
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        let _ = ({
            let arg_0: f64 = v_l12630_z;
            let arg_2: f64 = (({
                let (__arg0,) = (((0.4) * ((v_l12630_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            }) * (TAU));
            self.f_SetVar(arg_0, 1.0, arg_2)
        });
        f64::NAN
    }
    fn f_preDefault(
        &mut self,
        mut v_l9072_z: f64,
        mut v_l9072_a: Buffer,
        mut v_l9072_delta: f64,
    ) -> f64 {
        f64::NAN
    }
    fn f_preGlitter(
        &mut self,
        mut v_l9505_z: f64,
        mut v_l9505_a: Buffer,
        mut v_l9505_delta: f64,
    ) -> f64 {
        let mut v_l9505_delay: f64 = f64::NAN;
        v_l9505_delay = ((v_l9505_delta)
            + ({
                let arg_0: f64 = v_l9505_z;
                self.f_GetVar(arg_0, 0.0)
            }));
        if pb::truth(
            (if (v_l9505_delay) > ((250.0) * ((v_l9505_a.clone()).get(self.v___speed))) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let arg_0: f64 = v_l9505_z;
                let arg_2: f64 = self.pb.random(32765.0);
                self.f_SetVar(arg_0, 1.0, arg_2)
            });
            v_l9505_delay = 0.0;
        }
        let _ = ({
            let arg_0: f64 = v_l9505_z;
            let arg_2: f64 = v_l9505_delay;
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preKITT(
        &mut self,
        mut v_l10057_z: f64,
        mut v_l10057_a: Buffer,
        mut v_l10057_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l10057_z;
            let arg_2: f64 = max(3.0, (((v_l10057_a.clone()).get(self.v___size)) / (5.0)));
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        let _ = ({
            let arg_0: f64 = v_l10057_z;
            let arg_2: f64 = ((pb::triangle(
                ({
                    let (__arg0,) = (((0.2) * ((v_l10057_a.clone()).get(self.v___speed))),);
                    self.pb.time(__arg0)
                }),
            )) * ((v_l10057_a.clone()).get(self.v___size)));
            self.f_SetVar(arg_0, 1.0, arg_2)
        });
        f64::NAN
    }
    fn f_prePlasma(
        &mut self,
        mut v_l13049_z: f64,
        mut v_l13049_a: Buffer,
        mut v_l13049_delta: f64,
    ) -> f64 {
        let mut v_l13049_t1: f64 = f64::NAN;
        v_l13049_t1 = ({
            let (__arg0,) = (((0.2) * ((v_l13049_a.clone()).get(self.v___speed))),);
            self.pb.time(__arg0)
        });
        let _ = ({
            let arg_0: f64 = v_l13049_z;
            let arg_2: f64 = v_l13049_t1;
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        let _ = ({
            let arg_0: f64 = v_l13049_z;
            let arg_2: f64 = ((2.0) * (wave(v_l13049_t1)));
            self.f_SetVar(arg_0, 1.0, arg_2)
        });
        f64::NAN
    }
    fn f_preRBounce(
        &mut self,
        mut v_l9819_z: f64,
        mut v_l9819_a: Buffer,
        mut v_l9819_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l9819_z;
            let arg_2: f64 = wave(
                ({
                    let (__arg0,) = (((0.2) * ((v_l9819_a.clone()).get(self.v___speed))),);
                    self.pb.time(__arg0)
                }),
            );
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preRainbowDown(
        &mut self,
        mut v_l14305_z: f64,
        mut v_l14305_a: Buffer,
        mut v_l14305_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l14305_z;
            let arg_2: f64 = (-({
                let (__arg0,) = (((0.1) * ((v_l14305_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            }));
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preRainbowUp(
        &mut self,
        mut v_l14232_z: f64,
        mut v_l14232_a: Buffer,
        mut v_l14232_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l14232_z;
            let arg_2: f64 = ({
                let (__arg0,) = (((0.1) * ((v_l14232_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            });
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preRipples(
        &mut self,
        mut v_l13385_z: f64,
        mut v_l13385_a: Buffer,
        mut v_l13385_delta: f64,
    ) -> f64 {
        self.v_P10 = ((10.0) / ((v_l13385_a.clone()).get(self.v___size)));
        self.v_P6 = ((6.0) / ((v_l13385_a.clone()).get(self.v___size)));
        self.v_P3 = ((self.v_P6) / (2.0));
        self.v_r1 = ({
            let (__arg0,) = (((0.24) * ((v_l13385_a.clone()).get(self.v___speed))),);
            self.pb.time(__arg0)
        });
        self.v_r2 = ({
            let (__arg0,) = (((0.4) * ((v_l13385_a.clone()).get(self.v___speed))),);
            self.pb.time(__arg0)
        });
        self.v_r3 = wave(
            ({
                let (__arg0,) = (((0.32) * ((v_l13385_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            }),
        );
        f64::NAN
    }
    fn f_preSlowColor(
        &mut self,
        mut v_l10607_z: f64,
        mut v_l10607_a: Buffer,
        mut v_l10607_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l10607_z;
            let arg_2: f64 = ({
                let (__arg0,) = (((0.2) * ((v_l10607_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            });
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preSnow(
        &mut self,
        mut v_l10800_z: f64,
        mut v_l10800_a: Buffer,
        mut v_l10800_delta: f64,
    ) -> f64 {
        let mut v_l10800_delay: f64 = f64::NAN;
        v_l10800_delay = ((v_l10800_delta)
            + ({
                let arg_0: f64 = v_l10800_z;
                self.f_GetVar(arg_0, 0.0)
            }));
        if pb::truth(
            (if (v_l10800_delay) > ((350.0) * ((v_l10800_a.clone()).get(self.v___speed))) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let arg_0: f64 = v_l10800_z;
                let arg_2: f64 = self.pb.random(32765.0);
                self.f_SetVar(arg_0, 1.0, arg_2)
            });
            v_l10800_delay = 0.0;
        }
        let _ = ({
            let arg_0: f64 = v_l10800_z;
            let arg_2: f64 = v_l10800_delay;
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preSpinCycle(
        &mut self,
        mut v_l13873_z: f64,
        mut v_l13873_a: Buffer,
        mut v_l13873_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l13873_z;
            let arg_2: f64 = ({
                let (__arg0,) = (((0.5) * ((v_l13873_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            });
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        let _ = ({
            let arg_0: f64 = v_l13873_z;
            let arg_2: f64 = ((wave(
                ({
                    let (__arg0,) = (((0.25) * ((v_l13873_a.clone()).get(self.v___speed))),);
                    self.pb.time(__arg0)
                }),
            )) * (2.0));
            self.f_SetVar(arg_0, 1.0, arg_2)
        });
        f64::NAN
    }
    fn f_preSpringyTheater(
        &mut self,
        mut v_l12267_z: f64,
        mut v_l12267_a: Buffer,
        mut v_l12267_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l12267_z;
            let arg_2: f64 = f64::floor(
                (({
                    let (__arg0,) = (((0.4) * ((v_l12267_a.clone()).get(self.v___speed))),);
                    self.pb.time(__arg0)
                }) * ((v_l12267_a.clone()).get(self.v___size))),
            );
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        let _ = ({
            let arg_0: f64 = v_l12267_z;
            let arg_2: f64 = max(
                2.0,
                f64::floor(
                    ((pb::triangle(
                        ({
                            let (__arg0,) = (((0.1) * ((v_l12267_a.clone()).get(self.v___speed))),);
                            self.pb.time(__arg0)
                        }),
                    )) * (10.0)),
                ),
            );
            self.f_SetVar(arg_0, 1.0, arg_2)
        });
        f64::NAN
    }
    fn f_preStrobe(
        &mut self,
        mut v_l11480_z: f64,
        mut v_l11480_a: Buffer,
        mut v_l11480_delta: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l11480_z;
            let arg_2: f64 = pb::square(
                ({
                    let (__arg0,) = (((0.01) * ((v_l11480_a.clone()).get(self.v___speed))),);
                    self.pb.time(__arg0)
                }),
                0.25,
            );
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preWipeDown(
        &mut self,
        mut v_l11697_z: f64,
        mut v_l11697_a: Buffer,
        mut v_l11697_delta: f64,
    ) -> f64 {
        let mut v_l11697_index2: f64 = f64::NAN;
        v_l11697_index2 = (((v_l11697_a.clone()).get(self.v___size))
            - (f64::floor(
                (({
                    let (__arg0,) = (((0.035) * ((v_l11697_a.clone()).get(self.v___speed))),);
                    self.pb.time(__arg0)
                }) * ((v_l11697_a.clone()).get(self.v___size))),
            )));
        if pb::truth(
            (if (v_l11697_index2)
                > ({
                    let arg_0: f64 = v_l11697_z;
                    self.f_GetVar(arg_0, 0.0)
                })
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let arg_0: f64 = v_l11697_z;
                let arg_2: f64 = ({
                    let arg_0: f64 = v_l11697_z;
                    self.f_GetVar(arg_0, 1.0)
                });
                self.f_SetVar(arg_0, 2.0, arg_2)
            });
            let _ = ({
                let arg_0: f64 = v_l11697_z;
                let arg_2: f64 = self.pb.time(0.05);
                self.f_SetVar(arg_0, 1.0, arg_2)
            });
        }
        let _ = ({
            let arg_0: f64 = v_l11697_z;
            let arg_2: f64 = v_l11697_index2;
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_preWipeUp(
        &mut self,
        mut v_l11920_z: f64,
        mut v_l11920_a: Buffer,
        mut v_l11920_delta: f64,
    ) -> f64 {
        let mut v_l11920_index2: f64 = f64::NAN;
        v_l11920_index2 = f64::floor(
            (({
                let (__arg0,) = (((0.035) * ((v_l11920_a.clone()).get(self.v___speed))),);
                self.pb.time(__arg0)
            }) * ((v_l11920_a.clone()).get(self.v___size))),
        );
        if pb::truth(
            (if (v_l11920_index2)
                < ({
                    let arg_0: f64 = v_l11920_z;
                    self.f_GetVar(arg_0, 0.0)
                })
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let arg_0: f64 = v_l11920_z;
                let arg_2: f64 = ({
                    let arg_0: f64 = v_l11920_z;
                    self.f_GetVar(arg_0, 2.0)
                });
                self.f_SetVar(arg_0, 1.0, arg_2)
            });
            let _ = ({
                let arg_0: f64 = v_l11920_z;
                let arg_2: f64 = self.pb.time(0.05);
                self.f_SetVar(arg_0, 2.0, arg_2)
            });
        }
        let _ = ({
            let arg_0: f64 = v_l11920_z;
            let arg_2: f64 = v_l11920_index2;
            self.f_SetVar(arg_0, 0.0, arg_2)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l15960_index: f64) -> f64 {
        if pb::truth(
            (if (v_l15960_index) >= ((self.v_segStart.clone()).get(((self.v_segNumber) + (1.0)))) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let old = self.v_segNumber;
                self.v_segNumber += 1.0;
                old
            });
        }
        if pb::truth((self.v_segEnabled.clone()).get(self.v_segNumber)) {
            let _ = (match ((self.v_segRender.clone())
                .get(((self.v_segTable.clone()).row(self.v_segNumber)).get(self.v___effect)))
                as usize
            {
                1 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderDefault(arg_0, arg_1, arg_2)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderGlitter(arg_0, arg_1, arg_2)
                    })
                }
                3 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderRBounce(arg_0, arg_1, arg_2)
                    })
                }
                4 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderKITT(arg_0, arg_1, arg_2)
                    })
                }
                5 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderBreathe(arg_0, arg_1, arg_2)
                    })
                }
                6 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderSlowColor(arg_0, arg_1, arg_2)
                    })
                }
                7 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderSnow(arg_0, arg_1, arg_2)
                    })
                }
                8 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderChaser(arg_0, arg_1, arg_2)
                    })
                }
                9 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderChaser(arg_0, arg_1, arg_2)
                    })
                }
                10 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderStrobe(arg_0, arg_1, arg_2)
                    })
                }
                11 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderWipe(arg_0, arg_1, arg_2)
                    })
                }
                12 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderWipe(arg_0, arg_1, arg_2)
                    })
                }
                13 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderSpringyTheater(arg_0, arg_1, arg_2)
                    })
                }
                14 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderColorTwinkles(arg_0, arg_1, arg_2)
                    })
                }
                15 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderPlasma(arg_0, arg_1, arg_2)
                    })
                }
                16 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderRipples(arg_0, arg_1, arg_2)
                    })
                }
                17 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderSpinCycle(arg_0, arg_1, arg_2)
                    })
                }
                18 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderRainbow(arg_0, arg_1, arg_2)
                    })
                }
                19 => {
                    ({
                        let arg_0: f64 = self.v_segNumber;
                        let arg_1: Buffer = (self.v_segTable.clone()).row(self.v_segNumber);
                        let arg_2: f64 = v_l15960_index;
                        self.f_renderRainbow(arg_0, arg_1, arg_2)
                    })
                }
                _ => f64::NAN,
            });
        } else {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_renderBreathe(
        &mut self,
        mut v_l10489_z: f64,
        mut v_l10489_a: Buffer,
        mut v_l10489_index: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (v_l10489_a.clone()).get(self.v___hue),
                (v_l10489_a.clone()).get(self.v___sat),
                (({
                    let arg_0: f64 = v_l10489_z;
                    self.f_GetVar(arg_0, 0.0)
                }) * ((self.v_segBri.clone()).get(v_l10489_z))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderChaser(
        &mut self,
        mut v_l11312_z: f64,
        mut v_l11312_a: Buffer,
        mut v_l11312_index: f64,
    ) -> f64 {
        let mut v_l11312_bri: f64 = f64::NAN;
        v_l11312_bri = f64::sin(
            ((({
                let arg_0: f64 = v_l11312_z;
                self.f_GetVar(arg_0, 0.0)
            }) * ((v_l11312_a.clone()).get(self.v___size)))
                + ((v_l11312_index) - ((self.v_segStart.clone()).get(v_l11312_z)))),
        );
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (v_l11312_a.clone()).get(self.v___hue),
                (v_l11312_a.clone()).get(self.v___sat),
                ((v_l11312_bri) * ((self.v_segBri.clone()).get(v_l11312_z))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderColorTwinkles(
        &mut self,
        mut v_l12760_z: f64,
        mut v_l12760_a: Buffer,
        mut v_l12760_index: f64,
    ) -> f64 {
        let mut v_l12760_h: f64 = f64::NAN;
        let mut v_l12760_i: f64 = f64::NAN;
        let mut v_l12760_v: f64 = f64::NAN;
        v_l12760_i = ((v_l12760_index) - ((self.v_segStart.clone()).get(v_l12760_z)));
        v_l12760_h = f64::sin(
            (((v_l12760_i) / (3.0))
                + ((TAU)
                    * (f64::sin(
                        (((v_l12760_i) / (2.0))
                            + ({
                                let arg_0: f64 = v_l12760_z;
                                self.f_GetVar(arg_0, 0.0)
                            })),
                    )))),
        );
        v_l12760_v = wave(
            ((((v_l12760_i) / (3.0)) / (TAU))
                + (f64::sin(
                    (((v_l12760_i) / (2.0))
                        + ({
                            let arg_0: f64 = v_l12760_z;
                            self.f_GetVar(arg_0, 1.0)
                        })),
                ))),
        );
        v_l12760_v = (((v_l12760_v) * (v_l12760_v)) * (v_l12760_v));
        v_l12760_v = (if pb::truth((if (v_l12760_v) > (0.1) { 1.0 } else { 0.0 })) {
            ((v_l12760_v) * ((self.v_segBri.clone()).get(v_l12760_z)))
        } else {
            0.0
        });
        let _ = ({
            self.pb.hsv(v_l12760_h, 1.0, v_l12760_v);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderDefault(
        &mut self,
        mut v_l9108_z: f64,
        mut v_l9108_a: Buffer,
        mut v_l9108_index: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (v_l9108_a.clone()).get(self.v___hue),
                (v_l9108_a.clone()).get(self.v___sat),
                (self.v_segBri.clone()).get(v_l9108_z),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderGlitter(
        &mut self,
        mut v_l9691_z: f64,
        mut v_l9691_a: Buffer,
        mut v_l9691_index: f64,
    ) -> f64 {
        self.v_b = (({
            let arg_0: f64 = ({
                let arg_0: f64 = v_l9691_z;
                self.f_GetVar(arg_0, 1.0)
            });
            self.f_pRandom(arg_0)
        }) * (v_l9691_index));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                0.0,
                ((1.0) - ((self.v_b) * (0.03))),
                (((self.v_b) * (self.v_b)) * (self.v_b)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderKITT(
        &mut self,
        mut v_l10187_z: f64,
        mut v_l10187_a: Buffer,
        mut v_l10187_index: f64,
    ) -> f64 {
        let mut v_l10187_bri: f64 = f64::NAN;
        v_l10187_bri = ((1.0)
            - (pb::clamp(
                ((f64::abs(
                    (((v_l10187_index) - ((self.v_segStart.clone()).get(v_l10187_z)))
                        - ({
                            let arg_0: f64 = v_l10187_z;
                            self.f_GetVar(arg_0, 1.0)
                        })),
                )) / ({
                    let arg_0: f64 = v_l10187_z;
                    self.f_GetVar(arg_0, 0.0)
                })),
                0.0,
                1.0,
            )));
        v_l10187_bri =
            (((v_l10187_bri) * (v_l10187_bri)) * ((self.v_segBri.clone()).get(v_l10187_z)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (v_l10187_a.clone()).get(self.v___hue),
                (v_l10187_a.clone()).get(self.v___sat),
                v_l10187_bri,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderPlasma(
        &mut self,
        mut v_l13167_z: f64,
        mut v_l13167_a: Buffer,
        mut v_l13167_index: f64,
    ) -> f64 {
        let mut v_l13167_v: f64 = f64::NAN;
        v_l13167_v = wave(
            ((({
                let arg_0: f64 = v_l13167_z;
                self.f_GetVar(arg_0, 1.0)
            }) + (((v_l13167_index) - ((self.v_segStart.clone()).get(v_l13167_z)))
                / ((v_l13167_a.clone()).get(self.v___size))))
                % (1.0)),
        );
        v_l13167_v = (((v_l13167_v) * (v_l13167_v)) * (v_l13167_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l13167_z;
                    self.f_GetVar(arg_0, 0.0)
                }),
                ((1.5) - (v_l13167_v)),
                ((v_l13167_v) * ((self.v_segBri.clone()).get(v_l13167_z))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderRBounce(
        &mut self,
        mut v_l9899_z: f64,
        mut v_l9899_a: Buffer,
        mut v_l9899_index: f64,
    ) -> f64 {
        let mut v_l9899_h: f64 = f64::NAN;
        v_l9899_h = (({
            let arg_0: f64 = v_l9899_z;
            self.f_GetVar(arg_0, 0.0)
        }) + (((v_l9899_index) - ((self.v_segStart.clone()).get(v_l9899_z)))
            / ((v_l9899_a.clone()).get(self.v___size))));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (v_l9899_h, 1.0, (self.v_segBri.clone()).get(v_l9899_z));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderRainbow(
        &mut self,
        mut v_l14381_z: f64,
        mut v_l14381_a: Buffer,
        mut v_l14381_index: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (({
                    let arg_0: f64 = v_l14381_z;
                    self.f_GetVar(arg_0, 0.0)
                }) + (((v_l14381_index) - ((self.v_segStart.clone()).get(v_l14381_z)))
                    / ((v_l14381_a.clone()).get(self.v___size)))),
                (v_l14381_a.clone()).get(self.v___sat),
                (self.v_segBri.clone()).get(v_l14381_z),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderRipples(
        &mut self,
        mut v_l13572_z: f64,
        mut v_l13572_a: Buffer,
        mut v_l13572_index: f64,
    ) -> f64 {
        let mut v_l13572_w1: f64 = f64::NAN;
        v_l13572_index = ((v_l13572_index) - ((self.v_segStart.clone()).get(v_l13572_z)));
        v_l13572_w1 = ((2.0) * ((wave((((v_l13572_index) * (self.v_P10)) + (self.v_r1)))) - (0.5)));
        v_l13572_w1 = ((v_l13572_w1) * (v_l13572_w1));
        self.v_w2 = ((2.0) * ((wave((((v_l13572_index) * (self.v_P6)) - (self.v_r2)))) - (0.5)));
        self.v_w3 = ((2.0) * ((wave((((v_l13572_index) * (self.v_P3)) + (self.v_r3)))) - (0.5)));
        self.v_v = ((((v_l13572_w1) + (self.v_w2)) + (self.v_w3)) / (3.0));
        self.v_v = (((self.v_v) * (self.v_v)) * ((self.v_segBri.clone()).get(v_l13572_z)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (v_l13572_a.clone()).get(self.v___hue),
                (((v_l13572_a.clone()).get(self.v___sat)) - ((self.v_v) / (2.0))),
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderSlowColor(
        &mut self,
        mut v_l10682_z: f64,
        mut v_l10682_a: Buffer,
        mut v_l10682_index: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l10682_z;
                    self.f_GetVar(arg_0, 0.0)
                }),
                (v_l10682_a.clone()).get(self.v___sat),
                (self.v_segBri.clone()).get(v_l10682_z),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderSnow(
        &mut self,
        mut v_l10983_z: f64,
        mut v_l10983_a: Buffer,
        mut v_l10983_index: f64,
    ) -> f64 {
        self.v_b = ({
            let arg_0: f64 = (({
                let arg_0: f64 = v_l10983_z;
                self.f_GetVar(arg_0, 1.0)
            }) * (v_l10983_index));
            self.f_pRandom(arg_0)
        });
        if pb::truth((if (self.v_b) > (0.94) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.rgb(1.0, 1.0, 1.0);
                f64::NAN
            });
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    (v_l10983_a.clone()).get(self.v___hue),
                    (v_l10983_a.clone()).get(self.v___sat),
                    (self.v_segBri.clone()).get(v_l10983_z),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_renderSpinCycle(
        &mut self,
        mut v_l13994_z: f64,
        mut v_l13994_a: Buffer,
        mut v_l13994_index: f64,
    ) -> f64 {
        let mut v_l13994_h: f64 = f64::NAN;
        let mut v_l13994_i: f64 = f64::NAN;
        let mut v_l13994_t1: f64 = f64::NAN;
        v_l13994_i = ((v_l13994_index) / (132.0));
        v_l13994_t1 = ({
            let arg_0: f64 = v_l13994_z;
            self.f_GetVar(arg_0, 0.0)
        });
        v_l13994_h = (((v_l13994_i) * ((5.0) + ((v_l13994_t1) * (5.0))))
            + ({
                let arg_0: f64 = v_l13994_z;
                self.f_GetVar(arg_0, 1.0)
            }));
        v_l13994_h = (((v_l13994_h) % (0.5)) + (v_l13994_t1));
        self.v_v = pb::triangle((((v_l13994_i) * (5.0)) + ((v_l13994_t1) * (10.0))));
        self.v_v =
            ((((self.v_v) * (self.v_v)) * (self.v_v)) * ((self.v_segBri.clone()).get(v_l13994_z)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (v_l13994_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderSpringyTheater(
        &mut self,
        mut v_l12434_z: f64,
        mut v_l12434_a: Buffer,
        mut v_l12434_index: f64,
    ) -> f64 {
        let mut v_l12434_v: f64 = f64::NAN;
        v_l12434_v = (if ((({
            let arg_0: f64 = v_l12434_z;
            self.f_GetVar(arg_0, 0.0)
        }) + ((v_l12434_index) - ((self.v_segStart.clone()).get(v_l12434_z))))
            % ({
                let arg_0: f64 = v_l12434_z;
                self.f_GetVar(arg_0, 1.0)
            }))
            == (0.0)
        {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (v_l12434_a.clone()).get(self.v___hue),
                (v_l12434_a.clone()).get(self.v___sat),
                ((v_l12434_v) * ((self.v_segBri.clone()).get(v_l12434_z))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderStrobe(
        &mut self,
        mut v_l11568_z: f64,
        mut v_l11568_a: Buffer,
        mut v_l11568_index: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (v_l11568_a.clone()).get(self.v___hue),
                (v_l11568_a.clone()).get(self.v___sat),
                (((self.v_segBri.clone()).get(v_l11568_z))
                    * ({
                        let arg_0: f64 = v_l11568_z;
                        self.f_GetVar(arg_0, 0.0)
                    })),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderWipe(
        &mut self,
        mut v_l12129_z: f64,
        mut v_l12129_a: Buffer,
        mut v_l12129_index: f64,
    ) -> f64 {
        let mut v_l12129_h: f64 = f64::NAN;
        v_l12129_h = (if pb::truth(
            (if ((v_l12129_index) - ((self.v_segStart.clone()).get(v_l12129_z)))
                <= ({
                    let arg_0: f64 = v_l12129_z;
                    self.f_GetVar(arg_0, 0.0)
                })
            {
                1.0
            } else {
                0.0
            }),
        ) {
            ({
                let arg_0: f64 = v_l12129_z;
                self.f_GetVar(arg_0, 2.0)
            })
        } else {
            ({
                let arg_0: f64 = v_l12129_z;
                self.f_GetVar(arg_0, 1.0)
            })
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) =
                (v_l12129_h, 1.0, (self.v_segBri.clone()).get(v_l12129_z));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderActiveSegment(&mut self, mut v_l4258_v: f64) -> f64 {
        if pb::truth((if (self.v___ver) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        self.v_lastSeg = self.v_activeSeg;
        self.v_activeSeg = f64::ceil(((v_l4258_v) * ((self.v___n_segments) - (1.0))));
        f64::NAN
    }
    fn f_sliderEffect(&mut self, mut v_l4539_v: f64) -> f64 {
        if pb::truth((if (self.v___ver) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        v_l4539_v = f64::floor(((v_l4539_v) * ((self.v___n_effects) - (1.0))));
        if pb::truth(
            (if (self.v_lastEffect) != (v_l4539_v) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = (self.v_segTable.clone()).row(self.v_activeSeg);
                let key = self.v___effect;
                let val = v_l4539_v;
                buf.set(key, val)
            });
            self.v_lastEffect = v_l4539_v;
        }
        f64::NAN
    }
    fn f_sliderEnableWebUI(&mut self, mut v_l5688_v: f64) -> f64 {
        self.v___ver = (if pb::truth((if (v_l5688_v) > (0.5) { 1.0 } else { 0.0 })) {
            (-(1.0))
        } else {
            2.0
        });
        f64::NAN
    }
    fn f_sliderSegments(&mut self, mut v_l5511_v: f64) -> f64 {
        let mut v_l5511_s: f64 = f64::NAN;
        if pb::truth((if (self.v___ver) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        v_l5511_s = ((1.0) + (f64::floor(((v_l5511_v) * ((self.v___max_segments) - (1.0))))));
        if pb::truth(
            (if (v_l5511_s) != (self.v___n_segments) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v___n_segments = v_l5511_s;
            let _ = self.f_Initialize();
        }
        f64::NAN
    }
    fn f_sliderSize(&mut self, mut v_l5007_v: f64) -> f64 {
        if pb::truth((if (self.v___ver) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        if pb::truth(
            (if (self.v_activeSeg) >= ((-(1.0)) + (self.v___n_segments)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        v_l5007_v = f64::floor(((v_l5007_v) * ((132.0) - (1.0))));
        if pb::truth(
            (if (self.v_lastSize) != (v_l5007_v) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = (self.v_segTable.clone()).row(self.v_activeSeg);
                let key = self.v___size;
                let val = v_l5007_v;
                buf.set(key, val)
            });
            self.v_lastSize = v_l5007_v;
        }
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l4722_v: f64) -> f64 {
        if pb::truth((if (self.v___ver) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        if pb::truth(
            (if (self.v_lastSpeed) != (v_l4722_v) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = (self.v_segTable.clone()).row(self.v_activeSeg);
                let key = self.v___speed;
                let val = ((0.0005) + ((1.0) - (v_l4722_v)));
                buf.set(key, val)
            });
            self.v_lastSpeed = v_l4722_v;
        }
        f64::NAN
    }
    fn f_sliderState(&mut self, mut v_l4390_v: f64) -> f64 {
        if pb::truth((if (self.v___ver) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        if pb::truth(
            (if (self.v_lastState) != (v_l4390_v) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = (self.v_segTable.clone()).row(self.v_activeSeg);
                let key = self.v___state;
                let val = f64::floor(v_l4390_v);
                buf.set(key, val)
            });
        }
        self.v_lastState = v_l4390_v;
        f64::NAN
    }
    fn f_xorShift(&mut self) -> f64 {
        self.v_rngState = f64::from(
            pb::int(self.v_rngState)
                ^ pb::int(f64::from(
                    pb::int(self.v_rngState).wrapping_shr(pb::int(7.0) as u32),
                )),
        );
        self.v_rngState = f64::from(
            pb::int(self.v_rngState)
                ^ pb::int(f64::from(
                    pb::int(self.v_rngState).wrapping_shl(pb::int(9.0) as u32),
                )),
        );
        self.v_rngState = f64::from(
            pb::int(self.v_rngState)
                ^ pb::int(f64::from(
                    pb::int(self.v_rngState).wrapping_shr(pb::int(8.0) as u32),
                )),
        );
        return self.v_rngState;
        f64::NAN
    }
}
