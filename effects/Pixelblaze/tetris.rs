// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/V1beCodedByGoogle
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 1c75dcb2133d8df6a677b363c69b920ef9d7d2ebc5254a4babc8b135b4967e0c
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
    id: "pixelblaze:1c75dcb2133d8df6a677b363c69b920ef9d7d2ebc5254a4babc8b135b4967e0c",
    name: "Tetris",
    source: "Pixelblaze",
    sha256: Some("1c75dcb2133d8df6a677b363c69b920ef9d7d2ebc5254a4babc8b135b4967e0c"),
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
    v_H: f64,
    v_W: f64,
    v_board: Buffer,
    v_clearDuration: f64,
    v_clearTimer: f64,
    v_clearingRows: Buffer,
    v_demoMode: f64,
    v_dropSpeed: f64,
    v_dropTimer: f64,
    v_firstFrame: f64,
    v_gameOver: f64,
    v_height: f64,
    v_hues: Buffer,
    v_isClearing: f64,
    v_linePoints: Buffer,
    v_linesCleared: f64,
    v_minX: f64,
    v_minY: f64,
    v_overTimer: f64,
    v_pRot: f64,
    v_pType: f64,
    v_pX: f64,
    v_pY: f64,
    v_score: f64,
    v_shapes: Buffer,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_H = f64::NAN;
        self.v_W = f64::NAN;
        self.v_clearDuration = f64::NAN;
        self.v_clearTimer = f64::NAN;
        self.v_demoMode = f64::NAN;
        self.v_dropSpeed = f64::NAN;
        self.v_dropTimer = f64::NAN;
        self.v_firstFrame = f64::NAN;
        self.v_gameOver = f64::NAN;
        self.v_height = f64::NAN;
        self.v_isClearing = f64::NAN;
        self.v_linesCleared = f64::NAN;
        self.v_minX = f64::NAN;
        self.v_minY = f64::NAN;
        self.v_overTimer = f64::NAN;
        self.v_pRot = f64::NAN;
        self.v_pType = f64::NAN;
        self.v_pX = f64::NAN;
        self.v_pY = f64::NAN;
        self.v_score = f64::NAN;
        self.v_width = f64::NAN;
        self.v_width = 0.0;
        self.v_height = 0.0;
        self.v_minX = 1.0;
        self.v_minY = 1.0;
        self.v_firstFrame = 1.0;
        self.v_W = 16.0;
        self.v_H = 16.0;
        self.v_board = Buffer::zeros(((self.v_W) * (self.v_H)));
        self.v_clearingRows = Buffer::zeros(self.v_H);
        self.v_clearTimer = 0.0;
        self.v_isClearing = 0.0;
        self.v_clearDuration = 500.0;
        self.v_dropTimer = 0.0;
        self.v_dropSpeed = 550.0;
        self.v_gameOver = 0.0;
        self.v_overTimer = 0.0;
        self.v_demoMode = 0.0;
        self.v_score = 0.0;
        self.v_linesCleared = 0.0;
        self.v_linePoints = Buffer::zeros(5.0);
        let _ = (self.v_linePoints.clone()).set(0.0, 0.0);
        let _ = (self.v_linePoints.clone()).set(1.0, 100.0);
        let _ = (self.v_linePoints.clone()).set(2.0, 300.0);
        let _ = (self.v_linePoints.clone()).set(3.0, 500.0);
        let _ = (self.v_linePoints.clone()).set(4.0, 800.0);
        self.v_pType = 0.0;
        self.v_pRot = 0.0;
        self.v_pX = 3.0;
        self.v_pY = 0.0;
        self.v_shapes = Buffer::zeros(28.0);
        let _ = (self.v_shapes.clone()).set(0.0, 3840.0);
        let _ = (self.v_shapes.clone()).set(1.0, 8738.0);
        let _ = (self.v_shapes.clone()).set(2.0, 240.0);
        let _ = (self.v_shapes.clone()).set(3.0, 17476.0);
        let _ = (self.v_shapes.clone()).set(4.0, 17600.0);
        let _ = (self.v_shapes.clone()).set(5.0, 36352.0);
        let _ = (self.v_shapes.clone()).set(6.0, 25664.0);
        let _ = (self.v_shapes.clone()).set(7.0, 3616.0);
        let _ = (self.v_shapes.clone()).set(8.0, 17504.0);
        let _ = (self.v_shapes.clone()).set(9.0, 3712.0);
        let _ = (self.v_shapes.clone()).set(10.0, 50240.0);
        let _ = (self.v_shapes.clone()).set(11.0, 11776.0);
        let _ = (self.v_shapes.clone()).set(12.0, 26112.0);
        let _ = (self.v_shapes.clone()).set(13.0, 26112.0);
        let _ = (self.v_shapes.clone()).set(14.0, 26112.0);
        let _ = (self.v_shapes.clone()).set(15.0, 26112.0);
        let _ = (self.v_shapes.clone()).set(16.0, 1728.0);
        let _ = (self.v_shapes.clone()).set(17.0, 17952.0);
        let _ = (self.v_shapes.clone()).set(18.0, 1728.0);
        let _ = (self.v_shapes.clone()).set(19.0, 17952.0);
        let _ = (self.v_shapes.clone()).set(20.0, 3648.0);
        let _ = (self.v_shapes.clone()).set(21.0, 19520.0);
        let _ = (self.v_shapes.clone()).set(22.0, 19968.0);
        let _ = (self.v_shapes.clone()).set(23.0, 17984.0);
        let _ = (self.v_shapes.clone()).set(24.0, 3168.0);
        let _ = (self.v_shapes.clone()).set(25.0, 9792.0);
        let _ = (self.v_shapes.clone()).set(26.0, 3168.0);
        let _ = (self.v_shapes.clone()).set(27.0, 9792.0);
        self.v_hues = Buffer::zeros(8.0);
        let _ = (self.v_hues.clone()).set(1.0, 0.5);
        let _ = (self.v_hues.clone()).set(2.0, 0.66);
        let _ = (self.v_hues.clone()).set(3.0, 0.08);
        let _ = (self.v_hues.clone()).set(4.0, 0.16);
        let _ = (self.v_hues.clone()).set(5.0, 0.33);
        let _ = (self.v_hues.clone()).set(6.0, 0.8);
        let _ = (self.v_hues.clone()).set(7.0, 0.0);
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
    fn f_beforeRender(&mut self, mut v_l5537_delta: f64) -> f64 {
        if pb::truth(self.v_firstFrame) {
            if pb::truth(
                ({
                    let __lhs = (if (self.v_minX) < (1.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (self.v_minY) < (1.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_width = ((pb::round(((1.0) / (self.v_minX)))) + (1.0));
                self.v_height = ((pb::round(((1.0) / (self.v_minY)))) + (1.0));
                self.v_firstFrame = 0.0;
                let _ = self.f_resetGame();
            }
            return f64::NAN;
        }
        if pb::truth(self.v_gameOver) {
            self.v_overTimer = ((self.v_overTimer) + (v_l5537_delta));
            if pb::truth(
                ({
                    let __lhs = self.v_demoMode;
                    if pb::truth(__lhs) {
                        (if (self.v_overTimer) >= (3000.0) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                let _ = self.f_resetGame();
                return f64::NAN;
            }
            if pb::truth(
                (if !pb::truth(self.v_demoMode) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_overTimer = ((self.v_overTimer) % (1000.0));
            }
            return f64::NAN;
        }
        if pb::truth(self.v_isClearing) {
            self.v_clearTimer = ((self.v_clearTimer) + (v_l5537_delta));
            if pb::truth(
                (if (self.v_clearTimer) >= (self.v_clearDuration) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = self.f_finishClearLines();
            }
            return f64::NAN;
        }
        self.v_dropTimer = ((self.v_dropTimer) + (v_l5537_delta));
        if pb::truth(
            (if (self.v_dropTimer) >= (self.v_dropSpeed) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_dropTimer = 0.0;
            if pb::truth(
                ({
                    let arg_0: f64 = self.v_pX;
                    let arg_1: f64 = ((self.v_pY) + (1.0));
                    let arg_2: f64 = self.v_pRot;
                    self.f_isValid(arg_0, arg_1, arg_2)
                }),
            ) {
                let _ = ({
                    let old = self.v_pY;
                    self.v_pY += 1.0;
                    old
                });
            } else {
                let _ = self.f_lockPiece();
            }
        }
        f64::NAN
    }
    fn f_finishClearLines(&mut self) -> f64 {
        let mut v_l3770_rx: f64 = f64::NAN;
        let mut v_l3770_ry: f64 = f64::NAN;
        let mut v_l3770_y: f64 = f64::NAN;
        v_l3770_y = ((self.v_H) - (1.0));
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3770_y;
                        v_l3770_y -= 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l3770_y) >= (0.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth((self.v_clearingRows.clone()).get(v_l3770_y)) {
                    v_l3770_ry = v_l3770_y;
                    {
                        let mut initial = true;
                        while self.fuel > 0 {
                            self.fuel -= 1;
                            if !initial {
                                let _ = ({
                                    let old = v_l3770_ry;
                                    v_l3770_ry -= 1.0;
                                    old
                                });
                            }
                            initial = false;
                            if !pb::truth((if (v_l3770_ry) > (0.0) { 1.0 } else { 0.0 })) {
                                break;
                            }
                            v_l3770_rx = 0.0;
                            {
                                let mut initial = true;
                                while self.fuel > 0 {
                                    self.fuel -= 1;
                                    if !initial {
                                        let _ = ({
                                            let old = v_l3770_rx;
                                            v_l3770_rx += 1.0;
                                            old
                                        });
                                    }
                                    initial = false;
                                    if !pb::truth(
                                        (if (v_l3770_rx) < (self.v_W) { 1.0 } else { 0.0 }),
                                    ) {
                                        break;
                                    }
                                    let _ = ({
                                        let buf = self.v_board.clone();
                                        let key = (((v_l3770_ry) * (self.v_W)) + (v_l3770_rx));
                                        let val = (self.v_board.clone()).get(
                                            ((((v_l3770_ry) - (1.0)) * (self.v_W)) + (v_l3770_rx)),
                                        );
                                        buf.set(key, val)
                                    });
                                }
                            }
                            let _ = ({
                                let buf = self.v_clearingRows.clone();
                                let key = v_l3770_ry;
                                let val = (self.v_clearingRows.clone()).get(((v_l3770_ry) - (1.0)));
                                buf.set(key, val)
                            });
                        }
                    }
                    v_l3770_rx = 0.0;
                    {
                        let mut initial = true;
                        while self.fuel > 0 {
                            self.fuel -= 1;
                            if !initial {
                                let _ = ({
                                    let old = v_l3770_rx;
                                    v_l3770_rx += 1.0;
                                    old
                                });
                            }
                            initial = false;
                            if !pb::truth((if (v_l3770_rx) < (self.v_W) { 1.0 } else { 0.0 })) {
                                break;
                            }
                            let _ = ({
                                let buf = self.v_board.clone();
                                let key = v_l3770_rx;
                                let val = 0.0;
                                buf.set(key, val)
                            });
                        }
                    }
                    let _ = (self.v_clearingRows.clone()).set(0.0, 0.0);
                    self.v_dropSpeed = max(120.0, ((self.v_dropSpeed) - (15.0)));
                    let _ = ({
                        let old = v_l3770_y;
                        v_l3770_y += 1.0;
                        old
                    });
                }
            }
        }
        self.v_isClearing = 0.0;
        let _ = self.f_spawnPiece();
        f64::NAN
    }
    fn f_getBottomOffset(&mut self, mut v_l1938_type: f64, mut v_l1938_rot: f64) -> f64 {
        let mut v_l1938_x: f64 = f64::NAN;
        let mut v_l1938_y: f64 = f64::NAN;
        v_l1938_y = 3.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1938_y;
                        v_l1938_y -= 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1938_y) >= (0.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1938_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1938_x;
                                v_l1938_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth((if (v_l1938_x) < (4.0) { 1.0 } else { 0.0 })) {
                            break;
                        }
                        if pb::truth(
                            ({
                                let arg_0: f64 = v_l1938_type;
                                let arg_1: f64 = v_l1938_rot;
                                let arg_2: f64 = v_l1938_x;
                                let arg_3: f64 = v_l1938_y;
                                self.f_getShapeBit(arg_0, arg_1, arg_2, arg_3)
                            }),
                        ) {
                            return v_l1938_y;
                        }
                    }
                }
            }
        }
        return 0.0;
        f64::NAN
    }
    fn f_getShapeBit(
        &mut self,
        mut v_l1803_type: f64,
        mut v_l1803_rot: f64,
        mut v_l1803_x: f64,
        mut v_l1803_y: f64,
    ) -> f64 {
        let mut v_l1803_bit: f64 = f64::NAN;
        let mut v_l1803_mask: f64 = f64::NAN;
        v_l1803_mask = (self.v_shapes.clone()).get((((v_l1803_type) * (4.0)) + (v_l1803_rot)));
        v_l1803_bit = ((15.0) - (((v_l1803_y) * (4.0)) + (v_l1803_x)));
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l1803_mask).wrapping_shr(pb::int(v_l1803_bit) as u32),
            )) & pb::int(1.0),
        );
        f64::NAN
    }
    fn f_isValid(
        &mut self,
        mut v_l2116_nx: f64,
        mut v_l2116_ny: f64,
        mut v_l2116_nrot: f64,
    ) -> f64 {
        let mut v_l2116_bx: f64 = f64::NAN;
        let mut v_l2116_by: f64 = f64::NAN;
        let mut v_l2116_x: f64 = f64::NAN;
        let mut v_l2116_y: f64 = f64::NAN;
        v_l2116_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2116_y;
                        v_l2116_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2116_y) < (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l2116_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2116_x;
                                v_l2116_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth((if (v_l2116_x) < (4.0) { 1.0 } else { 0.0 })) {
                            break;
                        }
                        if pb::truth(
                            ({
                                let arg_0: f64 = self.v_pType;
                                let arg_1: f64 = v_l2116_nrot;
                                let arg_2: f64 = v_l2116_x;
                                let arg_3: f64 = v_l2116_y;
                                self.f_getShapeBit(arg_0, arg_1, arg_2, arg_3)
                            }),
                        ) {
                            v_l2116_bx = ((v_l2116_nx) + (v_l2116_x));
                            v_l2116_by = ((v_l2116_ny) + (v_l2116_y));
                            if pb::truth(
                                ({
                                    let __lhs = ({
                                        let __lhs = (if (v_l2116_bx) < (0.0) { 1.0 } else { 0.0 });
                                        if !pb::truth(__lhs) {
                                            (if (v_l2116_bx) >= (self.v_W) { 1.0 } else { 0.0 })
                                        } else {
                                            __lhs
                                        }
                                    });
                                    if !pb::truth(__lhs) {
                                        (if (v_l2116_by) >= (self.v_H) { 1.0 } else { 0.0 })
                                    } else {
                                        __lhs
                                    }
                                }),
                            ) {
                                return 0.0;
                            }
                            if pb::truth(
                                ({
                                    let __lhs = (if (v_l2116_by) >= (0.0) { 1.0 } else { 0.0 });
                                    if pb::truth(__lhs) {
                                        (if ((self.v_board.clone())
                                            .get((((v_l2116_by) * (self.v_W)) + (v_l2116_bx))))
                                            > (0.0)
                                        {
                                            1.0
                                        } else {
                                            0.0
                                        })
                                    } else {
                                        __lhs
                                    }
                                }),
                            ) {
                                return 0.0;
                            }
                        }
                    }
                }
            }
        }
        return 1.0;
        f64::NAN
    }
    fn f_lockPiece(&mut self) -> f64 {
        let mut v_l2746_bx: f64 = f64::NAN;
        let mut v_l2746_by: f64 = f64::NAN;
        let mut v_l2746_foundLines: f64 = f64::NAN;
        let mut v_l2746_full: f64 = f64::NAN;
        let mut v_l2746_level: f64 = f64::NAN;
        let mut v_l2746_toppedOut: f64 = f64::NAN;
        let mut v_l2746_x: f64 = f64::NAN;
        let mut v_l2746_y: f64 = f64::NAN;
        v_l2746_toppedOut = 0.0;
        v_l2746_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2746_y;
                        v_l2746_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2746_y) < (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l2746_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2746_x;
                                v_l2746_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth((if (v_l2746_x) < (4.0) { 1.0 } else { 0.0 })) {
                            break;
                        }
                        if pb::truth(
                            ({
                                let arg_0: f64 = self.v_pType;
                                let arg_1: f64 = self.v_pRot;
                                let arg_2: f64 = v_l2746_x;
                                let arg_3: f64 = v_l2746_y;
                                self.f_getShapeBit(arg_0, arg_1, arg_2, arg_3)
                            }),
                        ) {
                            v_l2746_bx = ((self.v_pX) + (v_l2746_x));
                            v_l2746_by = ((self.v_pY) + (v_l2746_y));
                            if pb::truth((if (v_l2746_by) < (0.0) { 1.0 } else { 0.0 })) {
                                v_l2746_toppedOut = 1.0;
                            } else {
                                if pb::truth(
                                    ({
                                        let __lhs = ({
                                            let __lhs =
                                                (if (v_l2746_by) < (self.v_H) { 1.0 } else { 0.0 });
                                            if pb::truth(__lhs) {
                                                (if (v_l2746_bx) >= (0.0) { 1.0 } else { 0.0 })
                                            } else {
                                                __lhs
                                            }
                                        });
                                        if pb::truth(__lhs) {
                                            (if (v_l2746_bx) < (self.v_W) { 1.0 } else { 0.0 })
                                        } else {
                                            __lhs
                                        }
                                    }),
                                ) {
                                    let _ = ({
                                        let buf = self.v_board.clone();
                                        let key = (((v_l2746_by) * (self.v_W)) + (v_l2746_bx));
                                        let val = ((self.v_pType) + (1.0));
                                        buf.set(key, val)
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        if pb::truth(v_l2746_toppedOut) {
            self.v_gameOver = 1.0;
            self.v_overTimer = 0.0;
            return f64::NAN;
        }
        v_l2746_foundLines = 0.0;
        v_l2746_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2746_y;
                        v_l2746_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2746_y) < (self.v_H) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l2746_full = 1.0;
                v_l2746_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2746_x;
                                v_l2746_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth((if (v_l2746_x) < (self.v_W) { 1.0 } else { 0.0 })) {
                            break;
                        }
                        if pb::truth(
                            (if ((self.v_board.clone())
                                .get((((v_l2746_y) * (self.v_W)) + (v_l2746_x))))
                                == (0.0)
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            v_l2746_full = 0.0;
                            break;
                        }
                    }
                }
                let _ = ({
                    let buf = self.v_clearingRows.clone();
                    let key = v_l2746_y;
                    let val = v_l2746_full;
                    buf.set(key, val)
                });
                if pb::truth(v_l2746_full) {
                    let _ = ({
                        let old = v_l2746_foundLines;
                        v_l2746_foundLines += 1.0;
                        old
                    });
                }
            }
        }
        if pb::truth(
            (if (v_l2746_foundLines) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l2746_level = ((1.0) + (f64::floor(((self.v_linesCleared) / (10.0)))));
            self.v_score = ((self.v_score)
                + (((self.v_linePoints.clone()).get(min(4.0, v_l2746_foundLines)))
                    * (v_l2746_level)));
            self.v_linesCleared = ((self.v_linesCleared) + (v_l2746_foundLines));
            self.v_isClearing = 1.0;
            self.v_clearTimer = 0.0;
        } else {
            let _ = self.f_spawnPiece();
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l6284_index: f64,
        mut v_l6284_x: f64,
        mut v_l6284_y: f64,
    ) -> f64 {
        let mut v_l6284_cell: f64 = f64::NAN;
        let mut v_l6284_flash: f64 = f64::NAN;
        let mut v_l6284_gx: f64 = f64::NAN;
        let mut v_l6284_gy: f64 = f64::NAN;
        let mut v_l6284_progress: f64 = f64::NAN;
        let mut v_l6284_pulse: f64 = f64::NAN;
        let mut v_l6284_px: f64 = f64::NAN;
        let mut v_l6284_py: f64 = f64::NAN;
        if pb::truth(self.v_firstFrame) {
            if pb::truth(
                ({
                    let __lhs = (if (v_l6284_x) > (0.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (v_l6284_x) < (self.v_minX) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_minX = v_l6284_x;
            }
            if pb::truth(
                ({
                    let __lhs = (if (v_l6284_y) > (0.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (v_l6284_y) < (self.v_minY) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_minY = v_l6284_y;
            }
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        }
        v_l6284_gx = f64::floor(((v_l6284_x) * (self.v_W)));
        v_l6284_gy = f64::floor(((v_l6284_y) * (self.v_H)));
        if pb::truth((if (v_l6284_gx) >= (self.v_W) { 1.0 } else { 0.0 })) {
            v_l6284_gx = ((self.v_W) - (1.0));
        }
        if pb::truth((if (v_l6284_gy) >= (self.v_H) { 1.0 } else { 0.0 })) {
            v_l6284_gy = ((self.v_H) - (1.0));
        }
        v_l6284_cell = (self.v_board.clone()).get((((v_l6284_gy) * (self.v_W)) + (v_l6284_gx)));
        if pb::truth((if (v_l6284_cell) > (0.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                ({
                    let __lhs = self.v_isClearing;
                    if pb::truth(__lhs) {
                        (self.v_clearingRows.clone()).get(v_l6284_gy)
                    } else {
                        __lhs
                    }
                }),
            ) {
                v_l6284_progress = ((self.v_clearTimer) / (self.v_clearDuration));
                v_l6284_flash =
                    ((0.5) - ((0.5) * (f64::cos((((v_l6284_progress) * (TAU)) * (3.0))))));
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        (self.v_hues.clone()).get(v_l6284_cell),
                        ((1.0) - (v_l6284_flash)),
                        ((0.85) + ((0.15) * (v_l6284_flash))),
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    let (__arg0, __arg1, __arg2) =
                        ((self.v_hues.clone()).get(v_l6284_cell), 1.0, 0.85);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
            return f64::NAN;
        }
        if pb::truth(
            (if !pb::truth(self.v_isClearing) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l6284_px = ((v_l6284_gx) - (self.v_pX));
            v_l6284_py = ((v_l6284_gy) - (self.v_pY));
            if pb::truth(
                ({
                    let __lhs = ({
                        let __lhs = ({
                            let __lhs = (if (v_l6284_px) >= (0.0) { 1.0 } else { 0.0 });
                            if pb::truth(__lhs) {
                                (if (v_l6284_px) < (4.0) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if (v_l6284_py) >= (0.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    });
                    if pb::truth(__lhs) {
                        (if (v_l6284_py) < (4.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                }),
            ) {
                if pb::truth(
                    ({
                        let arg_0: f64 = self.v_pType;
                        let arg_1: f64 = self.v_pRot;
                        let arg_2: f64 = v_l6284_px;
                        let arg_3: f64 = v_l6284_py;
                        self.f_getShapeBit(arg_0, arg_1, arg_2, arg_3)
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            (self.v_hues.clone()).get(((self.v_pType) + (1.0))),
                            1.0,
                            1.0,
                        );
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                    return f64::NAN;
                }
            }
        }
        if pb::truth(self.v_gameOver) {
            v_l6284_pulse =
                ((0.25) - ((0.25) * (f64::cos((((self.v_overTimer) / (1000.0)) * (TAU))))));
            let _ = ({
                self.pb.hsv(0.0, 1.0, v_l6284_pulse);
                f64::NAN
            });
        } else {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_resetGame(&mut self) -> f64 {
        let mut v_l4314_i: f64 = f64::NAN;
        let mut v_l4314_y: f64 = f64::NAN;
        v_l4314_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l4314_i;
                        v_l4314_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l4314_i) < ((self.v_W) * (self.v_H)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_board.clone();
                    let key = v_l4314_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        v_l4314_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l4314_y;
                        v_l4314_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l4314_y) < (self.v_H) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_clearingRows.clone();
                    let key = v_l4314_y;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        self.v_isClearing = 0.0;
        self.v_dropSpeed = 550.0;
        self.v_gameOver = 0.0;
        self.v_overTimer = 0.0;
        self.v_score = 0.0;
        self.v_linesCleared = 0.0;
        let _ = self.f_spawnPiece();
        f64::NAN
    }
    fn f_showNumberScore(&mut self) -> f64 {
        return self.v_score;
        f64::NAN
    }
    fn f_spawnPiece(&mut self) -> f64 {
        self.v_pType = f64::floor(self.pb.random(7.0));
        self.v_pRot = 0.0;
        self.v_pX = ((f64::floor(((self.v_W) / (2.0)))) - (2.0));
        self.v_pY = ((-(1.0))
            - ({
                let arg_0: f64 = self.v_pType;
                let arg_1: f64 = self.v_pRot;
                self.f_getBottomOffset(arg_0, arg_1)
            }));
        self.v_dropTimer = ((self.v_dropSpeed) * (0.65));
        f64::NAN
    }
    fn f_toggleDemoMode(&mut self, mut v_l5366_isEnabled: f64) -> f64 {
        self.v_demoMode = v_l5366_isEnabled;
        if pb::truth(
            ({
                let __lhs = self.v_demoMode;
                if pb::truth(__lhs) {
                    self.v_gameOver
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = self.f_resetGame();
        }
        f64::NAN
    }
    fn f_triggerDrop(&mut self) -> f64 {
        let mut v_l5073_cellsDropped: f64 = f64::NAN;
        if pb::truth(
            ({
                let __lhs = self.v_gameOver;
                if !pb::truth(__lhs) {
                    self.v_isClearing
                } else {
                    __lhs
                }
            }),
        ) {
            return f64::NAN;
        }
        v_l5073_cellsDropped = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth(
                    ({
                        let arg_0: f64 = self.v_pX;
                        let arg_1: f64 = ((self.v_pY) + (1.0));
                        let arg_2: f64 = self.v_pRot;
                        self.f_isValid(arg_0, arg_1, arg_2)
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let old = self.v_pY;
                    self.v_pY += 1.0;
                    old
                });
                let _ = ({
                    let old = v_l5073_cellsDropped;
                    v_l5073_cellsDropped += 1.0;
                    old
                });
            }
        }
        self.v_score = ((self.v_score) + ((v_l5073_cellsDropped) * (2.0)));
        let _ = self.f_lockPiece();
        self.v_dropTimer = 0.0;
        f64::NAN
    }
    fn f_triggerLeft(&mut self) -> f64 {
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if !pb::truth(self.v_gameOver) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if !pb::truth(self.v_isClearing) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    ({
                        let arg_0: f64 = ((self.v_pX) - (1.0));
                        let arg_1: f64 = self.v_pY;
                        let arg_2: f64 = self.v_pRot;
                        self.f_isValid(arg_0, arg_1, arg_2)
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let old = self.v_pX;
                self.v_pX -= 1.0;
                old
            });
        }
        f64::NAN
    }
    fn f_triggerReset(&mut self) -> f64 {
        let _ = self.f_resetGame();
        f64::NAN
    }
    fn f_triggerRight(&mut self) -> f64 {
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if !pb::truth(self.v_gameOver) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if !pb::truth(self.v_isClearing) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    ({
                        let arg_0: f64 = ((self.v_pX) + (1.0));
                        let arg_1: f64 = self.v_pY;
                        let arg_2: f64 = self.v_pRot;
                        self.f_isValid(arg_0, arg_1, arg_2)
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let old = self.v_pX;
                self.v_pX += 1.0;
                old
            });
        }
        f64::NAN
    }
    fn f_triggerRotate(&mut self) -> f64 {
        let mut v_l4778_nextRot: f64 = f64::NAN;
        if pb::truth(
            ({
                let __lhs = self.v_gameOver;
                if !pb::truth(__lhs) {
                    self.v_isClearing
                } else {
                    __lhs
                }
            }),
        ) {
            return f64::NAN;
        }
        v_l4778_nextRot = (((self.v_pRot) + (1.0)) % (4.0));
        if pb::truth(
            ({
                let arg_0: f64 = self.v_pX;
                let arg_1: f64 = self.v_pY;
                let arg_2: f64 = v_l4778_nextRot;
                self.f_isValid(arg_0, arg_1, arg_2)
            }),
        ) {
            self.v_pRot = v_l4778_nextRot;
        } else {
            if pb::truth(
                ({
                    let arg_0: f64 = ((self.v_pX) - (1.0));
                    let arg_1: f64 = self.v_pY;
                    let arg_2: f64 = v_l4778_nextRot;
                    self.f_isValid(arg_0, arg_1, arg_2)
                }),
            ) {
                let _ = ({
                    let old = self.v_pX;
                    self.v_pX -= 1.0;
                    old
                });
                self.v_pRot = v_l4778_nextRot;
            } else {
                if pb::truth(
                    ({
                        let arg_0: f64 = ((self.v_pX) + (1.0));
                        let arg_1: f64 = self.v_pY;
                        let arg_2: f64 = v_l4778_nextRot;
                        self.f_isValid(arg_0, arg_1, arg_2)
                    }),
                ) {
                    let _ = ({
                        let old = self.v_pX;
                        self.v_pX += 1.0;
                        old
                    });
                    self.v_pRot = v_l4778_nextRot;
                }
            }
        }
        f64::NAN
    }
}
