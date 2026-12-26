// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/NfQfmfQb8eG5zrYCt
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3d5cfd962df67db7a0cd377a06810bbc3e054f915a218f36c29a3e45777bec67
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
    id: "pixelblaze:3d5cfd962df67db7a0cd377a06810bbc3e054f915a218f36c29a3e45777bec67",
    name: "Continuous Cellular Automata",
    source: "Pixelblaze",
    sha256: Some("9b5d7c5366ef87043fbffbb12f7ea304d752b004507297dd648051a968699350"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Param", "number", 0, 100, 50),
        Parameter::new("pb1", "Pan", "number", 0, 100, 50),
        Parameter::new("pb2", "Depth", "number", 0, 100, 50),
        Parameter::new("pb3", "Elim Stripes", "number", 0, 100, 50),
        Parameter::new("pb4", "Random Seeds", "number", 0, 100, 50),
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
    v_add: f64,
    v_c: f64,
    v_cOffset: f64,
    v_col: f64,
    v_columns: f64,
    v_currentRow: f64,
    v_diffMode: f64,
    v_fadeGrid: Grid,
    v_fadeSpeed: f64,
    v_grid: Grid,
    v_h: f64,
    v_livecount: f64,
    v_mCols: f64,
    v_mRows: f64,
    v_mult: f64,
    v_r: f64,
    v_rOffset: f64,
    v_randomSeeds: f64,
    v_rows: f64,
    v_secondcolor: f64,
    v_t1: f64,
    v_timer: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_add = f64::NAN;
        self.v_c = f64::NAN;
        self.v_cOffset = f64::NAN;
        self.v_col = f64::NAN;
        self.v_columns = f64::NAN;
        self.v_currentRow = f64::NAN;
        self.v_diffMode = f64::NAN;
        self.v_fadeSpeed = f64::NAN;
        self.v_h = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mCols = f64::NAN;
        self.v_mRows = f64::NAN;
        self.v_mult = f64::NAN;
        self.v_r = f64::NAN;
        self.v_rOffset = f64::NAN;
        self.v_randomSeeds = f64::NAN;
        self.v_rows = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_mRows = 16.0;
        self.v_mCols = 16.0;
        self.v_rows = 32.0;
        self.v_columns = (((2.0) * (self.v_rows)) + (self.v_mCols));
        self.v_cOffset = (((self.v_columns) - (self.v_mCols)) / (2.0));
        self.v_rOffset = 0.0;
        self.v_fadeSpeed = 0.1;
        self.v_grid = Grid::zeros(self.v_rows);
        let _ = ({
            let items = self.v_grid.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = Buffer::zeros(self.v_columns);
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_fadeGrid = Grid::zeros(self.v_mRows);
        let _ = ({
            let items = self.v_fadeGrid.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = Buffer::zeros(self.v_mCols);
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_add = 0.25;
        self.v_mult = 1.0;
        self.v_diffMode = 0.0;
        self.v_randomSeeds = 0.0;
        let _ = self.f_seed();
        self.v_currentRow = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderParam(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderPan(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderDepth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderElimStripes(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderRandomSeeds(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3782_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.5);
        self.v_currentRow = (((self.v_currentRow) % ((self.v_rows) - (1.0))) + (1.0));
        let _ = ({
            let arg_0: f64 = self.v_currentRow;
            self.f_calcRow(arg_0)
        });
        let _ = self.f_fadeToCurrent();
        f64::NAN
    }
    fn f_calcCell(&mut self, mut v_l2596_row: f64, mut v_l2596_col: f64) -> f64 {
        let mut v_l2596_c: f64 = f64::NAN;
        let mut v_l2596_l: f64 = f64::NAN;
        let mut v_l2596_r: f64 = f64::NAN;
        v_l2596_c = ((self.v_grid.clone()).row(((v_l2596_row) - (1.0)))).get(v_l2596_col);
        v_l2596_l =
            ((self.v_grid.clone()).row(((v_l2596_row) - (1.0)))).get(((v_l2596_col) - (1.0)));
        v_l2596_r =
            ((self.v_grid.clone()).row(((v_l2596_row) - (1.0)))).get(((v_l2596_col) + (1.0)));
        return pb::frac(
            ((((((v_l2596_l) + (v_l2596_c)) + (v_l2596_r)) / (3.0)) * (self.v_mult))
                + (self.v_add)),
        );
        f64::NAN
    }
    fn f_calcRow(&mut self, mut v_l2859_row: f64) -> f64 {
        if pb::truth((if (v_l2859_row) == (0.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        let _ = ({
            let buf = (self.v_grid.clone()).row(v_l2859_row);
            let key = 0.0;
            let val = ((((2.0) * (((self.v_grid.clone()).row(((v_l2859_row) - (1.0)))).get(0.0)))
                + (((self.v_grid.clone()).row(((v_l2859_row) - (1.0)))).get(1.0)))
                / (3.0));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_grid.clone()).row(v_l2859_row);
            let key = ((self.v_columns) - (1.0));
            let val = ((((2.0)
                * (((self.v_grid.clone()).row(((v_l2859_row) - (1.0))))
                    .get(((self.v_columns) - (1.0)))))
                + (((self.v_grid.clone()).row(((v_l2859_row) - (1.0))))
                    .get(((self.v_columns) - (2.0)))))
                / (3.0));
            buf.set(key, val)
        });
        let _ = ({
            self.v_col = 1.0;
            self.v_col
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_col;
                        self.v_col += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_col) < ((self.v_columns) - (1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_grid.clone()).row(v_l2859_row);
                    let key = self.v_col;
                    let val = ({
                        let arg_0: f64 = v_l2859_row;
                        let arg_1: f64 = self.v_col;
                        self.f_calcCell(arg_0, arg_1)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_fadeToCurrent(&mut self) -> f64 {
        let _ = ({
            self.v_r = 0.0;
            self.v_r
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_r;
                        self.v_r += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_r) < (self.v_mRows) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    self.v_c = 0.0;
                    self.v_c
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_c;
                                self.v_c += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_c) < (self.v_mCols) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = (self.v_fadeGrid.clone()).row(self.v_r);
                            let key = self.v_c;
                            let val = (((((self.v_grid.clone())
                                .row(((self.v_r) + (self.v_rOffset))))
                            .get(((self.v_c) + (self.v_cOffset))))
                                * (self.v_fadeSpeed))
                                + (((1.0) - (self.v_fadeSpeed))
                                    * (((self.v_fadeGrid.clone()).row(self.v_r)).get(self.v_c))));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_fixH(&mut self, mut v_l4295_pH: f64) -> f64 {
        return wave((((pb::modulo(v_l4295_pH, 1.0)) - (0.5)) / (2.0)));
        f64::NAN
    }
    fn f_recalc(&mut self) -> f64 {
        let _ = ({
            self.v_r = 1.0;
            self.v_r
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_r;
                        self.v_r += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_r) < (self.v_rows) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let arg_0: f64 = self.v_r;
                    self.f_calcRow(arg_0)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l4013_index: f64,
        mut v_l4013_x: f64,
        mut v_l4013_y: f64,
    ) -> f64 {
        let mut v_l4013_col: f64 = f64::NAN;
        let mut v_l4013_row: f64 = f64::NAN;
        v_l4013_row = f64::floor(((v_l4013_y) * (self.v_mRows)));
        v_l4013_col = f64::floor(((v_l4013_x) * (self.v_mCols)));
        if pb::truth(self.v_diffMode) {
            self.v_v = (if pb::truth((if (v_l4013_col) == (0.0) { 1.0 } else { 0.0 })) {
                0.0
            } else {
                f64::abs(
                    ((((self.v_fadeGrid.clone()).row(v_l4013_row)).get(v_l4013_col))
                        - (((self.v_fadeGrid.clone()).row(v_l4013_row))
                            .get(((v_l4013_col) - (1.0))))),
                )
            });
        } else {
            self.v_v = ((self.v_fadeGrid.clone()).row(v_l4013_row)).get(v_l4013_col);
        }
        self.v_h = (((((1.0) - (self.v_v)) * (0.3)) + (self.v_t1)) % (1.0));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = self.v_h;
                    self.f_fixH(arg_0)
                }),
                1.0,
                ((self.v_v) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_seed(&mut self) -> f64 {
        if pb::truth(self.v_randomSeeds) {
            let _ = ({
                let items = (self.v_grid.clone()).row(0.0);
                let dest = items.clone();
                for ix in 0..items.length() as usize {
                    let next = self.pb.random(1.0);
                    dest.set(ix as f64, next);
                }
                f64::NAN
            });
        } else {
            let _ = ({
                let items = (self.v_grid.clone()).row(0.0);
                let dest = items.clone();
                for ix in 0..items.length() as usize {
                    let next = 0.0;
                    dest.set(ix as f64, next);
                }
                f64::NAN
            });
            let _ = ({
                let buf = (self.v_grid.clone()).row(0.0);
                let key = ((self.v_columns) / (2.0));
                let val = 1.0;
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_sliderDepth(&mut self, mut v_l1926__v: f64) -> f64 {
        self.v_rOffset = f64::floor(((v_l1926__v) * ((self.v_rows) - (self.v_mRows))));
        f64::NAN
    }
    fn f_sliderElimStripes(&mut self, mut v_l2063__v: f64) -> f64 {
        self.v_diffMode = (if (v_l2063__v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderPan(&mut self, mut v_l1859__v: f64) -> f64 {
        self.v_cOffset = f64::floor(((v_l1859__v) * ((self.v_columns) - (self.v_mCols))));
        f64::NAN
    }
    fn f_sliderParam(&mut self, mut v_l1820__v: f64) -> f64 {
        self.v_add = v_l1820__v;
        f64::NAN
    }
    fn f_sliderRandomSeeds(&mut self, mut v_l2191__v: f64) -> f64 {
        if pb::truth(
            (if (self.v_randomSeeds) != (if (v_l2191__v) > (0.5) { 1.0 } else { 0.0 }) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_randomSeeds = (if (v_l2191__v) > (0.5) { 1.0 } else { 0.0 });
            let _ = self.f_seed();
        }
        f64::NAN
    }
}
