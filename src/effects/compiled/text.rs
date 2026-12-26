//! Public-domain Tom Thumb by Robey Pointer. 3×6, MSB first, ASCII 32–126.
//! Source: https://github.com/wled/WLED at cfd79d91833149bd5f35764eff814a64296c2ccd,
//! wled00/src/font/font_tom_thumb_6px.h. One blank column between characters.

const GLYPHS: [u32; 95] = [
    0x000000, 0x490400, 0xB40000, 0xBEFA00, 0x79E400, 0x854200, 0xDBD600, 0x480000, 0x524400,
    0x892800, 0xAA8000, 0x0BA000, 0x002800, 0x038000, 0x000400, 0x254800, 0x76DC00, 0x592400,
    0xC54E00, 0xC51C00, 0xB79200, 0xF31C00, 0x73DE00, 0xE54800, 0xF7DE00, 0xF79C00, 0x082000,
    0x082800, 0x2A2200, 0x1C7000, 0x88A800, 0xE50400, 0x57C600, 0x57DA00, 0xD75C00, 0x724600,
    0xD6DC00, 0xF3CE00, 0xF3C800, 0x73D600, 0xB7DA00, 0xE92E00, 0x24D400, 0xB75A00, 0x924E00,
    0xBFDA00, 0xBFFA00, 0x56D400, 0xD74800, 0x56F600, 0xD7EA00, 0x711C00, 0xE92400, 0xB6D600,
    0xB6A400, 0xB7FA00, 0xB55A00, 0xB52400, 0xE54E00, 0xF24E00, 0x111000, 0xE49E00, 0x540000,
    0x000E00, 0x880000, 0x19DE00, 0x9ADC00, 0x0E4600, 0x2ED600, 0x0EE600, 0x2BA400, 0x0EF280,
    0x9ADA00, 0x412400, 0x209A80, 0x976A00, 0xC92E00, 0x1FFA00, 0x1ADA00, 0x0AD400, 0x1ADD00,
    0x0ED640, 0x0E4800, 0x0F3C00, 0x5D2600, 0x16D600, 0x16F400, 0x17FE00, 0x152A00, 0x16B280,
    0x1DEE00, 0x6A2600, 0x482400, 0xC8AC00, 0x780000,
];

pub(super) fn ascii(ch: char) -> u8 {
    if ch.is_ascii_graphic() {
        ch as u8
    } else if ch.is_whitespace() {
        b' '
    } else {
        b'?'
    }
}

pub(super) fn dot(text: &[u8], x: i32, y: i32) -> bool {
    if x < 0 || x % 4 == 3 || !(0..6).contains(&y) {
        return false;
    }
    let Some(&ch) = text.get(x as usize / 4) else {
        return false;
    };
    let bits = GLYPHS[usize::from(ch - b' ')];
    bits & (1 << (23 - 3 * y - x % 4)) != 0
}

#[test]
fn full_bitmap_keeps_lowercase_descenders_and_spacers() {
    assert!(!dot(b"A", 0, 0));
    assert!(dot(b"A", 1, 0));
    assert!(dot(b"g", 1, 5));
    assert!(!dot(b"AT", 3, 0));
    assert!(dot(b"AT", 4, 0));
    assert!(!dot(b"AT", 7, 0));
}
