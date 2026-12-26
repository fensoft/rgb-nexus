// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/zsKxPZHLmNkpjqWvL
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Jeff Vyduna
// Source SHA-256: 6f3245e50ee3f586cee050615ac6443fcac37033ea7c4fb566be8b02222a1ed3
// ASCII SHA-256: 703dfed17d1efcbb19d348c1cffa009daccc59c5e739d1b1fa1dac4ed16ccd97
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
    id: "pixelblaze:6f3245e50ee3f586cee050615ac6443fcac37033ea7c4fb566be8b02222a1ed3",
    name: "scrolling text marquee 2D",
    source: "Pixelblaze",
    sha256: Some("6f3245e50ee3f586cee050615ac6443fcac37033ea7c4fb566be8b02222a1ed3"),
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
    v__bank: f64,
    v_bank: f64,
    v_bit: f64,
    v_bufferPointer: f64,
    v_byte: f64,
    v_byteHolder: Buffer,
    v_charCols: f64,
    v_charIndex: f64,
    v_charRows: f64,
    v_character: Buffer,
    v_col: f64,
    v_colIndex: f64,
    v_colShiftPeriod: f64,
    v_element: f64,
    v_fontBitmap: Grid,
    v_fontCharCount: f64,
    v_hue: f64,
    v_matrixCols: f64,
    v_matrixRows: f64,
    v_message: Buffer,
    v_messageColPointer: f64,
    v_messageCols: f64,
    v_messageLength: f64,
    v_original: f64,
    v_renderBuffer: Grid,
    v_row: f64,
    v_sat: f64,
    v_speed: f64,
    v_timer: f64,
    v_v: f64,
    v_word: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v__bank = f64::NAN;
        self.v_bank = f64::NAN;
        self.v_bit = f64::NAN;
        self.v_bufferPointer = f64::NAN;
        self.v_byte = f64::NAN;
        self.v_charCols = f64::NAN;
        self.v_charIndex = f64::NAN;
        self.v_charRows = f64::NAN;
        self.v_col = f64::NAN;
        self.v_colIndex = f64::NAN;
        self.v_colShiftPeriod = f64::NAN;
        self.v_element = f64::NAN;
        self.v_fontCharCount = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_matrixCols = f64::NAN;
        self.v_matrixRows = f64::NAN;
        self.v_messageColPointer = f64::NAN;
        self.v_messageCols = f64::NAN;
        self.v_messageLength = f64::NAN;
        self.v_original = f64::NAN;
        self.v_row = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_word = f64::NAN;
        self.v_speed = 3.0;
        self.v_messageLength = 12.0;
        self.v_message = Buffer::zeros(self.v_messageLength);
        let _ = (self.v_message.clone()).set(0.0, 32.0);
        let _ = (self.v_message.clone()).set(1.0, 32.0);
        let _ = (self.v_message.clone()).set(2.0, 72.0);
        let _ = (self.v_message.clone()).set(3.0, 101.0);
        let _ = (self.v_message.clone()).set(4.0, 108.0);
        let _ = (self.v_message.clone()).set(5.0, 108.0);
        let _ = (self.v_message.clone()).set(6.0, 111.0);
        let _ = (self.v_message.clone()).set(7.0, 30.0);
        let _ = (self.v_message.clone()).set(8.0, 33.0);
        let _ = (self.v_message.clone()).set(9.0, 31.0);
        self.v_charRows = 8.0;
        self.v_charCols = 8.0;
        self.v_fontCharCount = 128.0;
        self.v_fontBitmap = Grid::zeros(self.v_charRows);
        let _ = ({
            self.v_row = 0.0;
            self.v_row
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_row;
                        self.v_row += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_row) < (self.v_charRows) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fontBitmap.clone();
                    let key = self.v_row;
                    let val = Buffer::zeros(((self.v_fontCharCount) / (4.0)));
                    buf.set(key, val)
                });
            }
        }
        self.v_character = Buffer::zeros(self.v_charRows);
        self.v_matrixRows = 8.0;
        self.v_matrixCols = 8.0;
        self.v_renderBuffer = Grid::zeros(self.v_matrixRows);
        let _ = ({
            self.v_row = 0.0;
            self.v_row
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_row;
                        self.v_row += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_row) < (self.v_matrixRows) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_renderBuffer.clone();
                    let key = self.v_row;
                    let val = Buffer::zeros(self.v_matrixCols);
                    buf.set(key, val)
                });
            }
        }
        self.v_timer = 0.0;
        self.v_colShiftPeriod = (((1000.0) / (self.v_speed)) / (self.v_charCols));
        self.v_hue = 0.05;
        self.v_sat = 0.9;
        self.v_bufferPointer = 0.0;
        self.v_messageCols = ((self.v_messageLength) * (self.v_charCols));
        self.v_messageColPointer = 0.0;
        self.v_byteHolder = Buffer::zeros(4.0);

        for (i, glyph) in crate::compiled::ascii::GLYPHS.iter().enumerate() {
            let [a, b, c, d, e, f, g, h] = glyph.map(f64::from);
            self.f_storeCharacter((i + 32) as f64, a, b, c, d, e, f, g, h);
        }
        let _ = self.f_storeCharacter(30.0, 0.0, 60.0, 66.0, 4.0, 8.0, 0.0, 8.0, 0.0);
        let _ = self.f_fetchCharacter(30.0);
        let _ = (self.v_character.clone()).set(7.0, 8.0);
        let _ = self.f_storeCharacter2(31.0);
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
    fn f_beforeRender(&mut self, mut v_l3298_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l3298_delta));
        if pb::truth(
            (if (self.v_timer) > (self.v_colShiftPeriod) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_timer = ((self.v_timer) - (self.v_colShiftPeriod));
            let _ = self.f_loadNextCol();
        }
        f64::NAN
    }
    fn f_fetchCharacter(&mut self, mut v_l10083_charIndex: f64) -> f64 {
        let mut v_l10083_row: f64 = f64::NAN;
        self.v_element = f64::floor(((v_l10083_charIndex) / (4.0)));
        self.v_bank = ((v_l10083_charIndex) % (4.0));
        v_l10083_row = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l10083_row;
                        v_l10083_row += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l10083_row) < (self.v_charRows) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_character.clone();
                    let key = v_l10083_row;
                    let val = ({
                        let arg_0: f64 = v_l10083_row;
                        let arg_1: f64 = self.v_element;
                        let arg_2: f64 = self.v_bank;
                        self.f_unpackByte(arg_0, arg_1, arg_2)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_loadNextCol(&mut self) -> f64 {
        self.v_charIndex = (self.v_message.clone())
            .get(f64::floor(((self.v_messageColPointer) / (self.v_charCols))));
        let _ = ({
            let arg_0: f64 = self.v_charIndex;
            self.f_fetchCharacter(arg_0)
        });
        self.v_colIndex = ((self.v_messageColPointer) % (self.v_charCols));
        let _ = ({
            self.v_row = 0.0;
            self.v_row
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_row;
                        self.v_row += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_row) < (self.v_charRows) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_bit = (if (f64::from(
                    pb::int(f64::from(
                        pb::int((self.v_character.clone()).get(self.v_row))
                            .wrapping_shl(pb::int(self.v_colIndex) as u32),
                    )) & pb::int(128.0),
                )) == (128.0)
                {
                    1.0
                } else {
                    0.0
                });
                let _ = ({
                    let buf = (self.v_renderBuffer.clone()).row(self.v_row);
                    let key = self.v_bufferPointer;
                    let val = self.v_bit;
                    buf.set(key, val)
                });
            }
        }
        self.v_bufferPointer = (((self.v_bufferPointer) + (1.0)) % (self.v_matrixCols));
        self.v_messageColPointer = (((self.v_messageColPointer) + (1.0)) % (self.v_messageCols));
        f64::NAN
    }
    fn f_packByte(
        &mut self,
        mut v_l10919_row: f64,
        mut v_l10919_element: f64,
        mut v_l10919_bank: f64,
        mut v_l10919_byte: f64,
    ) -> f64 {
        self.v_original = ((self.v_fontBitmap.clone()).row(v_l10919_row)).get(v_l10919_element);
        let _ = ({
            self.v__bank = 0.0;
            self.v__bank
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v__bank;
                        self.v__bank += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v__bank) < (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_byteHolder.clone();
                    let key = self.v__bank;
                    let val = f64::from(
                        pb::int(f64::from(
                            pb::int(f64::from(
                                pb::int(f64::from(
                                    pb::int(self.v_original)
                                        .wrapping_shl(pb::int(((self.v__bank) * (8.0))) as u32),
                                )) & pb::int(65280.0),
                            ))
                            .wrapping_shr(pb::int(8.0) as u32),
                        )) & pb::int(255.0),
                    );
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let buf = self.v_byteHolder.clone();
            let key = v_l10919_bank;
            let val = v_l10919_byte;
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_fontBitmap.clone()).row(v_l10919_row);
            let key = v_l10919_element;
            let val = ((((f64::from(
                pb::int((self.v_byteHolder.clone()).get(0.0)).wrapping_shl(pb::int(8.0) as u32),
            )) + ((self.v_byteHolder.clone()).get(1.0)))
                + (f64::from(
                    pb::int((self.v_byteHolder.clone()).get(2.0)).wrapping_shr(pb::int(8.0) as u32),
                )))
                + (f64::from(
                    pb::int((self.v_byteHolder.clone()).get(3.0))
                        .wrapping_shr(pb::int(16.0) as u32),
                )));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l4133_index: f64) -> f64 {
        v_l4133_index = (((132.0) - (v_l4133_index)) - (1.0));
        self.v_row = ((v_l4133_index) % (f64::floor(((1.5) * (self.v_charRows)))));
        if pb::truth(
            (if (self.v_row) > ((self.v_charRows) - (1.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        }
        self.v_col = ((self.v_bufferPointer) % (self.v_matrixCols));
        self.v_hue = ((wave(self.pb.time(0.02))) - ((v_l4133_index) / (132.0)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_hue,
                self.v_sat,
                ((self.v_renderBuffer.clone()).row(self.v_row)).get(self.v_col),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3591_index: f64,
        mut v_l3591_x: f64,
        mut v_l3591_y: f64,
    ) -> f64 {
        self.v_row = f64::floor(((v_l3591_y) * (self.v_matrixRows)));
        self.v_col = (((f64::floor(((v_l3591_x) * (self.v_matrixCols)))) + (self.v_bufferPointer))
            % (self.v_matrixCols));
        self.v_v = ((self.v_renderBuffer.clone()).row(self.v_row)).get(self.v_col);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_hue, self.v_sat, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_storeCharacter(
        &mut self,
        mut v_l9249_charIndex: f64,
        mut v_l9249_r0: f64,
        mut v_l9249_r1: f64,
        mut v_l9249_r2: f64,
        mut v_l9249_r3: f64,
        mut v_l9249_r4: f64,
        mut v_l9249_r5: f64,
        mut v_l9249_r6: f64,
        mut v_l9249_r7: f64,
    ) -> f64 {
        self.v_element = f64::floor(((v_l9249_charIndex) / (4.0)));
        self.v_bank = ((v_l9249_charIndex) % (4.0));
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r0;
            self.f_packByte(0.0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r1;
            self.f_packByte(1.0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r2;
            self.f_packByte(2.0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r3;
            self.f_packByte(3.0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r4;
            self.f_packByte(4.0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r5;
            self.f_packByte(5.0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r6;
            self.f_packByte(6.0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_1: f64 = self.v_element;
            let arg_2: f64 = self.v_bank;
            let arg_3: f64 = v_l9249_r7;
            self.f_packByte(7.0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_storeCharacter2(&mut self, mut v_l9827_charIndex: f64) -> f64 {
        let mut v_l9827_row: f64 = f64::NAN;
        self.v_element = f64::floor(((v_l9827_charIndex) / (4.0)));
        self.v_bank = ((v_l9827_charIndex) % (4.0));
        v_l9827_row = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9827_row;
                        v_l9827_row += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9827_row) < (self.v_charRows) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let arg_0: f64 = v_l9827_row;
                    let arg_1: f64 = self.v_element;
                    let arg_2: f64 = self.v_bank;
                    let arg_3: f64 = (self.v_character.clone()).get(v_l9827_row);
                    self.f_packByte(arg_0, arg_1, arg_2, arg_3)
                });
            }
        }
        f64::NAN
    }
    fn f_unpackByte(
        &mut self,
        mut v_l11541_row: f64,
        mut v_l11541_element: f64,
        mut v_l11541_bank: f64,
    ) -> f64 {
        self.v_word = ((self.v_fontBitmap.clone()).row(v_l11541_row)).get(v_l11541_element);
        if pb::truth((if (v_l11541_bank) > (1.0) { 1.0 } else { 0.0 })) {
            self.v_byte = f64::from(
                pb::int(self.v_word)
                    .wrapping_shl(pb::int(((8.0) * ((v_l11541_bank) - (1.0)))) as u32),
            );
        } else {
            if pb::truth((if (v_l11541_bank) == (0.0) { 1.0 } else { 0.0 })) {
                self.v_byte = f64::from(pb::int(self.v_word).wrapping_shr(pb::int(8.0) as u32));
            } else {
                self.v_byte = self.v_word;
            }
        }
        return f64::from(pb::int(self.v_byte) & pb::int(255.0));
        f64::NAN
    }
}
