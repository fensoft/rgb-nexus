// Native Rust port of LedFx · Number
// Original author: bigredfrog and LedFx contributors
// Git repository: https://github.com/LedFx/LedFx
// Git commit: db4b144a5b833207e5330e427ea190d9918b0ab4
// Source: ledfx/effects/number.py, ledfx/effects/texter2d.py, ledfx/effects/utils/pose.py
// Original license: GPL-3.0
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "ledfx:number",
    name: "Number",
    source: "LedFx",
    sha256: Some("59104b5260258d2316531f292d91eacfd738c31ff224c2dae6e5d7bc25046092"),
    audio: false,
    clock: true,
    parameters: CONTROLS,
    create: || Box::<Number>::default(),
};

// Time (HH:MM) mode. Use a native bitmap font instead of Pillow's TrueType
// renderer. On this 22×6 matrix only one 3×5 font size fits "88:88".
// The diagnostic BPM modes need LedFx's tempo service and are not exposed.
const CONTROLS: &[Parameter] = &[
    Parameter::new("text_red", "Text · red", "number", 0, 255, 255),
    Parameter::new("text_green", "Text · green", "number", 0, 255, 255),
    Parameter::new("text_blue", "Text · blue", "number", 0, 255, 255),
];

const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 2, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

#[derive(Default)]
struct Number {
    digits: [usize; 4],
    text: Color,
}

impl Number {
    fn set_minute(&mut self, minute: u8) {
        let minute = usize::from(minute % 60);
        self.digits[2] = minute / 10;
        self.digits[3] = minute % 10;
    }

    fn color(&self, x: usize, y: usize) -> Color {
        // Side Scroll with speed 0 centers the entire word, rounding halves
        // away from zero. The colon occupies a single column between spaces.
        let lit = match (x, y) {
            (11, 2 | 4) => true,
            (3..=9 | 13..=19, 1..=5) => {
                let (offset, start) = if x < 11 { (0, 3) } else { (2, 13) };
                let col = x - start;
                let digit = self.digits[offset + col / 4];
                DIGITS[digit][y - 1] & (4 >> (col % 4)) != 0
            }
            _ => false,
        };
        if lit {
            self.text
        } else {
            [0; 3]
        }
    }
}

impl Effect for Number {
    fn configure_pattern(&mut self, values: &[f64], _: Option<u32>) {
        self.text = std::array::from_fn(|i| values[i] as u8);
    }
    fn set_calendar(&mut self, hour: u8, _: u8) {
        let hour = usize::from(hour % 24);
        self.digits[0] = hour / 10;
        self.digits[1] = hour % 10;
    }
    fn update(&mut self, ctx: &Context) {
        self.set_minute(ctx.clock[1]);
    }
    fn render(&self, point: Point) -> Color {
        self.color(point.col as usize, point.row as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_padded_clock_has_stationary_colon_and_centered_time() {
        let mut clock = Number::default();
        clock.configure_pattern(&[20., 151., 180.], None);
        clock.set_calendar(7, 4);
        clock.set_minute(3);
        // 07:03, 17 columns centered with LedFx's biased rounding.
        assert_eq!(clock.color(2, 1), [0; 3]);
        assert_eq!(clock.color(3, 1), [20, 151, 180]);
        assert_eq!(clock.color(4, 2), [0; 3]);
        assert_eq!(clock.color(11, 2), [20, 151, 180]);
        assert_eq!(clock.color(11, 3), [0; 3]);
        assert_eq!(clock.color(11, 4), [20, 151, 180]);
        assert_eq!(clock.color(19, 5), [20, 151, 180]);
        clock.set_calendar(23, 4);
        clock.set_minute(59);
        assert_eq!(clock.color(3, 2), [0; 3]);
        assert_eq!(clock.color(13, 2), [20, 151, 180]);
        assert_eq!(clock.color(20, 5), [0; 3]);
    }
}
