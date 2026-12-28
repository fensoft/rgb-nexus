//! Opt-in HID lighting only. No fan speed, flash, input or rumble commands.
use super::*;
pub(super) fn identify(v: u16, p: u16, i: i32, page: u16, u: u16) -> Option<Protocol> {
    let id = match (v, p, i, page, u) {
        (0x054c, 0x0ce6 | 0x0df2, _, 1, 5) => "sense",
        (0x054c, 0x05c4 | 0x09cc, _, 1, 5) => "ds4",
        (0x1532, 0x008a | 0x007e, 0, 1, 2) => "viper",
        (0x046d, 0xc092 | 0xc09d, 1, 0xff00, 2) => "g203",
        (0x1038, 0x150a | 0x150d, 0, _, _) => "qck",
        (0x2516, 0x0173 | 0x01c9 | 0x01cb, 1, 0xff01, 1) => "a1",
        (0x046d, 0x0a5b, 3, 0xff43, 514) => "g933",
        (0x1038, 0x1250 | 0x12aa, 5, _, _) => "arctis",
        (0x2516, 0x0105 | 0x0107 | 0x0109, _, 0xff00, 1) => "mp750",
        (0x1b1c, 0x0c0b | 0x0c1a | 0x0c10, _, _, _) => "node",
        (0x1e71, 0x2001 | 0x2002 | 0x2007 | 0x2014, _, _, _) => "nzxt",
        (0x0b05, 0x18f3 | 0x1939 | 0x1aa6, _, _, _) | (0x0b05, 0x19af, _, 0xff72, 0xa1) => "aura",
        (0x0cf2, 0xa100, 1, 0xff72, 0xa1) => "uni",
        _ => return None,
    };
    Some(Protocol::Peripheral(id, false))
}
fn sony(sense: bool, bt: bool, c: Color) -> Vec<u8> {
    let mut b = vec![
        0;
        if bt {
            78
        } else if sense {
            48
        } else {
            32
        }
    ];
    if sense {
        let off = usize::from(bt);
        b[0] = if bt { 0x31 } else { 2 };
        if bt {
            b[1] = 2;
            b[42 + off] = 2;
            b[39 + off] = 2;
        }
        b[2 + off] = 4;
        b[45 + off..48 + off].copy_from_slice(&c);
    } else {
        let off = if bt { 2 } else { 0 };
        if bt {
            b[..2].copy_from_slice(&[0x11, 0xc0]);
        } else {
            b[0] = 5;
        }
        b[1 + off] = 2;
        b[6 + off..9 + off].copy_from_slice(&c);
    }
    if bt {
        let mut crc = crc32fast::Hasher::new();
        crc.update(&[0xa2]);
        crc.update(&b[..74]);
        b[74..].copy_from_slice(&crc.finalize().to_le_bytes());
    }
    b
}
fn strip_colors<'a>(
    strip: lighting::Strip,
    g: &Grid,
    native: Option<&'a [Color]>,
    scratch: &'a mut [Color],
) -> &'a [Color] {
    if let Some(px) = native {
        return &px[..px.len().min(scratch.len())];
    }
    let colors = strip.colors(g, scratch.len());
    let out = &mut scratch[..colors.len()];
    for (dst, rgb) in out.iter_mut().zip(colors) {
        *dst = rgb;
    }
    out
}

pub(super) fn send(
    d: &impl Transport,
    id: &'static str,
    bt: bool,
    g: &Grid,
    native: Option<&[Color]>,
) -> Result<()> {
    let pixel = |i: usize, n| native.map_or_else(|| zone(g, i, n), |px| px[i]);
    let cfg = lighting::strip(id);
    let channel = |max: u8| cfg.channel.min(max);
    let mut scratch = [[0; 3]; 120];
    match id {
        "sense" | "ds4" => write(d, &sony(id == "sense", bt, pixel(0, 1))),
        "a1" => {
            let mut rgb = [0; 180];
            let px = strip_colors(cfg, g, native, &mut scratch[..60]);
            rgb[..px.len() * 3].copy_from_slice(px.as_flattened());
            a1_frame(d, 1 << channel(2), 0, &rgb)
        }
        "g933" => {
            for i in 0..2 {
                let mut p = [0; 20];
                let [r, g, b] = pixel(i, 2);
                p[..10].copy_from_slice(&[17, 255, 4, 58, i as u8, 1, r, g, b, 2]);
                write(d, &p)?
            }
            Ok(())
        }
        "arctis" => {
            for i in 0..2 {
                let [r, g, b] = pixel(i, 2);
                let z = i as u8;
                let report = |data: &[u8]| {
                    let mut p = [0; 37];
                    p[..data.len()].copy_from_slice(data);
                    write(d, &p)
                };
                for x in [34, 35] {
                    report(&[6, 129, 67, 1, x])?
                }
                report(&[6, 138, 66, 0, 32, 65, 0, r, g, b, 255, 50, 200, 200])?;
                report(&[6, 138, 66, 0, 32, 65, 8, z, 1])?;
                report(&[6, 138, 66, 0, 32, 96, z])?;
                report(&[6, 138, 66, 0, 32, 5])?;
            }
            Ok(())
        }
        "mp750" => {
            let [r, green, b] = pixel(0, 1);
            packet(d, &[1, 4, r, green, b, 0])
        }
        "viper" => {
            let [r, green, b] = pixel(0, 1);
            feature(d, &razer(63, 15, 3, 8, &[0, 0, 0, 0, 0, r, green, b]))?;
            feature(d, &razer(63, 15, 2, 12, &[0, 0, 8, 0, 0, 0]))
        }
        "g203" => {
            let mut data = [0; 20];
            data[..4].copy_from_slice(&[17, 255, 18, 16]);
            for i in 0..3 {
                data[4 + i * 4] = i as u8 + 1;
                data[5 + i * 4..8 + i * 4].copy_from_slice(&pixel(i, 3));
            }
            data[16] = 255;
            write(d, &data)?;
            data.fill(0);
            data[..4].copy_from_slice(&[17, 255, 18, 112]);
            write(d, &data)
        }
        "qck" => {
            let mut data = [0; 525];
            data[1] = 14;
            data[3] = 2;
            for i in 0..2 {
                let k = 5 + i * 12;
                data[k..k + 3].copy_from_slice(&pixel(i, 2));
                data[k + 3..k + 6].copy_from_slice(&[255, 50, 200]);
                data[k + 9] = 1;
            }
            data[25] = 1;
            data[28] = 1;
            feature(d, &data)?;
            packet(d, &[13])
        }
        "node" => {
            let ch = channel(1);
            packet(d, &[0x38, ch, 2])?;
            for (i, chunk) in strip_colors(cfg, g, native, &mut scratch)
                .chunks(50)
                .enumerate()
            {
                for plane in 0..3 {
                    let mut data = vec![0x32, ch, (i * 50) as u8, chunk.len() as u8, plane];
                    data.extend(chunk.iter().map(|px| px[plane as usize]));
                    packet(d, &data)?;
                }
            }
            packet(d, &[0x33, 255])
        }
        "nzxt" => {
            let mask = 1 << channel(3);
            for (i, chunk) in strip_colors(cfg, g, native, &mut scratch[..40])
                .chunks(20)
                .enumerate()
            {
                let mut data = [0; 64];
                data[..3].copy_from_slice(&[0x22, 16 + i as u8, mask]);
                for (dst, [r, g, b]) in data[4..].chunks_exact_mut(3).zip(chunk) {
                    dst.copy_from_slice(&[*g, *r, *b]);
                }
                write(d, &data)?;
            }
            let mut apply = [0; 64];
            apply[..16]
                .copy_from_slice(&[34, 160, mask, 0, 1, 0, 0, 40, 0, 0, 128, 0, 50, 0, 0, 1]);
            write(d, &apply)
        }
        "aura" => {
            let leds = strip_colors(cfg, g, native, &mut scratch);
            for (i, chunk) in leds.chunks(20).enumerate() {
                let mut data = [0; 65];
                let apply = if i * 20 + chunk.len() == leds.len() {
                    128
                } else {
                    0
                };
                data[..5].copy_from_slice(&[
                    236,
                    64,
                    channel(4) | apply,
                    (i * 20) as u8,
                    chunk.len() as u8,
                ]);
                data[5..5 + chunk.len() * 3].copy_from_slice(chunk.as_flattened());
                write(d, &data)?;
            }
            Ok(())
        }
        "uni" => {
            let ch = channel(3);
            let n = cfg.fans;
            write(d, &[224, 16, 50, ch * 16 + n, 0, 0, 0, 0, 0, 0, 0])?;
            let mut data = [0; 194];
            data[..2].copy_from_slice(&[224, 48 + ch]);
            for (i, dst) in data[2..].chunks_exact_mut(3).enumerate() {
                let [r, g, b] = if let Some(px) = native {
                    px[(i / 16).min(px.len() - 1)]
                } else {
                    zone(g, (i / 16).min(n as usize - 1), n as usize)
                };
                dst.copy_from_slice(&[r, b, g]);
            }
            write(d, &data)?;
            write(d, &[224, 16 + ch, 1, 0, 0, 0, 0, 0, 0, 0, 0])
        }
        _ => Err("Unknown USB output".into()),
    }
}
#[test]
fn gamepads() {
    let c = [5, 10, 20];
    assert_eq!(&sony(true, false, c)[45..], &c);
    assert_eq!(&sony(false, false, c)[6..9], &c);
    for sense in [true, false] {
        let b = sony(sense, true, c);
        assert_eq!(b.len(), 78);
        assert_eq!(
            &b[74..],
            &crc32fast::hash(&[&[162u8][..], &b[..74]].concat()).to_le_bytes()
        );
    }
    assert!(identify(0x54c, 0x0ce6, 0, 1, 6).is_none());
}

fn a1_frame(d: &impl Transport, mask: u8, sub: u8, rgb: &[u8; 180]) -> Result<()> {
    for (prefix, chunk) in [
        (&[0, 9, mask, sub, 60][..], &rgb[..59]),
        (&[1, 9][..], &rgb[59..121]),
        (&[130, 9][..], &rgb[121..]),
    ] {
        packet(d, &[prefix, chunk].concat())?;
        wait(2);
    }
    Ok(())
}
pub(super) fn a1_start(d: &impl Transport) -> Result<()> {
    for n in [2, 5] {
        packet(d, &[128, 1, 2, 1])?;
        let mut response = [0; 65];
        if d.read_timeout(&mut response, 500)? == 0 {
            return Err("A1 realtime mode not acknowledged".into());
        }
        for _ in 0..n {
            a1_frame(d, 255, 255, &[0; 180])?
        }
    }
    wait(104);
    Ok(())
}
